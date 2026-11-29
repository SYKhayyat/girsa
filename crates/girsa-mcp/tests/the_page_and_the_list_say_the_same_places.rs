//! A word lit up on the page, and the list of every place it is said (#48).
//!
//! # The claim
//!
//! A concordance is two things a reader sees at once: the word marked wherever
//! it stands in the sefer in front of them, and a list of every place the
//! shelf says it. They are answered by two different programs —
//! `girsa_app::inside::said` scans the open sefer and needs no index;
//! `girsa_search::concordance` reads the index and never opens a sefer — and a
//! reader counting the marks on a daf against the rows beside it is checking
//! one against the other whether anybody meant them to or not.
//!
//! So this holds them to each other, for **every word** of a sefer and not for
//! the three anybody thought to try: the segments the page marks are the
//! segments the list lists, and when a word stands in no place they both say
//! none.
//!
//! **Segments, not marks.** A place in the list is a line, so a line that says
//! the word twice is one row beside two marks, and this compares the lines.
//! Nothing here checks the character offsets the page marks at; those are
//! `girsa_app::inside`'s own tests.
//!
//! # Why it is here
//!
//! This is the only crate that has both. `girsa-app` does not depend on
//! `girsa-search` — they are siblings on purpose — and the Tauri shell, where
//! the two meet for the window, has no tests. `girsa-mcp` already builds the
//! fixture shelf with its index for exactly this kind of question.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use girsa_app::session::Pointing;
use girsa_app::CiteStyle;
use girsa_mcp::Server;

fn server() -> Server {
    let shelf = girsa_fixture::indexed();
    let mut server = Server::open(shelf.root(), shelf.personal(), shelf.index())
        .unwrap_or_else(|e| panic!("the fixture server will not open: {e}"));
    let hello = ask(
        &mut server,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
    );
    assert_eq!(hello["result"]["protocolVersion"], json!("2025-06-18"));
    server
}

fn ask(server: &mut Server, method: &str, params: Value) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let answer = server
        .serve(&line.to_string())
        .expect("a call with an id is answered");
    serde_json::from_str(&answer).expect("the answer is json")
}

/// The segments the engine lists for `form` in one sefer, and its count.
fn listed(server: &mut Server, form: &str, slug: &str) -> (BTreeSet<String>, u64) {
    let answered = ask(
        server,
        "tools/call",
        json!({"name": "concordance", "arguments": {"form": form, "in_": slug, "limit": 500}}),
    );
    let found = &answered["result"]["structuredContent"];
    let places = found["places"]
        .as_array()
        .unwrap_or_else(|| panic!("{form} in {slug}: {answered}"));
    (
        places
            .iter()
            .map(|place| place["id"].as_str().expect("an id").to_string())
            .collect(),
        found["total"].as_u64().expect("a total"),
    )
}

/// The segments the page marks for `form` in one sefer.
fn marked(server: &Server, form: &str, slug: &str) -> BTreeSet<String> {
    let sefer = server.sefer(slug).expect("the sefer opens");
    girsa_app::inside::said(&sefer, form, Pointing::Full, CiteStyle::HebrewFull)
        .places
        .into_iter()
        .map(|place| place.id)
        .collect()
}

/// Every form a sefer says, with the segments that say it — counted here, from
/// the sefer's own words, so the test does not take either side's word for it.
fn forms_of(server: &Server, slug: &str) -> BTreeMap<String, BTreeSet<String>> {
    let sefer = server.sefer(slug).expect("the sefer opens");
    let mut forms: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for segment in &sefer.segments {
        let shown = girsa_app::display::Shown::of(&segment.text, Pointing::Full);
        girsa_hebrew::for_each_token(shown.text(), |word, _, _| {
            forms
                .entry(word.to_string())
                .or_default()
                .insert(segment.id.to_string());
        });
    }
    forms
}

/// The seforim of the fixture that have words in them, by slug.
fn seforim(server: &mut Server) -> Vec<String> {
    let fixture = girsa_fixture::indexed();
    let shelf = girsa_app::shelf::Shelf::open(fixture.root(), fixture.personal())
        .expect("the fixture shelf opens");
    shelf
        .works()
        .iter()
        .map(|work| work.slug.clone())
        .filter(|slug| {
            server
                .sefer(slug)
                .is_ok_and(|open| !open.segments.is_empty())
        })
        .collect()
}

#[test]
fn every_word_of_every_sefer_is_marked_where_it_is_listed() {
    let mut server = server();
    let slugs = seforim(&mut server);
    assert!(slugs.len() > 5, "the fixture shelf is {slugs:?}");
    let mut asked = 0usize;
    for slug in &slugs {
        for (form, said_in) in forms_of(&server, slug) {
            let page = marked(&server, &form, slug);
            let (list, total) = listed(&mut server, &form, slug);
            assert_eq!(
                page, said_in,
                "{form} in {slug}: the page marks other segments than the ones that say it"
            );
            assert_eq!(
                list, page,
                "{form} in {slug}: the list and the page disagree about where it is said"
            );
            assert_eq!(
                total as usize,
                page.len(),
                "{form} in {slug}: the count beside the list is not the places on the page"
            );
            asked += 1;
        }
    }
    // Not vacuous: a shelf with no words in it would pass everything above.
    assert!(asked > 200, "only {asked} forms were asked about");
}

#[test]
fn a_word_the_sefer_only_says_inside_another_is_in_no_place_on_either_side() {
    // The failure a concordance must not have: `ריש` is inside `ברישא`, which
    // the fixture's Berakhot says, and it is not a word of it. A page that
    // marked it would be showing a count the list beside it does not have.
    let mut server = server();
    let slug = "bavli/berakhot";
    let forms = forms_of(&server, slug);
    assert!(forms.contains_key("ברישא"), "the fixture moved: {slug}");
    assert!(!forms.contains_key("ריש"), "the fixture moved: {slug}");
    assert!(marked(&server, "ריש", slug).is_empty());
    let (list, total) = listed(&mut server, "ריש", slug);
    assert!(list.is_empty() && total == 0, "{list:?} {total}");
}

#[test]
fn a_program_reaches_every_place_a_stretch_at_a_time() {
    // The same promise the window makes, for the end with no window: `from`
    // walks the list, and the stretches laid end to end are the list.
    let mut server = server();
    let ask_from = |server: &mut Server, from: u64| {
        let answered = ask(
            server,
            "tools/call",
            json!({"name": "concordance", "arguments": {"form": "כארי", "limit": 2, "from": from}}),
        );
        answered["result"]["structuredContent"].clone()
    };
    let whole = ask(
        &mut server,
        "tools/call",
        json!({"name": "concordance", "arguments": {"form": "כארי", "limit": 500}}),
    );
    let whole: Vec<String> = whole["result"]["structuredContent"]["places"]
        .as_array()
        .expect("places")
        .iter()
        .map(|place| place["id"].as_str().expect("an id").to_string())
        .collect();
    assert!(whole.len() >= 5, "the fixture moved: {whole:?}");

    let mut walked: Vec<String> = Vec::new();
    let mut from = 0u64;
    loop {
        let found = ask_from(&mut server, from);
        assert_eq!(found["total"].as_u64(), Some(whole.len() as u64));
        assert_eq!(found["from"].as_u64(), Some(from));
        let places = found["places"].as_array().expect("places");
        if places.is_empty() {
            break;
        }
        walked.extend(
            places
                .iter()
                .map(|place| place["id"].as_str().expect("an id").to_string()),
        );
        from += places.len() as u64;
        assert!(from <= whole.len() as u64 + 2, "the walk does not end");
    }
    assert_eq!(walked, whole);
}
