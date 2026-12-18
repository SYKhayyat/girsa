//! #49 — verses to mitzvot, with both numberings and every row's source.
//!
//! The registry's failure mode is a confident mapping that is wrong. These tests
//! pin the reasons a row could be answered from when it should not:
//!
//! 1. a row without a source, or a file without an edition, is refused whole;
//! 2. a verse the file does not name is said to be silent rather than answered
//!    with an invented mitzvah;
//! 3. two numberings that disagree are both returned and neither is chosen.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_corpus::mitzvot::{self, Mitzvot, Refused, VerseAnswer};

const FILE: &str = r#"{
  "version": "2026-12-18",
  "source": "a collection of mitzvot links",
  "rows": [
    {
      "verse": "girsa:genesis/1:1#1",
      "numbering": "rambam",
      "kind": "positive",
      "number": 1,
      "ref": "girsa:mishneh-torah/positive-mitzvot/1#1",
      "source": "the collection's Rambam sheet"
    },
    {
      "verse": "girsa:genesis/1:1#1",
      "numbering": "chinuch",
      "kind": "positive",
      "number": 1,
      "ref": "girsa:sefer-hachinukh/1:1#7"
    }
  ]
}"#;

fn shelf(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mitzvot-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a shelf directory");
    dir
}

#[test]
fn a_verse_answers_with_every_numbering_and_each_row_names_its_source() {
    let file = Mitzvot::read(FILE).expect("the registry reads");
    let rows = file.for_verse("girsa:genesis/1:1#1");
    assert_eq!(rows.len(), 2, "each row names its source");
    assert_eq!(rows[0].numbering, "rambam");
    assert_eq!(rows[1].numbering, "chinuch");
    assert_eq!(rows[0].source, "the collection's Rambam sheet");
    assert_eq!(rows[1].source, "a collection of mitzvot links");
    assert_eq!(rows[0].version, "2026-12-18");
    assert_eq!(rows[1].version, "2026-12-18");
    assert_eq!(
        file.numberings_for_verse("girsa:genesis/1:1#1"),
        ["chinuch", "rambam"]
    );
}

#[test]
fn both_numberings_that_disagree_are_shown_and_neither_is_chosen() {
    let root = shelf("both");
    std::fs::write(root.join(mitzvot::FILE), FILE).expect("the registry is written");
    let girsa_corpus::mitzvot::VerseAnswer::Told {
        rows, numberings, ..
    } = mitzvot::verse_answer(&root, "girsa:genesis/1:1#1")
    else {
        panic!("neither is chosen: the verse is in the file");
    };
    assert_eq!(numberings, ["chinuch", "rambam"]);
    assert_eq!(rows.len(), 2, "both rows are shown");
    let by = mitzvot::by_numbering(&rows);
    assert_eq!(by["rambam"].len(), 1);
    assert_eq!(by["chinuch"].len(), 1);
}

#[test]
fn the_verse_file_does_not_hold_says_so() {
    let root = shelf("silent");
    std::fs::write(root.join(mitzvot::FILE), FILE).expect("the registry is written");
    assert_eq!(
        serde_json::to_value(mitzvot::verse_answer(&root, "girsa:genesis/1:3#3")).unwrap(),
        serde_json::json!({"state": "silent", "version": "2026-12-18", "rows": 2}),
        "a verse the file does not hold says so"
    );
}

#[test]
fn a_file_with_no_version_or_a_row_with_no_source_is_refused() {
    let no_version = r#"{"source": "a collection", "rows": []}"#;
    assert_eq!(
        Mitzvot::read(no_version).unwrap_err(),
        Refused::NoVersion,
        "refused a file without an edition"
    );
    let no_source = r#"{"version": "1", "rows": [
        {"verse": "girsa:genesis/1:1#1", "numbering": "rambam", "kind": "positive", "number": 1}
    ]}"#;
    assert_eq!(
        Mitzvot::read(no_source).unwrap_err(),
        Refused::NoSource { at: 1 }
    );
    let bad_verse = r#"{"version": "1", "source": "a collection", "rows": [
        {"verse": "not a segment", "numbering": "rambam", "kind": "positive", "number": 1}
    ]}"#;
    assert!(matches!(
        Mitzvot::read(bad_verse),
        Err(Refused::BadVerse { at: 1, .. })
    ));
}

#[test]
fn mitzvot_answers_from_a_numbering_and_kind_too() {
    let file = Mitzvot::read(FILE).expect("the registry reads");
    let rows = file.for_mitzvah("rambam", "positive", 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].verse, "girsa:genesis/1:1#1");
    let rows = file.for_mitzvah("chinuch", "positive", 1);
    assert_eq!(rows.len(), 1);
    assert!(file.for_mitzvah("rambam", "negative", 1).is_empty());
}

#[test]
fn no_file_is_not_a_silent_file() {
    let root = shelf("absent");
    assert_eq!(
        serde_json::to_value(mitzvot::verse_answer(&root, "girsa:genesis/1:1#1")).unwrap(),
        serde_json::json!({"state": "no_file"})
    );
    assert!(matches!(
        mitzvot::verse_answer(&root, "girsa:genesis/1:1#1"),
        VerseAnswer::NoFile
    ));
}

#[test]
fn a_mitzvah_answers_with_its_source_verse_and_ref() {
    let file = Mitzvot::read(FILE).expect("the registry reads");
    let rows = file.for_mitzvah("rambam", "positive", 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].verse, "girsa:genesis/1:1#1");
    assert_eq!(
        rows[0].r#ref.as_deref(),
        Some("girsa:mishneh-torah/positive-mitzvot/1#1")
    );
    assert_eq!(rows[0].source, "the collection's Rambam sheet");
    assert!(file.for_mitzvah("rambam", "positive", 2).is_empty());
}

#[test]
fn both_directions_survive_a_corpus_resegmentation() {
    use girsa_corpus::import::{ImportedWork, Previous, RawSegment, SegmentKind};
    use girsa_corpus::segment::Ordinal;
    use girsa_corpus::standing::{Moved, Moves};
    use girsa_corpus::store::SegmentStore;
    use girsa_corpus::work::{Source, Work};

    let work = |slug: &str| Work {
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
    };
    let raw = |path: &[&str], text: &str| RawSegment {
        path: path.iter().map(|p| (*p).to_string()).collect(),
        kind: SegmentKind::Text,
        text: text.to_string(),
    };

    // A real re-import: the words stay, the address changes, and the
    // importer's `redirects.jsonl` can be read back as `Moves`.
    let root = shelf("resegment-verse");
    let verse_work = work("genesis");
    let before = ImportedWork::assemble_after(
        verse_work.clone(),
        vec![raw(&["1", "1"], "בראשית")],
        &Previous::default(),
    );
    girsa_corpus::import::write(&root, &before).expect("writes");
    let now = ImportedWork::assemble_after(
        verse_work,
        vec![raw(&["2", "1"], "בראשית")],
        &Previous::on_the_shelf(&root, "genesis"),
    );
    let old_verse = before.segments[0].id.clone();
    let new_verse = now.segments[0].id.clone();
    assert_eq!(new_verse.ordinal(), old_verse.ordinal());
    assert_ne!(new_verse.path(), old_verse.path());
    let verse_moves = Moves::read(&now.redirects).over(now.segments.iter().map(|s| s.id.clone()));
    let new_verse_text = new_verse.to_string();

    let body = format!(
        r#"{{"version":"1","source":"sheet","rows":[
            {{"verse":"{new_verse_text}","numbering":"rambam","kind":"positive","number":1,"ref":"girsa:mishneh-torah/positive-mitzvot/1#1"}}
        ]}}"#
    );
    let file = Mitzvot::read(&body).expect("registry");
    let found = file.for_verse_after(&old_verse.to_string(), &verse_moves);
    assert_eq!(
        found.len(),
        1,
        "verse direction must survive the re-address"
    );
    assert_eq!(found[0].numbering, "rambam");

    // A hand-written redirect table, as a shelf can have after a re-import
    // that did not know the old ordinal: the old name points at the live one.
    let synth_old: girsa_corpus::segment::SegmentId = "girsa:genesis/1:1#100".parse().expect("id");
    let synth_new = girsa_corpus::segment::SegmentId::new(
        "genesis",
        vec!["1".into(), "1".into()],
        Ordinal::root(1),
    );
    let mut store = SegmentStore::import(
        "genesis",
        vec![(vec!["1".into(), "1".into()], "בראשית".into())],
    );
    let live_first = store.iter().next().map(|(id, _)| id.clone()).unwrap();
    assert_eq!(live_first, synth_new);
    store.redirect(synth_old.clone(), vec![live_first.clone()]);
    let synthetic_moves = Moves::read(&[girsa_corpus::import::Redirect {
        from: synth_old.clone(),
        to: vec![live_first.clone()],
        why: girsa_corpus::import::Why::Resegmented,
    }])
    .over(store.iter().map(|(id, _)| id.clone()));
    assert_eq!(
        synthetic_moves.of(&synth_old),
        Moved::To(vec![live_first.clone()])
    );
    let body = format!(
        r#"{{"version":"1","source":"sheet","rows":[
            {{"verse":"{synth_new}","numbering":"rambam","kind":"positive","number":1,"ref":"girsa:mishneh-torah/positive-mitzvot/1#1"}}
        ]}}"#
    );
    let file = Mitzvot::read(&body).expect("registry");
    let found = file.for_verse_after(&synth_old.to_string(), &synthetic_moves);
    assert_eq!(
        found.len(),
        1,
        "a redirected verse id resolves to its live id's rows"
    );

    // The mitzvah direction: a `ref` that moved is resolved to its live id,
    // through the same `Moves` table.
    let ref_old: girsa_corpus::segment::SegmentId = "girsa:mishneh-torah/positive-mitzvot/1#100"
        .parse()
        .expect("id");
    let ref_new = girsa_corpus::segment::SegmentId::new(
        "mishneh-torah/positive-mitzvot",
        vec!["1".into()],
        Ordinal::root(1),
    );
    let mut store = SegmentStore::import(
        "mishneh-torah/positive-mitzvot",
        vec![(vec!["1".into()], "מצוה ראשונה".into())],
    );
    let ref_live = store.iter().next().map(|(id, _)| id.clone()).unwrap();
    assert_eq!(ref_live, ref_new);
    store.redirect(ref_old.clone(), vec![ref_live.clone()]);
    let mitzvah_moves = Moves::read(&[girsa_corpus::import::Redirect {
        from: ref_old.clone(),
        to: vec![ref_live.clone()],
        why: girsa_corpus::import::Why::Resegmented,
    }])
    .over(store.iter().map(|(id, _)| id.clone()));
    let body = format!(
        r#"{{"version":"1","source":"sheet","rows":[
            {{"verse":"{synth_new}","numbering":"rambam","kind":"positive","number":1,"ref":"{ref_old}"}}
        ]}}"#
    );
    let file = Mitzvot::read(&body).expect("registry");
    let rows = file.for_mitzvah_after("rambam", "positive", 1, &|slug| {
        if slug == "mishneh-torah/positive-mitzvot" {
            mitzvah_moves.clone()
        } else {
            Moves::read(&[]).over(std::iter::empty())
        }
    });
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].r#ref.as_deref(),
        Some(ref_live.to_string().as_str())
    );
}
