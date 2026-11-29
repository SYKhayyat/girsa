//! `girsa-index build index corpus personal`, the way every page here tells
//! you to run it, on the day your own layer holds no seforim of yours.
//!
//! # What happened
//!
//! `personal/` is made by the window the first time it has something to keep —
//! an arrangement of the shelf, a correction, where you were reading. Its
//! catalogue, `personal/works/index.jsonl`, is made the first time you add a
//! sefer of your own or write a note, and for many readers that is never.
//! [`girsa_app::Shelf::open`] reads that as what it is: *"a missing personal
//! layer is not an error; it is a reader who has not added anything yet."*
//!
//! The build read it as a corpus nobody had imported. It indexed the whole
//! shelf first — four minutes on a real one, into a directory it had just
//! emptied — then reached `personal`, could not read a catalogue, said *"has
//! girsa-import run?"* about a file `girsa-import` never writes, and exited 1
//! with no build report beside what it had built. So the documented command
//! worked on a new shelf and stopped working once the window had been used,
//! which is when somebody rebuilds an index (FINDINGS.md F10).
//!
//! # What is held
//!
//! That layer is said out loud and passed over, the way one that is not there
//! at all always was. And the first root is still held to being a corpus —
//! before the old index is thrown away, not after.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-f10-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn build(index: &Path, roots: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_girsa-index"))
        .arg("build")
        .arg(index)
        .args(roots)
        .output()
        .expect("girsa-index runs")
}

fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn a_personal_layer_with_no_seforim_of_yours_is_passed_over_and_said() {
    let shelf = girsa_fixture::shelf();
    // The fixture's personal layer is this state exactly: a directory, and
    // nothing of the reader's own in it.
    assert!(shelf.personal().is_dir());
    assert!(!shelf.personal().join("works/index.jsonl").exists());

    let index = scratch("passed-over");
    let output = build(&index, &[shelf.root(), shelf.personal()]);
    let said = said(&output);
    assert!(
        output.status.success(),
        "the documented build failed:\n{said}"
    );
    assert!(
        said.contains("no seforim of your own"),
        "a layer that was passed over has to be said, not skipped:\n{said}"
    );
    assert!(
        !said.contains("girsa-import"),
        "girsa-import does not write a personal catalogue, and was blamed for one:\n{said}"
    );
    // And the shelf is in the index, with the report that says what went in.
    let built = girsa_search::index::SearchIndex::open(&index).expect("the index it built opens");
    let report = built.report().expect("with its build report beside it");
    assert!(report.works > 0, "{report:?}");
    let _ = std::fs::remove_dir_all(&index);
}

#[test]
fn a_first_root_that_is_not_a_corpus_is_refused_before_the_old_index_is_thrown_away() {
    let shelf = girsa_fixture::shelf();
    let index = scratch("kept");
    let built = build(&index, &[shelf.root()]);
    assert!(built.status.success(), "{}", said(&built));
    let before = std::fs::read_dir(&index).expect("an index").count();
    assert!(before > 0);

    // The corpus mistyped — a directory that is there and is not one, which is
    // what the personal layer is when the two arguments are swapped.
    let output = build(&index, &[shelf.personal(), shelf.root()]);
    let said = said(&output);
    assert!(!output.status.success(), "{said}");
    assert!(said.contains("has girsa-import run?"), "{said}");
    // What was there is still there, and still an index somebody can open.
    let after = std::fs::read_dir(&index).expect("an index").count();
    assert_eq!(
        after, before,
        "the old index was thrown away first:\n{said}"
    );
    assert!(
        girsa_search::index::SearchIndex::open(&index).is_ok(),
        "the index that was there no longer opens"
    );
    let _ = std::fs::remove_dir_all(&index);
}
