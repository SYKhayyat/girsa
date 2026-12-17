//! Every daf in a shelf is reached by the citation that names it.
//!
//! # Why a population and not another case
//!
//! `a_place_typed_into_the_box_opens_there.rs` types the lines a review quoted —
//! three of them, then the abbreviations, then the numerals. Every one of those
//! is a line somebody thought of. The claim the mode makes is wider: *type the
//! name of a place and you open there*, for any place the shelf holds. So this
//! file **builds a shelf of generated dapim and asks the resolver about every
//! daf in it**, with the answer computed from the corpus rather than written
//! down beside each query.
//!
//! # The two halves, and which half is the oracle
//!
//! The citation a reader would type is spelled here from the corpus:
//! `girsa_ref::daf::to_hebrew` turns the canonical `2b` into `ב:`, and the sefer's
//! Hebrew title comes from the work record this file wrote. The place it must
//! land on is read off the generated segments — the first segment under that daf,
//! in ordinal order. Neither half is copied from a test somebody typed, so a daf
//! the resolver cannot spell, or one it spells and cannot find, is a failure and
//! not a case nobody wrote.
//!
//! # What this does not claim
//!
//! Se'if-level and siman-level citations are the other file's subject, with their
//! games of numerals and abbreviations, and they are not duplicated here. This is
//! the one shape with a mechanical oracle: a daf is a daf.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import;
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_corpus::work::Work;
use girsa_ref::resolve::Context;
use girsa_search::citation::Citations;
use serde_json::json;

const BERAKHOT: &str = "bavli/berakhot";

/// The dapim the shelf holds, and how many se'ifim on each.
///
/// Generated from two lists of numbers rather than typed as a list of addresses:
/// a fence over a corpus somebody wrote out is a fence over what they imagined.
fn addresses() -> Vec<Vec<String>> {
    // Two amudim per daf, daf 2 to daf 6 and then daf 10 — a hole on purpose, so
    // a resolver that counted instead of reading would land a daf out.
    let mut out = Vec::new();
    for daf in [2u32, 3, 4, 5, 6, 10] {
        // The canonical spelling the resolver reads: `2a` and `2b`, not a mark.
        for amud in ["a", "b"] {
            for seif in 1..=3u32 {
                out.push(vec![format!("{daf}{amud}"), seif.to_string()]);
            }
        }
    }
    out
}

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&root);
    root
}

/// A shelf of the generated dapim, and the lexicon that names the sefer.
fn shelf(name: &str) -> PathBuf {
    let root = scratch(name);
    let schemas = root.join("schemas");
    std::fs::create_dir_all(&schemas).expect("a schema directory");
    let schema = json!({
        "title": "Berakhot",
        "heTitle": "ברכות",
        "categories": ["Talmud", "Bavli", "Seder Zeraim"],
        "schema": { "titles": [
            { "text": "בְּרָכוֹת", "lang": "he" },
            { "text": "ברכו'", "lang": "he" },
        ]},
    });
    std::fs::write(schemas.join("Berakhot.json"), schema.to_string()).expect("a schema");
    let built = girsa_corpus::lexicon::from_schemas(&schemas).expect("a schema that reads");
    assert_eq!(built.works, 1);
    std::fs::write(root.join("lexicon.tsv"), built.tsv).expect("a lexicon");

    let work = Work {
        slug: BERAKHOT.to_string(),
        he_title: "ברכות".into(),
        en_title: "Berakhot".into(),
        categories: vec!["Talmud".into(), "Bavli".into()],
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
    let dir = import::work_dir(&root, BERAKHOT);
    std::fs::create_dir_all(&dir).expect("a work directory");
    std::fs::write(
        dir.join("work.json"),
        serde_json::to_string(&work).expect("a work"),
    )
    .expect("work.json");
    let mut body = String::new();
    for (n, address) in (1u32..).zip(addresses()) {
        let id = SegmentId::new(BERAKHOT, address.clone(), Ordinal::root(n));
        body.push_str(&format!(
            "{}\n",
            json!({"id": id.to_string(), "kind": "text", "text": format!("שורה {n}")})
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

/// The first segment under each address, computed from the corpus.
fn firsts(root: &Path) -> Vec<(Vec<String>, SegmentId)> {
    let read = import::read_back(root, BERAKHOT).expect("reading the work back");
    let written = addresses();
    assert_eq!(
        read.segments.len(),
        written.len(),
        "the corpus does not hold everything the generator wrote"
    );
    // The **id** comes from the corpus and the **daf** from the generator's own
    // input, so neither half is an expectation typed beside a query.
    let mut out: Vec<(Vec<String>, SegmentId)> = Vec::new();
    for (address, segment) in written.iter().zip(read.segments) {
        let daf = address.first().cloned().expect("every address names a daf");
        if out.iter().all(|(seen, _)| seen[0] != daf) {
            out.push((vec![daf], segment.id.clone()));
        }
    }
    out
}

/// The line a reader types for a daf, spelled from the canonical address.
fn typed(he_title: &str, daf: &str) -> String {
    // `to_hebrew` is the resolver's own spelling: `2a` → `ב.`, `2b` → `ב:`. When
    // it has no spelling the citation cannot be typed at all, and that is a
    // failure of this fence rather than a case to leave out.
    let spelled = girsa_ref::daf::to_hebrew(daf).unwrap_or_else(|| {
        panic!("the resolver has no Hebrew spelling for the canonical daf `{daf}`")
    });
    format!("{he_title} {spelled}")
}

#[test]
fn every_daf_in_the_corpus_is_reached_by_the_citation_that_names_it() {
    let root = shelf("girsa-citation-population");
    let bar = Citations::open(&root, None).expect("a lexicon");
    let dapim = firsts(&root);
    assert!(
        dapim.len() >= 8,
        "the generated shelf lost its dapim: {}",
        dapim.len()
    );

    let mut wrong = Vec::new();
    for (address, expected) in &dapim {
        let daf = address.first().expect("a daf").clone();
        let line = typed("ברכות", &daf);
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
fn the_population_is_the_whole_shelf_and_not_a_sample_of_it() {
    // A fence whose population quietly shrank to one daf would still be green.
    // The shelf is generated from `addresses()`, so the count of dapim in it is
    // known here — and it is asked for, not assumed.
    let root = shelf("girsa-citation-count");
    let expected: std::collections::BTreeSet<String> = addresses()
        .into_iter()
        .map(|address| address[0].clone())
        .collect();
    let corpus: std::collections::BTreeSet<String> = firsts(&root)
        .into_iter()
        .map(|(address, _)| address[0].clone())
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(corpus, expected, "the corpus lost a daf on the way in");
}
