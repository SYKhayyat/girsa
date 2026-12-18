//! A mekor written inside a commentary leads to the place the graph holds for
//! it, and to nothing else (#45).
//!
//! The issue asks that the sources a commentary quotes be live references in
//! its text. Three things can go wrong with that, and each is a reader sent to
//! words nobody quoted with nothing on the page to say so:
//!
//! | the line says | and | read by address | what is held here |
//! |---|---|---|---|
//! | `1:3` | no link of this line lands there | a link nobody made | plain text |
//! | `1:3` | upstream put a se'if above the quoted one | the new se'if 3 | the quoted se'if, at `1:4`, said to have moved |
//! | `1:3` | upstream deleted the quoted se'if | the old se'if 4 | named, said to be gone, opens nothing |
//!
//! So the words are never read alone. `girsa_app::quoted::in_the_words` keeps
//! a citation only when a link of the same line already lands in the place it
//! names, and answers with where that link leads today.
//!
//! Every sefer here is imported by the real importer and re-imported over
//! itself, as in `a_link_survives_a_resegmentation.rs`, so what moved is what
//! the importer says moved.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use girsa_app::quoted::{in_the_words, Quoted};
use girsa_app::shelf::Shelf;
use girsa_corpus::import::{ImportedWork, Previous, RawSegment, SegmentKind, Why};
use girsa_corpus::segment::SegmentId;
use girsa_corpus::work::{Source, Work};
use girsa_link::{Anchor, Edge, EdgeType, Method};

const SEFER: &str = "shulchan-arukh/orach-chayim";
const MEFARESH: &str = "mishnah-berurah";
const GEMARA: &str = "bavli/berakhot";

/// What the mefaresh says, with the mekor in brackets the way it is printed.
const LINE: &str = "and so it is ruled (Orach Chayim 1:3) for every man";
const MEKOR: &str = "Orach Chayim 1:3";

// The four se'ifim of the siman. Long enough, and unlike enough, that the
// importer knows each of them again after an edit elsewhere.
const FIRST: &str = "one should rise in the morning with the strength of a lion";
const SECOND: &str = "whoever fears heaven grieves over the destruction of the house";
const THIRD: &str = "it is better to say a few supplications with intention than many without";
const FOURTH: &str = "the place of prayer should be fixed and the hour of it as well";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-quoted-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn a_work(slug: &str) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: slug.to_string(),
        en_title: slug.to_string(),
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
    }
}

fn seif(n: usize, text: &str) -> RawSegment {
    RawSegment {
        path: vec!["1".into(), n.to_string()],
        kind: SegmentKind::Text,
        text: text.to_string(),
    }
}

fn catalogue(root: &Path) {
    std::fs::create_dir_all(root.join("works")).expect("a works dir");
    let body: String = [SEFER, MEFARESH, GEMARA]
        .iter()
        .map(|slug| {
            let line = serde_json::to_string(&a_work(slug)).expect("serializes");
            format!("{line}\n")
        })
        .collect();
    std::fs::write(root.join("works/index.jsonl"), body).expect("a catalogue");
}

/// Import the sefer, over whatever the last run left.
fn import(root: &Path, seifim: Vec<RawSegment>) -> ImportedWork {
    let previous = Previous::on_the_shelf(root, SEFER);
    let imported = ImportedWork::assemble_after(a_work(SEFER), seifim, &previous);
    girsa_corpus::import::write(root, &imported).expect("the sefer writes");
    imported
}

fn the_siman(root: &Path) -> ImportedWork {
    import(
        root,
        vec![
            seif(1, FIRST),
            seif(2, SECOND),
            seif(3, THIRD),
            seif(4, FOURTH),
        ],
    )
}

fn id_saying(imported: &ImportedWork, text: &str) -> SegmentId {
    imported
        .segments
        .iter()
        .find(|s| s.text == text)
        .map(|s| s.id.clone())
        .unwrap_or_else(|| panic!("no segment says {text}"))
}

/// The mefaresh, one paragraph, saying this.
fn the_mefaresh(root: &Path, says: &str) -> SegmentId {
    let raw = vec![RawSegment {
        path: vec!["1".into(), "1".into()],
        kind: SegmentKind::Text,
        text: says.to_string(),
    }];
    let imported = ImportedWork::assemble_after(a_work(MEFARESH), raw, &Previous::none());
    girsa_corpus::import::write(root, &imported).expect("the mefaresh writes");
    imported.segments[0].id.clone()
}

fn quotation(from: &SegmentId, of: &SegmentId) -> Edge {
    Edge {
        from: Anchor::point(from.clone()),
        to: Anchor::point(of.clone()),
        edge_type: EdgeType::Quotes,
        method: Method::SefariaSeed,
        direction: girsa_link::Direction::NotRecorded,
        source_label: "quotation".into(),
    }
}

/// The quotations of the mefaresh's paragraph, filed in its own shard, which
/// is where the outgoing half of a line's links is read from.
fn quote(root: &Path, from: &SegmentId, of: &[&SegmentId]) {
    quote_many(root, &[(from, of)]);
}

/// All the edges of one fixture in one run: a `Writer` replaces a shard the
/// first time it touches it, so writing one source at a time would leave only
/// the last source's edges landing on a shared target.
fn quote_many(root: &Path, groups: &[(&SegmentId, &[&SegmentId])]) {
    let mut writer = girsa_link::store::Writer::default();
    let mut incoming = girsa_link::inbound::Writer::default();
    for (from, of) in groups {
        for of in *of {
            let edge = quotation(from, of);
            writer.push(&edge);
            incoming.push(&edge);
        }
    }
    writer.flush(root).expect("the shard writes");
    incoming.flush(root).expect("the inbound cache writes");
}

/// The lexicon running text is read with: the sefer under the name the
/// mefaresh calls it by.
fn lexicon() -> girsa_ref::Lexicon {
    let mut lexicon = girsa_ref::Lexicon::default();
    lexicon.add(
        girsa_ref::Work {
            slug: SEFER.into(),
            he_title: "Orach Chayim".into(),
            en_title: "Orach Chayim".into(),
        },
        &["Orach Chayim"],
    );
    lexicon
}

/// What the mefaresh's paragraph quotes in its own words, asked the way a
/// surface asks: the links on the line, then the words against them.
fn quoted(shelf: &Shelf, at: &SegmentId) -> Vec<Quoted> {
    let mefaresh = shelf.read(MEFARESH).expect("the mefaresh opens");
    let standing = mefaresh.standing(at);
    let links = girsa_app::touching(shelf, shelf.repairs(), &standing).links;
    let nth = mefaresh.position_of(at).expect("the paragraph is here");
    let text = &mefaresh.segments.get(nth).expect("a segment").text;
    let drawn = girsa_app::display::Shown::of(text, girsa_app::session::Pointing::Full);
    in_the_words(shelf, &lexicon(), drawn.text(), &links)
}

/// The one citation the line holds, and the one place under it.
fn the_one(found: &[Quoted]) -> (&Quoted, &girsa_app::quoted::Place) {
    assert_eq!(
        found.len(),
        1,
        "one mekor is written in the line: {found:?}"
    );
    let cited = &found[0];
    assert_eq!(cited.places.len(), 1, "and one place is held for it");
    (cited, &cited.places[0])
}

fn printed(shelf: &Shelf, at: &SegmentId) -> String {
    let work = shelf.work(at.work()).expect("the sefer is on the shelf");
    girsa_app::sending::printed_address_in(
        work,
        Some(&shelf.sections(&work.slug)),
        at,
        girsa_cite::CiteStyle::HebrewFull,
    )
}

fn cleared(root: &Path, personal: &Path) {
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(personal);
}

#[test]
fn a_mekor_the_graph_holds_is_the_place_it_names() {
    let root = scratch("held");
    let personal = scratch("held-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);
    let quoting = the_mefaresh(&root, LINE);
    quote(&root, &quoting, &[&third]);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let found = quoted(&shelf, &quoting);
    let (cited, place) = the_one(&found);

    // On the words of the mekor, and on none of the brackets round them.
    assert_eq!(cited.words, MEKOR);
    let on: String = LINE
        .chars()
        .skip(cited.from)
        .take(cited.to - cited.from)
        .collect();
    assert_eq!(on, MEKOR, "the offsets count into the line as it is drawn");
    assert_eq!(cited.says, format!("girsa:{SEFER}/1:3"));

    assert_eq!(place.opens(), Some(&third), "it opens the quoted se'if");
    assert_eq!(place.kind, EdgeType::Quotes);
    assert_eq!(
        place.edge,
        girsa_link::repair::name_of(&quotation(&quoting, &third)),
        "and names the link, so the reader's layer can speak about it"
    );
    assert!(!place.gone);
    assert!(!place.moved);
    assert_eq!(place.said, format!("{SEFER} {}", printed(&shelf, &third)));

    cleared(&root, &personal);
}

#[test]
fn a_mekor_no_link_stands_behind_stays_plain_text() {
    // The words alone are never enough: this is a sefer the corpus ships, and
    // a link read off its words would lie beside the graph's with nothing to
    // tell the two apart.
    let root = scratch("unheld");
    let personal = scratch("unheld-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let quoting = the_mefaresh(&root, LINE);

    // No link at all.
    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert!(quoted(&shelf, &quoting).is_empty());
    drop(shelf);

    // A link, into the same sefer, on another se'if than the one the words
    // name. That is a quotation of the second se'if and says nothing of the
    // third.
    let second = id_saying(&siman, SECOND);
    quote(&root, &quoting, &[&second]);
    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    assert_eq!(
        girsa_app::touching(
            &shelf,
            shelf.repairs(),
            &shelf.read(MEFARESH).expect("opens").standing(&quoting)
        )
        .links
        .len(),
        1,
        "the link is on the line"
    );
    assert!(
        quoted(&shelf, &quoting).is_empty(),
        "and it is not put on words that name another place"
    );

    cleared(&root, &personal);
}

#[test]
fn a_link_the_reader_rejected_holds_nothing() {
    let root = scratch("rejected");
    let personal = scratch("rejected-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);
    let quoting = the_mefaresh(&root, LINE);
    quote(&root, &quoting, &[&third]);

    let (mut repairs, trouble) = girsa_link::repair::Repairs::open(&personal);
    assert!(trouble.is_empty(), "{trouble:?}");
    repairs
        .judge_named(
            &girsa_link::repair::name_of(&quotation(&quoting, &third)),
            girsa_link::repair::Verdict::Rejected,
            "me",
        )
        .expect("the layer takes the verdict");
    drop(repairs);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert!(
        quoted(&shelf, &quoting).is_empty(),
        "a link the reader struck is not put back on the words"
    );

    cleared(&root, &personal);
}

#[test]
fn a_quoted_seif_pushed_down_is_followed_and_said_to_have_moved() {
    // The commonest edit there is. The quoted se'if keeps its name and its
    // words and is one place further down, and the address in the mefaresh's
    // words is now the address of a se'if that did not exist when he wrote.
    let root = scratch("pushed");
    let personal = scratch("pushed-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);
    let quoting = the_mefaresh(&root, LINE);
    quote(&root, &quoting, &[&third]);

    let newcomer = "a se'if that upstream found missing and put back in its place";
    let after = import(
        &root,
        vec![
            seif(1, FIRST),
            seif(2, SECOND),
            seif(3, newcomer),
            seif(4, THIRD),
            seif(5, FOURTH),
        ],
    );
    let now = id_saying(&after, THIRD);
    let usurper = id_saying(&after, newcomer);
    assert_eq!(now.path(), ["1", "4"], "the quoted words are at 1:4 now");
    assert_eq!(usurper.path(), ["1", "3"], "and 1:3 is somebody else");

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let found = quoted(&shelf, &quoting);
    let (cited, place) = the_one(&found);
    assert_eq!(cited.words, MEKOR, "the words still say what they said");
    let opens = place.opens().expect("the quoted se'if is still a place");
    assert_eq!(opens.path(), ["1", "4"], "it opens where the words are");
    assert_ne!(
        opens.to_string(),
        usurper.to_string(),
        "and not the se'if now standing at the address"
    );
    assert!(
        place.moved,
        "the answer says the address is no longer its own"
    );
    assert_eq!(place.said, format!("{SEFER} {}", printed(&shelf, &now)));

    cleared(&root, &personal);
}

#[test]
fn a_quoted_seif_folded_into_its_neighbour_is_followed_there() {
    let root = scratch("folded");
    let personal = scratch("folded-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);
    let quoting = the_mefaresh(&root, LINE);
    quote(&root, &quoting, &[&third]);

    let folded = format!("{SECOND} {THIRD}");
    let after = import(
        &root,
        vec![seif(1, FIRST), seif(2, &folded), seif(3, FOURTH)],
    );
    let merged = id_saying(&after, &folded);
    assert!(
        !after.segments.iter().any(|s| s.id == third),
        "se'if 3 as it was is not a place any more"
    );

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let found = quoted(&shelf, &quoting);
    let (_, place) = the_one(&found);
    assert_eq!(
        place.opens().map(ToString::to_string),
        Some(merged.to_string()),
        "the quotation is of the words, and they are in se'if 2"
    );
    assert!(place.moved);

    cleared(&root, &personal);
}

#[test]
fn a_quoted_seif_upstream_deleted_says_so_and_opens_nothing() {
    // Deleting se'if 3 moves se'if 4 up to its address. A reference read by
    // address would open that one, which nobody quoted.
    let root = scratch("gone");
    let personal = scratch("gone-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);
    let quoting = the_mefaresh(&root, LINE);
    quote(&root, &quoting, &[&third]);

    let after = import(
        &root,
        vec![seif(1, FIRST), seif(2, SECOND), seif(3, FOURTH)],
    );
    let row = after
        .redirects
        .iter()
        .find(|row| row.from == third)
        .expect("the importer recorded that se'if 3 went");
    assert_eq!(row.why, Why::Gone);
    assert_eq!(id_saying(&after, FOURTH).path(), ["1", "3"]);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let found = quoted(&shelf, &quoting);
    let (cited, place) = the_one(&found);
    assert_eq!(cited.words, MEKOR, "the mekor is still listed");
    assert!(place.gone, "and says the place is not in the sefer");
    assert_eq!(place.opens(), None, "and opens nothing");
    assert_eq!(
        place.said, SEFER,
        "under the sefer alone: the address is the neighbour's now"
    );
    assert!(!place.moved, "gone is not moved");

    cleared(&root, &personal);
}

#[test]
fn a_mekor_naming_a_whole_siman_lists_every_place_held_inside_it() {
    // The line cites the siman. Two links of it land inside, and neither is
    // chosen for the reader.
    let root = scratch("siman");
    let personal = scratch("siman-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let second = id_saying(&siman, SECOND);
    let fourth = id_saying(&siman, FOURTH);
    let quoting = the_mefaresh(&root, "see at length in Orach Chayim 1 and there");
    quote(&root, &quoting, &[&second, &fourth]);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let found = quoted(&shelf, &quoting);
    assert_eq!(found.len(), 1, "one mekor: {found:?}");
    assert_eq!(found[0].words, "Orach Chayim 1");
    let mut held: Vec<String> = found[0]
        .places
        .iter()
        .filter_map(|place| place.opens().map(ToString::to_string))
        .collect();
    held.sort();
    let mut both = vec![second.to_string(), fourth.to_string()];
    both.sort();
    assert_eq!(held, both, "both places, and no first among them");

    cleared(&root, &personal);
}

#[test]
fn two_rows_for_one_pair_of_places_are_one_place() {
    // The export often carries a pair twice, once typed and once blank.
    let root = scratch("twice");
    let personal = scratch("twice-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);
    let quoting = the_mefaresh(&root, LINE);
    let mut writer = girsa_link::store::Writer::default();
    writer.push(&quotation(&quoting, &third));
    writer.push(&Edge {
        edge_type: EdgeType::References,
        source_label: String::new(),
        ..quotation(&quoting, &third)
    });
    writer.flush(&root).expect("the shard writes");

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let found = quoted(&shelf, &quoting);
    let (_, place) = the_one(&found);
    assert_eq!(
        place.kind,
        EdgeType::Quotes,
        "the row the panel lists first, which is the stronger claim"
    );

    cleared(&root, &personal);
}

#[test]
fn a_comma_after_the_mekor_is_not_part_of_it() {
    let root = scratch("comma");
    let personal = scratch("comma-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);
    let line = "as is ruled in Orach Chayim 1:3, and so is the custom";
    let quoting = the_mefaresh(&root, line);
    quote(&root, &quoting, &[&third]);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let found = quoted(&shelf, &quoting);
    let (cited, place) = the_one(&found);
    assert_eq!(cited.words, MEKOR);
    let on: String = line
        .chars()
        .skip(cited.from)
        .take(cited.to - cited.from)
        .collect();
    assert_eq!(on, MEKOR);
    assert_eq!(place.opens(), Some(&third));

    cleared(&root, &personal);
}

#[test]
fn a_row_written_the_other_way_round_holds_the_words_as_well() {
    // The export does not promise which of its two columns is the one that
    // quotes. A row filed from the quoted place to the line that quotes it is
    // in the other sefer's shard, and reaches this line through the landing
    // file. It is the same statement about the same two places.
    let root = scratch("landing");
    let personal = scratch("landing-personal");
    catalogue(&root);
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);
    let quoting = the_mefaresh(&root, LINE);

    let backwards = quotation(&third, &quoting);
    let mut shard = girsa_link::store::Writer::default();
    shard.push(&backwards);
    shard.flush(&root).expect("the shard writes");
    let mut landing = girsa_link::inbound::Writer::default();
    landing.push(&backwards);
    landing.flush(&root).expect("the landing file writes");
    girsa_link::inbound::sort_and_index(&root, MEFARESH).expect("and is indexed");

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let found = quoted(&shelf, &quoting);
    let (cited, place) = the_one(&found);
    assert_eq!(cited.words, MEKOR);
    assert_eq!(place.opens(), Some(&third));

    cleared(&root, &personal);
}

// The name of the masechet, and a daf, in the letters a commentary is printed
// in. Written as code points so this file can be read in any terminal.
const BERAKHOT: &str = "\u{05D1}\u{05E8}\u{05DB}\u{05D5}\u{05EA}";
const DAF_BET_AMUD_ALEF: &str = "\u{05D1}.";

fn hebrew_lexicon() -> girsa_ref::Lexicon {
    let mut lexicon = girsa_ref::Lexicon::default();
    lexicon.add(
        girsa_ref::Work {
            slug: GEMARA.into(),
            he_title: BERAKHOT.into(),
            en_title: "Berakhot".into(),
        },
        &[BERAKHOT, "Berakhot"],
    );
    lexicon
}

#[test]
fn a_mekor_as_a_commentary_prints_it_is_found_inside_its_brackets() {
    // Bold on the opening words, the mekor in brackets with a prefix letter on
    // the name and the amud as a dot: `<b>...</b> (b-Berakhot 2.) ...`. The
    // offsets have to count into the line with its markup out, which is the
    // text a reader sees and the one every other offset here is counted in.
    let root = scratch("printed");
    let personal = scratch("printed-personal");
    catalogue(&root);
    let daf = vec![
        RawSegment {
            path: vec!["2a".into(), "1".into()],
            kind: SegmentKind::Text,
            text: FIRST.to_string(),
        },
        RawSegment {
            path: vec!["2a".into(), "2".into()],
            kind: SegmentKind::Text,
            text: SECOND.to_string(),
        },
        RawSegment {
            path: vec!["2b".into(), "1".into()],
            kind: SegmentKind::Text,
            text: THIRD.to_string(),
        },
    ];
    let gemara = ImportedWork::assemble_after(a_work(GEMARA), daf, &Previous::none());
    girsa_corpus::import::write(&root, &gemara).expect("the gemara writes");
    let on_2a = id_saying(&gemara, SECOND);
    let on_2b = id_saying(&gemara, THIRD);

    let opening = "\u{05DB}\u{05D3}\u{05D0}\u{05D9}\u{05EA}\u{05D0}";
    let closing = "\u{05E2}\u{05D9}\u{05D9}\u{05DF} \u{05E9}\u{05DD}";
    let mekor = format!("\u{05D1}{BERAKHOT} {DAF_BET_AMUD_ALEF}");
    let stored = format!("<b>{opening}</b> ({mekor}) {closing}");
    let quoting = the_mefaresh(&root, &stored);
    // One link into the amud the words name, and one into the next amud,
    // which the words do not name.
    quote(&root, &quoting, &[&on_2a, &on_2b]);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let mefaresh = shelf.read(MEFARESH).expect("the mefaresh opens");
    let standing = mefaresh.standing(&quoting);
    let links = girsa_app::touching(&shelf, shelf.repairs(), &standing).links;
    assert_eq!(links.len(), 2);
    let drawn = girsa_app::display::Shown::of(&stored, girsa_app::session::Pointing::Full);
    assert_eq!(drawn.text(), format!("{opening} ({mekor}) {closing}"));

    let found = in_the_words(&shelf, &hebrew_lexicon(), drawn.text(), &links);
    let (cited, place) = the_one(&found);
    // The prefix letter is not part of the name, and the brackets are not part
    // of the mekor.
    assert_eq!(cited.words, format!("{BERAKHOT} {DAF_BET_AMUD_ALEF}"));
    let on: String = drawn
        .text()
        .chars()
        .skip(cited.from)
        .take(cited.to - cited.from)
        .collect();
    assert_eq!(on, cited.words);
    assert_eq!(cited.says, format!("girsa:{GEMARA}/2a"));
    assert_eq!(
        place.opens(),
        Some(&on_2a),
        "the place on the amud the words name, and not the one on the next"
    );

    cleared(&root, &personal);
}

#[test]
fn a_link_into_another_sefer_at_the_same_address_holds_nothing() {
    // Two seforim are divided the same way, and `1:3` is a place in each. The
    // line names one of them and its only link is into the other.
    let root = scratch("other-sefer");
    let personal = scratch("other-sefer-personal");
    catalogue(&root);
    the_siman(&root);
    let other = ImportedWork::assemble_after(
        a_work(GEMARA),
        vec![seif(1, FIRST), seif(2, SECOND), seif(3, THIRD)],
        &Previous::none(),
    );
    girsa_corpus::import::write(&root, &other).expect("the other sefer writes");
    let elsewhere = id_saying(&other, THIRD);
    assert_eq!(elsewhere.path(), ["1", "3"]);
    let quoting = the_mefaresh(&root, LINE);
    quote(&root, &quoting, &[&elsewhere]);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert!(quoted(&shelf, &quoting).is_empty());

    cleared(&root, &personal);
}

// The chain. The same quotation is a hop of the walk back from the mefaresh
// to where he got it, and a hop is printed for a reader the way a row of the
// panel is. The walk itself stays in the names the rows were written with,
// where the rows agree with each other; what is held here is the row.

/// The catalogue again, dated, so the walk knows which way time runs: the
/// sefer is written before the mefaresh.
fn catalogue_dated(root: &Path) {
    std::fs::create_dir_all(root.join("works")).expect("a works dir");
    let body: String = [SEFER, MEFARESH]
        .iter()
        .map(|slug| {
            let mut work = a_work(slug);
            work.comp_date = Some(if *slug == SEFER {
                "1563 CE".to_string()
            } else {
                "1875 CE".to_string()
            });
            let line = serde_json::to_string(&work).expect("serializes");
            format!("{line}\n")
        })
        .collect();
    std::fs::write(root.join("works/index.jsonl"), body).expect("a catalogue");
}

/// The one hop back from the mefaresh's paragraph.
fn hop_back(root: &Path, personal: &Path, from: &SegmentId) -> girsa_app::chaining::Hop {
    let shelf = Shelf::open(root, personal).expect("the shelf opens");
    let timeline =
        girsa_corpus::era::Timeline::across(root, personal).expect("the catalogue reads");
    let names = girsa_app::Names::new(
        &shelf,
        Some(&timeline),
        girsa_app::session::Language::Hebrew,
        girsa_cite::CiteStyle::HebrewFull,
    );
    let mut graph = girsa_link::chain::Graph::new(root, &timeline, shelf.repairs());
    let mefaresh = shelf.read(MEFARESH).expect("the mefaresh opens");
    let standing = mefaresh.standing(from);
    let mut chain = girsa_app::chaining::walk(
        &mut graph,
        &names,
        from,
        girsa_link::chain::Direction::Back,
        girsa_link::chain::Limits::default(),
        &standing,
    );
    assert_eq!(chain.hops.len(), 1, "one quotation, one hop back");
    chain.hops.remove(0)
}

/// A shelf with the quotation on it, dated.
fn a_dated_quotation(root: &Path) -> (SegmentId, SegmentId) {
    catalogue_dated(root);
    let siman = the_siman(root);
    let third = id_saying(&siman, THIRD);
    let quoting = the_mefaresh(root, LINE);
    quote(root, &quoting, &[&third]);
    (quoting, third)
}

#[test]
fn a_chain_hop_onto_a_place_that_moved_is_named_where_it_is() {
    // Pushed one down. The hop used to print `1:3`, the address the row was
    // written with, which is another se'if's address now.
    let root = scratch("chain-pushed");
    let personal = scratch("chain-pushed-personal");
    let (quoting, third) = a_dated_quotation(&root);
    let before = hop_back(&root, &personal, &quoting);
    assert_eq!(before.at, third.to_string());

    let after = import(
        &root,
        vec![
            seif(1, FIRST),
            seif(2, SECOND),
            seif(
                3,
                "a se'if that upstream found missing and put back in its place",
            ),
            seif(4, THIRD),
            seif(5, FOURTH),
        ],
    );
    let now = id_saying(&after, THIRD);
    let hop = hop_back(&root, &personal, &quoting);
    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert_eq!(
        hop.address,
        printed(&shelf, &now),
        "the address it has today"
    );
    assert_ne!(hop.address, before.address);
    assert_eq!(hop.at, now.to_string(), "and that is the place it opens");
    assert!(!hop.gone);
    drop(shelf);
    cleared(&root, &personal);

    // Folded into its neighbour: the name the row has is not a place at all.
    let root = scratch("chain-folded");
    let personal = scratch("chain-folded-personal");
    let (quoting, _) = a_dated_quotation(&root);
    let folded = format!("{SECOND} {THIRD}");
    let after = import(
        &root,
        vec![seif(1, FIRST), seif(2, &folded), seif(3, FOURTH)],
    );
    let merged = id_saying(&after, &folded);
    let hop = hop_back(&root, &personal, &quoting);
    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert_eq!(hop.at, merged.to_string());
    assert_eq!(hop.address, printed(&shelf, &merged));
    assert!(!hop.gone);
    drop(shelf);
    cleared(&root, &personal);
}

#[test]
fn a_chain_hop_onto_a_place_that_was_deleted_says_so_and_has_no_address() {
    // Deleting se'if 3 moves se'if 4 up to `1:3`, and the hop printed `1:3`:
    // a chain running through words that were never part of it.
    let root = scratch("chain-gone");
    let personal = scratch("chain-gone-personal");
    let (quoting, third) = a_dated_quotation(&root);
    import(
        &root,
        vec![seif(1, FIRST), seif(2, SECOND), seif(3, FOURTH)],
    );

    let hop = hop_back(&root, &personal, &quoting);
    assert!(
        hop.gone,
        "the hop is still a hop, and says its place is gone"
    );
    assert_eq!(hop.address, "", "with no address to mistake for another's");
    assert_eq!(hop.at, third.to_string(), "under the name it had");
    assert_eq!(hop.work, SEFER);

    // On the wire the flag is there when it is true and absent when not, so
    // a chain over a corpus nothing was deleted from is the bytes it was.
    let sent = serde_json::to_value(&hop).expect("a hop serializes");
    assert_eq!(sent["gone"], serde_json::json!(true));

    cleared(&root, &personal);
}

// The fork. Its two sides are named through the same `of_stored` as a hop,
// and the witnesses are rows a reader follows too: a side or a witness that
// moved or was deleted has to be named where it is today, not where the graph
// wrote it.
const SIDE_A: &str = "taz";
const SIDE_B: &str = "shach";
const WITNESS: &str = "mishnah-berurah";

fn dated_work(slug: &str, comp_date: &str) -> Work {
    let mut work = a_work(slug);
    work.comp_date = Some(comp_date.to_string());
    work
}

fn catalogue_of(root: &Path, works: &[Work]) {
    std::fs::create_dir_all(root.join("works")).expect("a works dir");
    let body: String = works
        .iter()
        .map(|work| format!("{}\n", serde_json::to_string(work).expect("serializes")))
        .collect();
    std::fs::write(root.join("works/index.jsonl"), body).expect("a catalogue");
}

fn import_as(root: &Path, work: &Work, segments: Vec<RawSegment>) -> ImportedWork {
    let previous = Previous::on_the_shelf(root, &work.slug);
    let imported = ImportedWork::assemble_after(work.clone(), segments, &previous);
    girsa_corpus::import::write(root, &imported).expect("the sefer writes");
    imported
}

fn quoted_forks(root: &Path, personal: &Path, at: &SegmentId) -> girsa_app::chaining::Forked {
    let shelf = Shelf::open(root, personal).expect("the shelf opens");
    let timeline =
        girsa_corpus::era::Timeline::across(root, personal).expect("the catalogue reads");
    let names = girsa_app::Names::new(
        &shelf,
        Some(&timeline),
        girsa_app::session::Language::Hebrew,
        girsa_cite::CiteStyle::HebrewFull,
    );
    let mut graph = girsa_link::chain::Graph::new(root, &timeline, shelf.repairs());
    let sefer = shelf.read(SEFER).expect("the sefer opens");
    let standing = sefer.standing(at);
    girsa_app::chaining::forked(
        &mut graph,
        &names,
        at,
        girsa_link::chain::Limits::default(),
        &standing,
    )
}

#[test]
fn a_fork_side_or_witness_that_moved_or_was_deleted_is_named_where_it_is() {
    let root = scratch("fork-sides-moved");
    let personal = scratch("fork-sides-moved-personal");
    catalogue_of(
        &root,
        &[
            dated_work(SEFER, "1563 CE"),
            dated_work(SIDE_A, "1700 CE"),
            dated_work(SIDE_B, "1710 CE"),
            dated_work(WITNESS, "1900 CE"),
        ],
    );
    let siman = the_siman(&root);
    let third = id_saying(&siman, THIRD);

    let work_a = dated_work(SIDE_A, "1700 CE");
    let a = import_as(&root, &work_a, vec![seif(1, FIRST), seif(2, LINE)]);
    let a_at = id_saying(&a, LINE);

    let work_b = dated_work(SIDE_B, "1710 CE");
    let b = import_as(&root, &work_b, vec![seif(1, SECOND), seif(2, LINE)]);
    let b_at = id_saying(&b, LINE);

    let witness_work = dated_work(WITNESS, "1900 CE");
    let witness = import_as(
        &root,
        &witness_work,
        vec![
            seif(1, "an opening line"),
            seif(2, "the later posek quotes both readings"),
        ],
    );
    let witness_at = id_saying(&witness, "the later posek quotes both readings");
    quote_many(
        &root,
        &[
            (&a_at, &[&third]),
            (&b_at, &[&third]),
            (&witness_at, &[&a_at, &b_at]),
        ],
    );

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let before = quoted_forks(&root, &personal, &third);
    let pair = before
        .forks
        .iter()
        .find(|fork| {
            let works = [fork.a.work.as_str(), fork.b.work.as_str()];
            works.contains(&SIDE_A) && works.contains(&SIDE_B)
        })
        .expect("the two later seforim fork");
    let side_a = if pair.a.work == SIDE_A {
        &pair.a
    } else {
        &pair.b
    };
    let side_b = if pair.b.work == SIDE_B {
        &pair.b
    } else {
        &pair.a
    };
    assert_eq!(side_a.at, a_at.to_string());
    assert_eq!(side_a.address, printed(&shelf, &a_at));
    assert!(!side_a.gone);
    assert_eq!(side_b.at, b_at.to_string());
    assert_eq!(side_b.address, printed(&shelf, &b_at));
    assert!(!side_b.gone);
    let seen = pair
        .witnesses
        .iter()
        .find(|w| w.side.work == WITNESS)
        .expect("the later posek is the witness");
    assert_eq!(seen.steps, 1);
    assert_eq!(seen.side.at, witness_at.to_string());
    assert!(!seen.side.gone);
    drop(shelf);

    // The first side's quoting line is deleted; the second side's is pushed
    // down by a new opening se'if; the witness's only line is deleted too.
    import_as(&root, &work_a, vec![seif(1, FIRST)]);
    let pushed = import_as(
        &root,
        &work_b,
        vec![seif(1, "a new opening"), seif(2, SECOND), seif(3, LINE)],
    );
    let new_b_at = id_saying(&pushed, LINE);
    import_as(&root, &witness_work, vec![seif(1, "an opening line")]);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens again");
    let after = quoted_forks(&root, &personal, &third);
    let pair = after
        .forks
        .iter()
        .find(|fork| {
            let works = [fork.a.work.as_str(), fork.b.work.as_str()];
            works.contains(&SIDE_A) && works.contains(&SIDE_B)
        })
        .expect("the fork is still in the graph");
    let side_a = if pair.a.work == SIDE_A {
        &pair.a
    } else {
        &pair.b
    };
    let side_b = if pair.b.work == SIDE_B {
        &pair.b
    } else {
        &pair.a
    };

    assert!(side_a.gone, "the deleted side says it is gone");
    assert_eq!(side_a.address, "");
    assert_eq!(side_a.at, a_at.to_string());

    assert!(!side_b.gone, "the pushed side is still a place");
    assert_eq!(side_b.at, new_b_at.to_string());
    assert_eq!(side_b.address, printed(&shelf, &new_b_at));
    assert_ne!(side_b.address, "");
    assert_ne!(side_b.at, b_at.to_string());

    let seen = pair
        .witnesses
        .iter()
        .find(|w| w.side.work == WITNESS)
        .expect("the witness is still named");
    assert!(seen.side.gone, "a deleted witness says it is gone");
    assert_eq!(seen.side.address, "");
    assert_eq!(seen.side.at, witness_at.to_string());

    cleared(&root, &personal);
}
