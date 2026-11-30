//! A place typed into the search box opens the sefer there (#67 F8).
//!
//! The Otzar HaBina review (`docs/otzar-habina-review.md`, F8) lists what that
//! site's reference jump is good at: it expands the abbreviations of the
//! Shulchan Arukh and its chalakim, reads Hebrew numerals in the order they are
//! written, tells the two sides of a daf apart, and opens the place instead of
//! searching for the words. Its verdict was that Girsa has the mechanism and
//! should hold the site's cases as a regression list. This file is that list.
//!
//! # What is being asked, and of what
//!
//! [`Citations::look_up`] is what the search bar's citation mode calls, so a
//! case here is a line a reader types into the box. The answer is the segment
//! it lands on, which is stricter than what the resolver returns: a citation
//! that resolves to an address the sefer does not have is not a landing.
//!
//! The lexicon is not written by hand. The Hebrew spellings below are the ones
//! Sefaria's own index records list for these three works (read from
//! `sefaria.org/api/v2/raw/index/<title>` on 2026-11-30), put into schema files
//! and turned into `lexicon.tsv` by [`girsa_corpus::lexicon::from_schemas`],
//! which is the function `girsa-import` writes the shipped lexicon with. A
//! lexicon typed out to fit the cases would pass whatever the import step did.
//!
//! # With no mode chosen
//!
//! The site's reader does not pick a mode, and neither does most of ours. The
//! bar's ordinary answer to a line that also reads as a place is the words
//! searched for, with the place put above the hits as an offer
//! ([`Answer::Segments`]'s `landing`). The last tests type the same lines that
//! way: the search still runs, the offer is the same place, and a line that
//! names nothing that is there is offered nothing.
//!
//! # What it does not show
//!
//! Three works stand on this shelf. On a full shelf a short name can belong to
//! a second sefer and the same line becomes a choice, which is correct and is
//! held elsewhere (`citation.rs`, the Orach Chayim of the Tur). The site's
//! multi-volume case is the Mishnah Berurah, which that site splits into books
//! by volume; here it is one work, so there is no volume to pick and no case.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import;
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_corpus::work::{slug_of, Source, Work};
use girsa_ref::resolve::Context;
use girsa_search::bar::{Answer, Bar};
use girsa_search::chips::Chips;
use girsa_search::citation::{Citations, NearMiss};
use girsa_search::facets::Catalogue;
use girsa_search::index::{BuildReport, Paging, SearchIndex};
use serde_json::json;

const ORACH_CHAYIM: &str = "shulchan-arukh/orach-chayim";
const CHOSHEN_MISHPAT: &str = "shulchan-arukh/choshen-mishpat";
const BERAKHOT: &str = "bavli/berakhot";

/// One work as Sefaria's schema names it: the two headline titles, where it is
/// filed, and the Hebrew spellings its index record lists.
struct Named {
    en: &'static str,
    he: &'static str,
    categories: &'static [&'static str],
    spellings: &'static [&'static str],
}

const NAMED: [Named; 3] = [
    Named {
        en: "Shulchan Arukh, Orach Chayim",
        he: "שולחן ערוך, אורח חיים",
        categories: &["Halakhah", "Shulchan Arukh"],
        spellings: &[
            "שולחן ערוך אורח חיים",
            "שו\"ע או\"ח",
            "שלחן ערוך או\"ח",
            "שולחן ערוך או\"ח",
            "או\"ח",
            "שו״ע או״ח",
            "שו”ע או”ח",
            "שלחן ערוך או״ח",
            "שלחן ערוך או”ח",
            "שולחן ערוך או״ח",
            "שולחן ערוך או”ח",
            "או״ח",
            "או”ח",
            "אורח חיים",
        ],
    },
    Named {
        en: "Shulchan Arukh, Choshen Mishpat",
        he: "שולחן ערוך, חושן משפט",
        categories: &["Halakhah", "Shulchan Arukh"],
        spellings: &[
            "שולחן ערוך חושן משפט",
            "שו\"ע ח\"מ",
            "שו\"ע חו\"מ",
            "שלחן ערוך חו\"מ",
            "שולחן ערוך חו\"מ",
            "חו\"מ",
            "ח\"מ",
            "חו\"מ סי'",
            "ח\"מ סי'",
            "חו״מ",
            "שו״ע ח״מ",
            "שו”ע ח”מ",
            "שו״ע חו״מ",
            "שו”ע חו”מ",
            "שלחן ערוך חו״מ",
            "שלחן ערוך חו”מ",
            "שולחן ערוך חו״מ",
            "שולחן ערוך חו”מ",
            "חו”מ",
            "ח״מ",
            "ח”מ",
            "חו״מ סי'",
            "חו”מ סי'",
            "ח״מ סי'",
            "ח”מ סי'",
            "חושן משפט",
        ],
    },
    Named {
        en: "Berakhot",
        he: "ברכות",
        categories: &["Talmud", "Bavli", "Seder Zeraim"],
        spellings: &["בְּרָכוֹת", "ברכו'"],
    },
];

/// A corpus root holding the three works, with a lexicon made from schemas.
fn shelf(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&root);
    let schemas = root.join("schemas");
    std::fs::create_dir_all(&schemas).expect("a schema directory");

    for named in &NAMED {
        let titles: Vec<_> = named
            .spellings
            .iter()
            .map(|text| json!({ "text": text, "lang": "he" }))
            .collect();
        let schema = json!({
            "title": named.en,
            "heTitle": named.he,
            "categories": named.categories,
            "schema": { "titles": titles },
        });
        let file = schemas.join(format!("{}.json", named.en.replace(' ', "_")));
        std::fs::write(file, schema.to_string()).expect("a schema");
    }
    let built = girsa_corpus::lexicon::from_schemas(&schemas).expect("schemas that read");
    assert_eq!((built.works, built.skipped), (3, 0));
    std::fs::write(root.join("lexicon.tsv"), built.tsv).expect("a lexicon");

    // Only the simanim and dapim the cases name, each with a neighbour on both
    // sides, so that a numeral read one out lands on a real segment and fails
    // the comparison instead of coming back as *not there*.
    let seifim = |simanim: std::ops::RangeInclusive<u32>| -> Vec<Vec<String>> {
        simanim
            .flat_map(|siman| (1..=4u32).map(move |seif| vec![siman.to_string(), seif.to_string()]))
            .collect()
    };
    write_segments(&root, ORACH_CHAYIM, &seifim(252..=254));
    write_segments(&root, CHOSHEN_MISHPAT, &seifim(189..=191));
    let lines: Vec<Vec<String>> = ["2a", "2b", "3a"]
        .iter()
        .flat_map(|amud| (1..=3u32).map(move |line| vec![(*amud).to_string(), line.to_string()]))
        .collect();
    write_segments(&root, BERAKHOT, &lines);
    root
}

fn write_segments(root: &Path, slug: &str, addresses: &[Vec<String>]) {
    let mut body = String::new();
    for (n, address) in (1u32..).zip(addresses) {
        let id = SegmentId::new(slug, address.clone(), Ordinal::root(n));
        body.push_str(&format!(
            "{{\"id\":\"{id}\",\"kind\":\"text\",\"text\":\"{n}\"}}\n"
        ));
    }
    let dir = import::work_dir(root, slug);
    std::fs::create_dir_all(&dir).expect("a work directory");
    std::fs::write(dir.join("segments.jsonl"), body).expect("segments");
}

/// Where a typed line lands, or a sentence about why it is not one place.
fn lands_on(bar: &Citations, typed: &str) -> String {
    let found = bar.look_up(typed, &Context::default());
    match found.only() {
        Some(place) => place.run.first.to_string(),
        None => format!(
            "NOT ONE PLACE: {:?}, {} places, near {:?}",
            found.resolution,
            found.places.len(),
            found.near
        ),
    }
}

const SIMAN_253_SEIF_2: &str = "girsa:shulchan-arukh/orach-chayim/253:2#6";
const SIMAN_190_SEIF_3: &str = "girsa:shulchan-arukh/choshen-mishpat/190:3#7";
const DAF_2A: &str = "girsa:bavli/berakhot/2a:1#1";
const DAF_2B: &str = "girsa:bavli/berakhot/2b:1#4";

/// Every line in `cases` typed into the box, against where it should open.
fn check(name: &str, cases: &[(&str, &str)]) {
    let root = shelf(name);
    let bar = Citations::open(&root, None).expect("a lexicon");
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(typed, place)| {
            let landed = lands_on(&bar, typed);
            (landed != *place).then(|| format!("{typed}\n  wanted {place}\n  got    {landed}"))
        })
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_three_lines_the_review_quotes_open_where_they_say() {
    // Word for word as F8 gives them: a chelek by its own name, a daf with the
    // colon that means its second side, and the Shulchan Arukh abbreviated
    // twice over with the Hebrew gershayim character.
    check(
        "girsa-a-place-typed-three",
        &[
            ("חושן משפט קצ ג", SIMAN_190_SEIF_3),
            ("ברכות ב:", DAF_2B),
            ("שו״ע או״ח רנג ב", SIMAN_253_SEIF_2),
        ],
    );
}

#[test]
fn an_abbreviation_reaches_its_sefer_whichever_mark_it_was_typed_with() {
    // The three abbreviations the site expands, alone and together. A reader's
    // keyboard gives the ASCII quote, the Hebrew gershayim or a curly quote, and
    // which one it was is not part of the name.
    check(
        "girsa-a-place-typed-abbreviations",
        &[
            ("שו\"ע או\"ח רנג ב", SIMAN_253_SEIF_2),
            ("שו״ע או״ח רנג ב", SIMAN_253_SEIF_2),
            ("שו”ע או”ח רנג ב", SIMAN_253_SEIF_2),
            ("או״ח רנג ב", SIMAN_253_SEIF_2),
            ("או\"ח רנג ב", SIMAN_253_SEIF_2),
            ("שו״ע חו״מ קצ ג", SIMAN_190_SEIF_3),
            ("חו״מ קצ ג", SIMAN_190_SEIF_3),
            ("חו\"מ קצ ג", SIMAN_190_SEIF_3),
        ],
    );
}

#[test]
fn a_hebrew_numeral_is_the_number_it_spells_and_not_its_neighbour() {
    // Three letters and two letters, bare, marked as numerals, joined by a
    // colon, and introduced by the words for siman and se'if, whole and cut
    // short. The simanim on either side are on the shelf, so a numeral read one
    // out would land there and be compared, instead of merely not landing.
    check(
        "girsa-a-place-typed-numerals",
        &[
            ("או״ח רנג ב", SIMAN_253_SEIF_2),
            ("או״ח רנ״ג ב׳", SIMAN_253_SEIF_2),
            ("או״ח רנג:ב", SIMAN_253_SEIF_2),
            ("או״ח סימן רנג סעיף ב", SIMAN_253_SEIF_2),
            ("או״ח סי' רנג סע' ב", SIMAN_253_SEIF_2),
            ("או״ח רנב ד", "girsa:shulchan-arukh/orach-chayim/252:4#4"),
            ("או״ח רנד א", "girsa:shulchan-arukh/orach-chayim/254:1#9"),
            ("חושן משפט ק״צ ג׳", SIMAN_190_SEIF_3),
            ("חו״מ סי' קצ ג", SIMAN_190_SEIF_3),
            (
                "חושן משפט קצא א",
                "girsa:shulchan-arukh/choshen-mishpat/191:1#9",
            ),
        ],
    );
}

#[test]
fn the_two_sides_of_a_daf_are_two_places() {
    // A full stop is the first side and a colon the second, which is the
    // notation of the printed Shas; the amud can also be written out as an
    // abbreviation. The same letter with the other mark must not open the
    // same page.
    check(
        "girsa-a-place-typed-amudim",
        &[
            ("ברכות ב.", DAF_2A),
            ("ברכות ב:", DAF_2B),
            ("ברכות ב ע\"א", DAF_2A),
            ("ברכות ב ע״ב", DAF_2B),
            ("ברכות ג.", "girsa:bavli/berakhot/3a:1#7"),
            ("ברכו' ב:", DAF_2B),
        ],
    );
}

#[test]
fn a_place_the_sefer_does_not_have_is_not_opened() {
    // What keeps the four lists above from passing on a shelf that says yes to
    // everything: the sefer is here, the siman is not, and the answer is the
    // sefer offered as a near miss rather than the nearest siman opened.
    let root = shelf("girsa-a-place-typed-absent");
    let bar = Citations::open(&root, None).expect("a lexicon");
    let found = bar.look_up("או״ח תרצ א", &Context::default());
    let _ = std::fs::remove_dir_all(&root);
    assert!(found.places.is_empty(), "{:?}", found.places);
    assert!(
        found.near.iter().any(|near| matches!(
            near,
            NearMiss::AddressNotThere { work, .. } if work == ORACH_CHAYIM
        )),
        "{:?}",
        found.near
    );
}

/// The search bar over the same shelf, with every segment on it indexed.
fn bar(root: &Path) -> Bar {
    let works: Vec<Work> = NAMED
        .iter()
        .map(|named| {
            let categories: Vec<String> =
                named.categories.iter().map(ToString::to_string).collect();
            Work {
                slug: slug_of(named.en, &categories),
                he_title: named.he.to_string(),
                en_title: named.en.to_string(),
                categories,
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
        })
        .collect();

    let mut index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    let mut segments = 0;
    for work in &works {
        let file = import::work_dir(root, &work.slug).join("segments.jsonl");
        let body = std::fs::read_to_string(&file).expect("the segments of a work on the shelf");
        for line in body.lines() {
            let segment: import::Segment = serde_json::from_str(line).expect("a segment");
            writer.add(&segment, &[]).expect("adding a segment");
            segments += 1;
        }
    }
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    index
        .declare(BuildReport {
            works: works.len(),
            segments,
            link_types: true,
        })
        .expect("declaring what went in");
    Bar::new(index, Catalogue::of(&works), root, None)
}

/// What a line typed with no mode chosen is offered above its hits: the place,
/// `nothing offered`, or a sentence about an answer that was not a search.
fn offered(bar: &Bar, typed: &str) -> String {
    match bar.ask(
        typed,
        &Chips::default(),
        Paging::first(),
        &Context::default(),
    ) {
        Answer::Segments { landing: None, .. } => "nothing offered".to_string(),
        Answer::Segments {
            landing: Some(landing),
            ..
        } => match landing.only() {
            Some(place) => place.run.first.to_string(),
            None => format!("OFFERED, AND NOT ONE PLACE: {:?}", landing.places),
        },
        other => format!("NOT A SEARCH: {other:?}"),
    }
}

#[test]
fn with_no_mode_chosen_the_words_are_searched_for_and_the_place_is_offered() {
    // The review's three lines again, typed the way the site's reader types
    // them: into the box, with nothing chosen. The answer is still a search for
    // the words, which is what was asked, and the place is the offer above it.
    let root = shelf("girsa-a-place-typed-offered");
    let bar = bar(&root);
    let cases = [
        ("חושן משפט קצ ג", SIMAN_190_SEIF_3),
        ("ברכות ב:", DAF_2B),
        ("שו״ע או״ח רנג ב", SIMAN_253_SEIF_2),
    ];
    let got: Vec<(&str, String)> = cases
        .iter()
        .map(|(typed, _)| (*typed, offered(&bar, typed)))
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    for ((typed, place), (_, landed)) in cases.iter().zip(&got) {
        assert_eq!(landed, place, "{typed}");
    }
}

#[test]
fn with_no_mode_chosen_a_line_that_names_nothing_here_is_offered_nothing() {
    // Nobody asked for a place, so there is no near miss to report: a siman
    // the sefer does not have and a sefer the lexicon does not know are each
    // a search for words with nothing above it.
    let root = shelf("girsa-a-place-typed-not-offered");
    let bar = bar(&root);
    let lines = ["או״ח תרצ א", "יורה דעה א א"];
    let got: Vec<String> = lines.iter().map(|typed| offered(&bar, typed)).collect();
    let _ = std::fs::remove_dir_all(&root);
    for (typed, landed) in lines.iter().zip(&got) {
        assert_eq!(landed, "nothing offered", "{typed}");
    }
}
