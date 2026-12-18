//! F19: an import that rewrites the graph must take the derived caches down
//! before it touches the first shard. The incoming half is then unknown from
//! the moment the old graph stops being whole, not after the last flush.
//!
//! A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn an_import_that_stops_after_its_first_flush_leaves_the_incoming_half_unknown() {
    // A shelf that already has a built inbound cache: the old graph's derived
    // copy, its masks, its built marker, and the beside-suggestion table.
    let dir = scratch("link-import-stopped");
    let corpus = dir.join("corpus");
    copy_tree(girsa_fixture::linked().root(), &corpus);
    let fixture_works = fs::read_dir(corpus.join("works")).unwrap().count();
    assert!(fixture_works > 0, "the fixture has seforim to import");
    let slug = "bavli/berakhot";
    let work = corpus.join("links").join(slug);
    assert!(
        work.join("edges.jsonl").is_file(),
        "fixture links are built"
    );
    fs::write(work.join("inbound.jsonl"), "{\"old\":true}\n").unwrap();
    fs::write(work.join("inbound.landing"), "old\n").unwrap();
    fs::write(work.join("touching.bits"), "old\n").unwrap();
    fs::write(corpus.join("links/inbound.built"), "GENERATED\n").unwrap();
    fs::write(corpus.join("links/companions.jsonl"), "# old\n").unwrap();

    // Hold the importer before its first flush, at the input it has to read.
    // It has not touched a shard yet; if it waits to invalidate until after
    // the flush, the old built marker is still lying there now.
    let csv = corpus.join("sefaria/links/links0.csv");
    let body = fs::read(&csv).unwrap();
    fs::remove_file(&csv).unwrap();
    assert!(std::process::Command::new("mkfifo")
        .arg(&csv)
        .status()
        .unwrap()
        .success());
    let library = dir.join("library");
    fs::create_dir_all(&library).unwrap();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_girsa-link-import"))
        .arg(&corpus)
        .arg(&library)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("starts girsa-link-import");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while corpus.join("links/inbound.built").exists() {
        if let Some(status) = child.try_wait().unwrap() {
            panic!("girsa-link-import exited ({status}) while still holding the built marker");
        }
        assert!(
            std::time::Instant::now() < deadline,
            "girsa-link-import did not invalidate before waiting for its input"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    assert!(
        !work.join("inbound.jsonl").exists(),
        "old inbound half is gone"
    );
    assert!(
        !work.join("inbound.landing").exists(),
        "old landing is gone"
    );
    assert!(!work.join("touching.bits").exists(), "old masks are gone");
    assert!(
        !corpus.join("links/companions.jsonl").exists(),
        "old companions are gone"
    );

    // Release the input and let the import finish. The incoming half stays
    // unknown until girsa-link-types rebuilds it; there is never a built marker
    // over a graph it was not built from.
    {
        use std::io::Write as _;
        let mut pipe = fs::OpenOptions::new().write(true).open(&csv).unwrap();
        pipe.write_all(&body).unwrap();
    }
    let status = child.wait().expect("waits");
    assert!(status.success(), "fixture import succeeds: {status}");
    assert!(!corpus.join("links/inbound.built").exists());
    assert!(!corpus.join("links/inbound.jsonl").exists());
    let _ = fs::remove_dir_all(&dir);
}
