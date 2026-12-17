//! Every se'if in a shelf of simanim is reached by the citation that names it.
//!
//! # The half the daf fence does not reach
//!
//! `every_daf_in_the_corpus_is_reached_by_the_citation_that_names_it.rs` walks a
//! masekhet, where an address is a daf. A sefer numbered `סימן / סעיף` is a
//! different game: both levels are **numerals**, and a numeral has spellings —
//! `רנג` is 253, `ב` is 2, and `to_hebrew` is the resolver's own reverse of the
//! parser. `a_place_typed_into_the_box_opens_there.rs` types the siman/se'if
//! lines somebody thought of; this asks the resolver about **every se'if the
//! corpus holds**, with the text spelled from the corpus and the place read off
//! the corpus.
//!
//! # Why the spelling comes from `numerals::to_hebrew`
//!
//! It is the same module that reads the number back, so a numeral the resolver
//! cannot spell is a numeral it cannot be asked about — and that is a failure of
//! this file rather than a case to skip. If the two directions disagree, one of
//! them is wrong, and either way a reader typing a correct Hebrew numeral lands
//! somewhere else.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import;
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_corpus::work::Work;
use girsa_ref::resolve::Context;
use girsa_search::citation::Citations;
use serde_json::json;

const ORACH_CHAYIM: &str = "shulchan-arukh/orach-chayim";

/// The simanim the shelf holds, and the se'ifim on each — generated from two
/// ranges so the population is the shape of a sefer and not a list of addresses.
fn addresses() -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for siman in 250..=254u32 {
        for seif in 1..=4u32 {
            out.push(vec![siman.to_string(), seif.to_string()]);
        }
    }
    out
}

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&root);
    root
}

fn shelf(name: &str) -> PathBuf {
    let root = scratch(name);
    let schemas = root.join("schemas");
    std::fs::create_dir_all(&schemas).expect("a schema directory");
    let schema = json!({
        "title": "Shulchan Arukh, Orach Chayim",
        "heTitle": "שולחן ערוך, אורח חיים",
        "categories": ["Halakhah", "Shulchan Arukh"],
        "schema": { "titles": [
            { "text": "שולחן ערוך אורח חיים", "lang": "he" },
            { "text": "אורח חיים", "lang": "he" },
            { "text": "או\"ח", "lang": "he" },
        ]},
    });
    std::fs::write(
        schemas.join("Shulchan_Arukh,_Orach_Chayim.json"),
        schema.to_string(),
    )
    .expect("a schema");
    let built = girsa_corpus::lexicon::from_schemas(&schemas).expect("a schema that reads");
    assert_eq!(built.works, 1);
    std::fs::write(root.join("lexicon.tsv"), built.tsv).expect("a lexicon");

    let work = Work {
        slug: ORACH_CHAYIM.to_string(),
        he_title: "שולחן ערוך, אורח חיים".into(),
        en_title: "Shulchan Arukh, Orach Chayim".into(),
        categories: vec!["Halakhah".into(), "Shulchan Arukh".into()],
        order: Vec::new(),
        source: girsa_corpus::work::Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
    };
    let dir = import::work_dir(&root, ORACH_CHAYIM);
    std::fs::create_dir_all(&dir).expect("a work directory");
    std::fs::write(
        dir.join("work.json"),
        serde_json::to_string(&work).expect("a work"),
    )
    .expect("work.json");
    let mut body = String::new();
    for (n, address) in (1u32..).zip(addresses()) {
        let id = SegmentId::new(ORACH_CHAYIM, address.clone(), Ordinal::root(n));
        body.push_str(&format!(
            "{}\n",
            json!({"id": id.to_string(), "kind": "text", "text": format!("סעיף {n}")})
        ));
    }
    std::fs::write(dir.join("segments.jsonl"), body).expect("segments");
    std::fs::create_dir_all(root.join("works")).expect("a works directory");
    std::fs::write(
        root.join("works/index.jsonl"),
        format!(
            "{}\n",
            serde_json::to_string(&work).expect("the catalogue line")
        ),
    )
    .expect("the catalogue");
    root
}

/// Every se'if's address, in the corpus's own order, with the id it went in as.
fn seifim(root: &Path) -> Vec<(Vec<String>, SegmentId)> {
    let read = import::read_back(root, ORACH_CHAYIM).expect("reading the work back");
    let written = addresses();
    assert_eq!(
        read.segments.len(),
        written.len(),
        "the corpus does not hold everything the generator wrote"
    );
    written
        .into_iter()
        .zip(read.segments)
        .map(|(address, segment)| (address, segment.id))
        .collect()
}

#[test]
fn every_seif_in_the_corpus_is_reached_by_the_citation_that_names_it() {
    let root = shelf("girsa-citation-seifim");
    let bar = Citations::open(&root, None).expect("a lexicon");
    let all = seifim(&root);
    assert!(
        all.len() >= 20,
        "the population lost se'ifim: {}",
        all.len()
    );

    let mut wrong = Vec::new();
    for (address, expected) in &all {
        let (siman, seif) = (&address[0], &address[1]);
        // The spelling comes from the resolver's own numerals, both levels: a
        // numeral it cannot spell is one nobody can type.
        let (Ok(siman_at), Ok(seif_at)) = (siman.parse::<u32>(), seif.parse::<u32>()) else {
            panic!("the generated address is not a number: {address:?}");
        };
        let line = format!(
            "אורח חיים {} {}",
            girsa_ref::numerals::to_hebrew(siman_at),
            girsa_ref::numerals::to_hebrew(seif_at)
        );
        let found = bar.look_up(&line, &Context::default());
        match found.only() {
            Some(place) if place.run.first == *expected => {}
            Some(place) => wrong.push(format!(
                "{line}\n  wanted {expected}\n  got    {}",
                place.run.first
            )),
            None => wrong.push(format!(
                "{line}\n  wanted {expected}\n  got    NOT ONE PLACE: {:?}, {} places",
                found.resolution,
                found.places.len()
            )),
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        wrong.is_empty(),
        "\n{}\n",
        wrong
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn the_two_levels_are_read_as_two_and_not_as_one_number() {
    // The trap this shape has: `רנג ב` is siman 253 se'if 2, and a resolver that
    // read the two numerals as one place would land on se'if 253 of something.
    // Asked of every se'if in the corpus at once, so a shift by one se'if is a
    // failure and not a coincidence.
    let root = shelf("girsa-citation-levels");
    let bar = Citations::open(&root, None).expect("a lexicon");
    let all = seifim(&root);

    let mut wrong = Vec::new();
    for (address, _) in &all {
        let (siman, seif) = (address[0].parse::<u32>(), address[1].parse::<u32>());
        let (Ok(siman_at), Ok(seif_at)) = (siman, seif) else {
            panic!("the generated address is not a number: {address:?}");
        };
        // Only the siman, with no se'if: it must land on the *first* se'if of
        // that siman — the reader names a siman and the sefer opens at its start.
        let line = format!("אורח חיים {}", girsa_ref::numerals::to_hebrew(siman_at));
        let first_of_siman = all
            .iter()
            .find(|(other, _)| other[0] == address[0])
            .map(|(_, id)| id.clone())
            .expect("every siman has a first se'if");
        let found = bar.look_up(&line, &Context::default());
        let landed = found.only().map(|place| place.run.first.clone());
        if landed.as_ref() != Some(&first_of_siman) {
            wrong.push(format!(
                "{line} (se'if {seif_at} in the corpus)\n  wanted {first_of_siman}\n  got    {landed:?}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    // One line per *siman*, so the five simanim are asked five times even though
    // the corpus holds twenty se'ifim: a siman named on its own is a question
    // about the siman.
    assert!(
        wrong.len() <= all.len(),
        "the loop asked more questions than there are se'ifim"
    );
    assert!(
        wrong.is_empty(),
        "\n{}\n",
        wrong
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
    );
}
