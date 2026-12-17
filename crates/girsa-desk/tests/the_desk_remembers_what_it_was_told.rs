//! The desk remembers what it was told and forgets only what it was asked to.
//!
//! # Why this crate had no integration file
//!
//! `girsa-desk` was unit-tested from the inside: a `Log` that appends, a
//! `Buffer` that saves, a `Document` that knows its own age. What nothing asked
//! was the question a reader asks — *I wrote five documents, I closed the window,
//! are my five documents still there?* — over a population rather than over one.
//!
//! So this file writes **N documents and N buffers**, closes the desk (a fresh
//! `Documents::open` on the same personal directory, which is what a restart is),
//! and demands:
//!
//! 1. every document it was told about is there, under the same name;
//! 2. every buffer it saved is listed, once, and opens with the words that went
//!    in;
//! 3. a file that has gone is still **remembered** and reported as gone — the
//!    registry is the reader's list, not a cache of the disk;
//! 4. forgetting one forgets exactly one.
//!
//! The last two are the properties that separate this from read-your-writes: a
//! desk that dropped a row because the file moved would lose the reader's place
//! in a document they are about to re-save.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use girsa_desk::buffer::Buffer;
use girsa_desk::documents::Documents;

const WRITTEN: usize = 6;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

/// The documents a reader wrote: `WRITTEN` files, each with its own words.
fn write_documents(desk: &Path, into: &Path) -> Vec<(PathBuf, String)> {
    std::fs::create_dir_all(into).expect("a folder of documents");
    let mut written = Vec::new();
    for at in 1..=WRITTEN {
        let path = into.join(format!("sefer-{at}.md"));
        let body = format!("סימן {at}\n\nדין {at} בדיני תפילה\n");
        std::fs::write(&path, &body).expect("a document");
        written.push((path, format!("sefer {at}")));
    }
    let (mut documents, trouble) = Documents::open(desk);
    assert!(
        trouble.is_empty(),
        "a fresh registry has nothing to report: {trouble:?}"
    );
    for (path, name) in &written {
        documents
            .remember(path, Some(name))
            .expect("a remembered document");
    }
    written
}

#[test]
fn every_document_the_desk_was_told_about_is_there_after_a_restart() {
    let desk = scratch("girsa-desk-documents");
    let documents_dir = desk.join("files");
    let written = write_documents(&desk, &documents_dir);

    // The restart: nothing kept in memory, read off the registry on disk.
    let (after, trouble) = Documents::open(&desk);
    assert!(
        trouble.is_empty(),
        "the registry did not read back: {trouble:?}"
    );
    assert_eq!(
        after.count(),
        written.len(),
        "{} documents went in and {} came back",
        written.len(),
        after.count()
    );
    for (path, name) in &written {
        let known = after
            .get(path)
            .unwrap_or_else(|| panic!("{} was forgotten by a restart", path.display()));
        assert_eq!(
            &known.name,
            name,
            "{} came back under another name",
            path.display()
        );
        assert!(
            known.is_here(),
            "{} is on the disk and the desk says it is not",
            path.display()
        );
        // Deliberately **not** asserting `!is_stale()` here. Staleness is a
        // comparison against a clock: `Document::at` records the file's own
        // modification time and `is_stale` asks whether it has moved since, and a
        // file written and remembered inside the same second cannot be told from
        // one that changed. A test for it would have to sleep, and a test that
        // sleeps is a test that flakes on a loaded machine. Staleness and
        // `refreshed()` are `documents.rs`'s own unit tests; this file is about
        // the registry surviving a restart.
    }
    let _ = std::fs::remove_dir_all(&desk);
}

#[test]
fn a_document_that_moved_is_still_remembered_and_says_it_is_gone() {
    // The property that makes this a desk rather than a file listing: the row
    // survives the file. A reader who deletes or moves a document finds it in
    // their list saying so, rather than finding an empty list.
    let desk = scratch("girsa-desk-moved");
    let documents_dir = desk.join("files");
    let written = write_documents(&desk, &documents_dir);
    let (gone_path, _) = written[2].clone();
    std::fs::remove_file(&gone_path).expect("removing one document");

    let (after, _) = Documents::open(&desk);
    assert_eq!(
        after.count(),
        written.len(),
        "a missing file took its row with it"
    );
    let gone = after.get(&gone_path).expect("the row is still there");
    assert!(
        !gone.is_here(),
        "{} was deleted and still reads as here",
        gone_path.display()
    );

    // And forgetting it is a thing that happens to exactly one row.
    let (mut after, _) = Documents::open(&desk);
    assert!(after.forget(&gone_path).expect("a forgotten document"));
    assert_eq!(
        after.count(),
        written.len() - 1,
        "forgetting one took more than one"
    );
    let (again, _) = Documents::open(&desk);
    assert_eq!(
        again.count(),
        written.len() - 1,
        "the forgetting did not survive a restart"
    );
    assert!(again.get(&gone_path).is_none());
    let _ = std::fs::remove_dir_all(&desk);
}

#[test]
fn every_buffer_that_was_saved_is_listed_once_and_opens_with_its_words() {
    let desk = scratch("girsa-desk-buffers");
    let mut names = Vec::new();
    for at in 1..=WRITTEN {
        let name = format!("טיוטה {at}");
        let mut buffer = Buffer::new(name.clone());
        buffer.insert(0, &format!("אמר רבי יוחנן {at}"));
        buffer.save(&desk).expect("a saved buffer");
        names.push(name);
    }

    // Listed once each, however many times each was saved.
    let mut listed = Buffer::list(&desk).expect("a listing");
    listed.sort();
    names.sort();
    assert_eq!(
        listed, names,
        "the listing is not the buffers that were saved"
    );

    // And each opens with the words that went in — the round trip, per buffer.
    // `Buffer` publishes its `name` and `text`, so the comparison is on the words
    // rather than on how they are stored.
    for (at, name) in names.iter().enumerate() {
        let reopened = Buffer::open(&desk, name).expect("a buffer opens");
        assert_eq!(
            &reopened.name, name,
            "a buffer came back under another name"
        );
        let wanted = format!("אמר רבי יוחנן {}", at + 1);
        assert!(
            reopened.text.contains(&wanted),
            "buffer {name} came back without `{wanted}`: {:?}",
            reopened.text
        );
    }
    let _ = std::fs::remove_dir_all(&desk);
}
