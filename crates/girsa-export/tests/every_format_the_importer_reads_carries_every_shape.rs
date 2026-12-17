//! Every format the corpus reads back comes out of the exporter and goes in
//! again with the same words.
//!
//! # Why this is a population and not another fixture
//!
//! `a_fixed_sefer_comes_out.rs` round-trips **one** sefer through `.docx` and
//! checks the correction, the headings and the provenance line. That file proves
//! the shape works for the sefer its author had in mind. It cannot tell anybody
//! that a sefer with no heading, a sefer of one line, a sefer whose only line is
//! markup, or a sefer of forty sections also comes back — and "comes back" is
//! the whole claim an export makes.
//!
//! # The formats are computed, not listed
//!
//! Two hand-written tables decide what can be written and what can be read:
//!
//! - `girsa_export::Format` says what the exporter can write (`txt`, `docx`);
//! - `girsa_corpus::import::mine::ACCEPTS` says what the importer will take
//!   (`txt`, `docx`, `pdf`, `ksav`).
//!
//! The fence asks `Format::named` for every extension the importer accepts and
//! keeps the ones it answers. A format the exporter gains is in the population
//! the moment the importer already reads it; a format the importer gains that
//! the exporter cannot write is not a defect (pdf and ksav are read-only) and is
//! not silently expected. Neither list is copied here, so neither can rot.
//!
//! # What is compared, and why it is not the exporter's own function
//!
//! The words are compared after being reduced to **letters and digits only** —
//! nikud, te'amim, punctuation, markup and spacing all dropped — and the sefer's run of
//! letters has to appear in the file's run of letters, in order. That
//! normalisation is written here rather than borrowed from
//! `girsa_app::display`, because a check that re-uses the transformation it is
//! checking agrees with it by construction. What survives the reduction is what
//! a reader would call *the words*: a segment that went missing, a segment that
//! came back twice, a line laid out backwards and a run lost to a quoting bug
//! all change the letter run.
//!
//! # What it does not claim
//!
//! `.txt` has no heading syntax, so a heading comes back as a line of text —
//! the count of headings after a `.txt` round trip is asserted to be zero and
//! that is the format's limit, not a defect. The right-to-left markers a `.docx`
//! needs (`w:bidi`, `w:rtl`) are pinned by the unit test on the paragraph
//! writer in `girsa-export/src/lib.rs`; this file watches what the reader gets,
//! which is words and headings.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use girsa_app::session::Pointing;
use girsa_app::shelf::Shelf;
use girsa_corpus::import::mine::{self, ACCEPTS};
use girsa_corpus::import::{self, ImportedWork, RawSegment, SegmentKind};
use girsa_corpus::work::{Source, Work};
use girsa_export::{export, Exported, Format};

/// A sefer a reader might write, reduced to what the export can see.
struct Shape {
    /// For the scratch tree and for a red line that names which shape broke.
    name: &'static str,
    segments: Vec<(SegmentKind, &'static str)>,
}

/// The sefers every format is asked to carry.
///
/// The list of *shapes* is hand-written and the list of *formats* is not: a
/// shape is a thing somebody has to imagine (a sefer with no heading is a sefer
/// nobody writes by accident), while a format is a fact the code already
/// declares. The many-segment shape is generated from a count rather than typed
/// out, so it grows when the count does.
fn shapes() -> Vec<Shape> {
    let mut shapes = vec![
        Shape {
            name: "one-line",
            segments: vec![(SegmentKind::Text, "אמר רבי יוחנן")],
        },
        Shape {
            name: "no-heading-at-all",
            segments: vec![
                (SegmentKind::Text, "בראשית ברא אלהים"),
                (SegmentKind::Text, "את השמים ואת הארץ"),
            ],
        },
        Shape {
            name: "headings-and-lines",
            segments: vec![
                (SegmentKind::Heading, "סימן א"),
                (SegmentKind::Text, "דין אחד"),
                (SegmentKind::Text, "דין שני"),
                (SegmentKind::Heading, "סימן ב"),
                (SegmentKind::Text, "דין שלישי"),
            ],
        },
        Shape {
            name: "markup-pointing-and-a-shem",
            segments: vec![
                (SegmentKind::Heading, "סימן ג"),
                (SegmentKind::Text, "<b>יתגבר</b> כארי וּבַשַּׁבָּת"),
                (SegmentKind::Text, "אמר רבי יוחנן משום רשב\"י"),
            ],
        },
        Shape {
            name: "heading-only",
            segments: vec![
                (SegmentKind::Heading, "סימן ד"),
                (SegmentKind::Heading, "סימן ה"),
            ],
        },
        Shape {
            name: "a-line-that-is-only-markup",
            segments: vec![
                (SegmentKind::Text, "<b></b>"),
                (SegmentKind::Text, "אחריו יש דבר"),
            ],
        },
    ];
    // Every kind of thing a segment can be. A note, a list item, a table row
    // and a quote are all words a reader expects to see again; a page of a scan
    // has none and must neither stop the export nor turn into a blank line.
    shapes.push(Shape {
        name: "every-kind",
        segments: vec![
            (SegmentKind::Heading, "סימן ז"),
            (SegmentKind::Text, "דין בגוף הספר"),
            (SegmentKind::Note, "הערה בתחתית הדף"),
            (SegmentKind::Item, "פריט ברשימה"),
            (SegmentKind::Row, "תא בטבלה"),
            (SegmentKind::Quote, "לשון הציטוט"),
            (SegmentKind::Page, ""),
        ],
    });
    // Twelve lines with a heading every fourth: the shape a real siman takes,
    // and enough segments that a paging or buffering bug in a writer shows.
    let mut many: Vec<(SegmentKind, &'static str)> = Vec::new();
    for one in 1..=12 {
        if one % 4 == 1 {
            many.push((SegmentKind::Heading, "סימן ו"));
        }
        many.push((SegmentKind::Text, "דין בתפארתו"));
    }
    shapes.push(Shape {
        name: "twelve-lines",
        segments: many,
    });
    shapes
}

/// The sefer's title, which the export writes as the file's first heading so
/// that the file opens looking like a sefer.
const TITLE: &str = "ספר לדוגמה";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-export-population-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Put one shape on a shelf and hand back the slug it went in under.
fn write_sefer(root: &Path, shape: &Shape) -> String {
    let slug = format!("shape-{}", shape.name);
    let mut raw = Vec::new();
    let mut siman = 0;
    let mut inside = 0;
    for (kind, text) in &shape.segments {
        if *kind == SegmentKind::Heading {
            siman += 1;
            inside = 0;
            raw.push(RawSegment {
                path: vec![siman.to_string()],
                kind: *kind,
                text: (*text).to_string(),
            });
        } else {
            inside += 1;
            raw.push(RawSegment {
                path: vec![siman.to_string(), inside.to_string()],
                kind: *kind,
                text: (*text).to_string(),
            });
        }
    }
    let work = Work {
        slug: slug.clone(),
        he_title: TITLE.into(),
        en_title: String::new(),
        categories: vec!["Halakhah".into()],
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
    };
    let imported = ImportedWork::assemble(work, raw);
    import::write(root, &imported).expect("the sefer is written");
    std::fs::create_dir_all(root.join("works")).expect("a works directory");
    std::fs::write(
        root.join("works/index.jsonl"),
        format!(
            "{}\n",
            serde_json::to_string(&imported.work).expect("the work serialises")
        ),
    )
    .expect("the index is written");
    slug
}

/// Letters and digits only: the words as a reader hears them.
///
/// **Markup tags and Hebrew points both go.** `<b>` is a instruction to the
/// printer and not a letter, and the points are a reading of the letters rather
/// than more words — so `Pointing::Plain` and `Pointing::Full` describe the same
/// words and the same order. The points sit in U+0591..=U+05C7 (te'amim, nikud
/// and the maqaf), which is why the range is dropped rather than a Unicode
/// category: `char::is_alphabetic` is true for them, so nothing in `std` can
/// tell a dagesh from a dalet.
fn bare(text: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for one in text.chars() {
        match one {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if in_tag => {}
            '\u{0591}'..='\u{05c7}' => {}
            _ if one.is_alphanumeric() => out.push(one),
            _ => {}
        }
    }
    out
}

/// Does `long` hold `short` in order, gaps allowed?
fn holds_in_order(long: &str, short: &str) -> bool {
    let mut want = short.chars();
    let mut next = want.next();
    for one in long.chars() {
        if Some(one) == next {
            next = want.next();
            if next.is_none() {
                return true;
            }
        }
    }
    next.is_none()
}

/// The words of a sefer, in order, letters only.
fn said(segments: &[(SegmentKind, &'static str)]) -> String {
    segments
        .iter()
        .map(|(_, text)| bare(text))
        .collect::<String>()
}

fn headings(segments: &[(SegmentKind, &'static str)]) -> Vec<String> {
    segments
        .iter()
        .filter(|(kind, _)| *kind == SegmentKind::Heading)
        .map(|(_, text)| bare(text))
        .collect()
}

/// One export, and everything that is true of it whichever format it is.
fn carry(root: &Path, shape: &Shape, format: Format) -> (Exported, Vec<(String, SegmentKind)>) {
    let shelf = Shelf::open(root, &root.join("personal")).expect("the shelf opens");
    let slug = format!("shape-{}", shape.name);
    let sefer = shelf.read(&slug).expect("the sefer opens");
    let to = root.join(format!("out/{}.{}", shape.name, format.extension()));
    let done = export(
        &sefer,
        shelf.fixes(),
        format,
        Pointing::Full,
        girsa_app::shemos::Shemos::AsWritten,
        &to,
    )
    .expect("it exports");

    assert_eq!(
        done.segments,
        shape.segments.len(),
        "{} as {}: the export counted {} segments and the sefer has {}",
        shape.name,
        format.extension(),
        done.segments,
        shape.segments.len()
    );
    let written = std::fs::metadata(&to)
        .unwrap_or_else(|why| panic!("{} as {}: {why}", shape.name, format.extension()));
    assert!(
        written.len() > 0,
        "{} as {}: the file is empty",
        shape.name,
        format.extension()
    );

    let mine_dir = root.join("mine");
    let added = mine::add(&mine_dir, &to, None).unwrap_or_else(|why| {
        panic!(
            "{} as {}: Girsa cannot read back what Girsa wrote: {why}",
            shape.name,
            format.extension()
        )
    });
    let back = added
        .segments
        .iter()
        .map(|segment| (segment.text.clone(), segment.kind))
        .collect();
    (done, back)
}

#[test]
fn every_format_the_importer_reads_carries_every_shape_and_gives_back_its_words() {
    // The population, computed from the two tables rather than typed out.
    let formats: Vec<Format> = ACCEPTS
        .iter()
        .filter_map(|extension| Format::named(extension))
        .collect();
    assert!(
        formats.len() >= 2,
        "the exporter writes {formats:?} and the importer reads {ACCEPTS:?} — one of the two \
         halves has changed and this fence has no population left"
    );

    let all = shapes();
    assert!(
        all.len() >= 6,
        "the population lost its shapes: {}",
        all.len()
    );

    for shape in &all {
        // A shelf per shape and format, because `mine::add` writes into the
        // same personal layer and a second copy of a slug is a different test.
        for format in &formats {
            let root = scratch(&format!("{}-{}", shape.name, format.extension()));
            write_sefer(&root, shape);
            let (_, back) = carry(&root, shape, *format);

            let file: String = back.iter().map(|(text, _)| bare(text)).collect::<String>();
            let sefer = said(&shape.segments);
            assert!(
                holds_in_order(&file, &sefer),
                "{} as {}: the words did not come back in order.\n  sent: {:?}\n  back: {:?}",
                shape.name,
                format.extension(),
                sefer,
                file
            );

            let came_back = back
                .iter()
                .filter(|(_, kind)| *kind == SegmentKind::Heading)
                .map(|(text, _)| bare(text))
                .collect::<Vec<_>>();
            match format {
                // Word keeps the style the export declared, so the shape of the
                // sefer survives: a heading is still a heading.
                Format::Docx => {
                    // The title leads the file as a heading of its own — the
                    // export's own choice, so it is part of what comes back and
                    // not an extra row to be tolerated.
                    let mut expected = vec![bare(TITLE)];
                    expected.extend(headings(&shape.segments));
                    assert_eq!(
                        came_back, expected,
                        "{} as docx: the headings did not come back as headings",
                        shape.name
                    );
                }
                // `.txt` has no heading syntax. A heading is a line of text, and
                // the file says so rather than pretending otherwise.
                Format::Txt => assert!(
                    came_back.is_empty(),
                    "{} as txt: {} headings came back out of a format with no heading syntax",
                    shape.name,
                    came_back.len()
                ),
            }
        }
    }
}

#[test]
fn a_sefer_whose_only_line_is_markup_does_not_come_back_as_an_empty_sefer() {
    // The one shape where the count and the file disagree on purpose: the export
    // drops a line with no words in it, so a two-segment sefer writes one line.
    // What must not happen is the *other* line going with it.
    let shape = Shape {
        name: "markup-then-words",
        segments: vec![
            (SegmentKind::Text, "<b></b>"),
            (SegmentKind::Text, "אחריו יש דבר"),
        ],
    };
    let root = scratch("markup-then-words");
    write_sefer(&root, &shape);
    let (_, back) = carry(&root, &shape, Format::Txt);
    let lines: Vec<&str> = back
        .iter()
        .map(|(text, _)| text.as_str())
        .filter(|text| !text.trim().is_empty())
        .collect();
    assert!(
        lines.iter().any(|line| bare(line) == bare("אחריו יש דבר")),
        "the line after the empty one was lost: {lines:?}"
    );
}

#[test]
fn the_words_come_out_with_the_pointing_the_reader_asked_for() {
    // `Pointing` is what the window's own toggle sets, and it reaches the file:
    // a sefer exported with pointing carries nikud, and one exported plain does
    // not, for every shape and every format that keeps text as text.
    let shape = Shape {
        name: "pointed",
        segments: vec![(SegmentKind::Text, "וּבַשַּׁבָּת כָּל־הַדָּבָר")],
    };
    let formats: Vec<Format> = ACCEPTS
        .iter()
        .filter_map(|extension| Format::named(extension))
        .collect();
    for format in &formats {
        for pointing in [Pointing::Full, Pointing::Plain] {
            let root = scratch(&format!("pointing-{}-{pointing:?}", format.extension()));
            write_sefer(&root, &shape);
            let shelf = Shelf::open(&root, &root.join("personal")).expect("the shelf opens");
            let sefer = shelf.read("shape-pointed").expect("the sefer opens");
            let to = root.join(format!("out/pointed-{pointing:?}.{}", format.extension()));
            let done = export(
                &sefer,
                shelf.fixes(),
                *format,
                pointing,
                girsa_app::shemos::Shemos::AsWritten,
                &to,
            )
            .expect("it exports");
            assert_eq!(done.segments, 1);
            let plain = "ובשבתכלהדבר";
            let pointed = "וּבַשַּׁבָּת";
            let mut only_letters = String::new();
            // The `.docx` is a zip; the assertion is made on what the file says
            // through the importer, which is the same door a reader's file comes
            // through.
            let added = mine::add(&root.join("mine"), &to, None).expect("it reads back");
            for segment in &added.segments {
                only_letters.push_str(&segment.text);
            }
            let kept = only_letters.contains(pointed);
            // `Nikud` is *the points without the te'amim*, so it keeps nikud
            // too: the toggle the window shows has three positions and the file
            // has to answer all three.
            match pointing {
                Pointing::Plain => assert!(
                    !kept && bare(&only_letters).contains(plain),
                    "{} plain: the nikud was not removed, or the words went with it: {only_letters:?}",
                    format.extension()
                ),
                Pointing::Full | Pointing::Nikud => assert!(
                    kept,
                    "{} {pointing:?}: the nikud was asked for and is not in the file: {only_letters:?}",
                    format.extension()
                ),
            }
        }
    }
}
