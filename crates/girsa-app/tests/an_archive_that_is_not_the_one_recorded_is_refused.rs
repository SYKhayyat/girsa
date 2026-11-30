//! #21: a library archive is used only while it is still the one that was
//! verified.
//!
//! `tools/build-a-shelf.mjs --download-otzaria` fetches 1.28 GB once and keeps
//! it, with a marker beside it that says *this was verified*. The marker used
//! to be read as a yes or a no: it existed, so the archive was unpacked and
//! imported, whatever the file beside it had become since. A copy that lost a
//! block, a file replaced by hand with another build, a restore from the wrong
//! backup — each went onto the shelf as the library, and the only complaint was
//! whatever `unzip` happened to make of it.
//!
//! The marker records what was verified now — the sha256 of the bytes and how
//! many there were — and the archive is measured against it every time it is
//! about to be unpacked. One that does not match is refused before anything is
//! unpacked, and the refusal says which file, what was recorded and what is
//! there.
//!
//! # What this does not cover
//!
//! The record is made by the run that downloaded the archive, from the bytes
//! that arrived; no test here downloads anything, so the writing of the record
//! is not held by this file — only the reading of it, in the form the tool
//! writes. And the release the archive comes from publishes no hash of its own,
//! so there is nothing to hold the download itself to but its length.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// What the archive held when it was verified, and the sha256 of exactly that.
const VERIFIED: &[u8] = b"abc";
const ITS_HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
/// The same length, one byte different: nothing a count of bytes can see.
const CHANGED: &[u8] = b"abd";
const ITS_OWN_HASH: &str = "a52d159f262b2c6ddb724a61840befc36eb30c88877a4030b65cbe86298449c9";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A place a shelf is about to be built: Sefaria already fetched, and an
/// archive in `libraries/` with the marker a finished download leaves.
struct Place {
    dir: PathBuf,
}

impl Place {
    fn new(name: &str, archive: &[u8], marker: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("girsa-archive-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("corpus/sefaria/schemas")).unwrap();
        fs::write(dir.join("corpus/sefaria/schemas/Genesis.json"), "{}").unwrap();
        fs::create_dir_all(dir.join("libraries")).unwrap();
        fs::write(dir.join("libraries/otzaria_latest.zip"), archive).unwrap();
        fs::write(dir.join("libraries/otzaria_latest.zip.done"), marker).unwrap();
        Self { dir }
    }

    fn build(&self, extra: &[&str]) -> Output {
        Command::new("node")
            .arg("tools/build-a-shelf.mjs")
            .arg(self.dir.join("corpus"))
            .arg("--download-otzaria")
            .arg("--libraries")
            .arg(self.dir.join("libraries"))
            .args(extra)
            .current_dir(repo())
            .output()
            .expect("node runs the tool")
    }

    fn unpacked(&self) -> bool {
        self.dir.join("libraries/otzaria_latest").exists()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn recorded(bytes: usize, sha256: &str) -> String {
    format!("{{\"bytes\":{bytes},\"sha256\":\"{sha256}\"}}\n")
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn an_archive_changed_since_it_was_verified_is_refused_and_told_why() {
    let place = Place::new("changed", CHANGED, &recorded(VERIFIED.len(), ITS_HASH));
    let out = place.build(&[]);
    let said = said(&out);

    assert!(!out.status.success(), "it went on:\n{said}");
    assert!(
        !place.unpacked(),
        "an archive that is not the one recorded was unpacked anyway:\n{said}"
    );
    let refusal = String::from_utf8_lossy(&out.stderr);
    assert!(
        refusal.contains("otzaria_latest.zip") && refusal.contains("sha256"),
        "the refusal does not say which file or what was compared:\n{said}"
    );
    assert!(
        refusal.contains(ITS_HASH),
        "the refusal does not say what was recorded:\n{said}"
    );
    assert!(
        refusal.contains(ITS_OWN_HASH),
        "the refusal does not say what is there instead:\n{said}"
    );
    assert!(
        !said.contains("could not unpack"),
        "it was handed to the unpacker before anybody measured it:\n{said}"
    );
}

#[test]
fn the_archive_that_was_verified_is_still_taken() {
    let place = Place::new("same", VERIFIED, &recorded(VERIFIED.len(), ITS_HASH));
    // The plan only: a real run would go on to build and import.
    let out = place.build(&["--dry-run"]);
    let said = said(&out);

    assert!(
        out.status.success(),
        "a matching archive was refused:\n{said}"
    );
    assert!(
        said.contains(ITS_HASH),
        "taking it does not say what it was held to:\n{said}"
    );
    assert!(
        said.contains("girsa-import"),
        "the plan stopped before the import:\n{said}"
    );
}

#[test]
fn a_plan_does_not_promise_to_unpack_what_a_run_would_refuse() {
    let place = Place::new("plan", CHANGED, &recorded(VERIFIED.len(), ITS_HASH));
    let out = place.build(&["--dry-run"]);
    let said = said(&out);

    assert!(!out.status.success(), "the plan went on:\n{said}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(ITS_OWN_HASH),
        "the plan does not say why it stopped:\n{said}"
    );
}

/// A marker from before the hash was recorded holds a count of bytes and
/// nothing else. The count is still a record, and it is still held.
#[test]
fn a_marker_that_recorded_only_a_length_is_held_to_the_length() {
    let agrees = Place::new("length-agrees", VERIFIED, "3\n");
    let out = agrees.build(&["--dry-run"]);
    let told = said(&out);
    assert!(
        out.status.success(),
        "the recorded length agrees and it was refused:\n{told}"
    );
    assert!(
        told.contains("only its length"),
        "it does not say that a length is all this archive was ever held to:\n{told}"
    );

    let differs = Place::new("length-differs", b"abcd", "3\n");
    let out = differs.build(&[]);
    let told = said(&out);
    assert!(!out.status.success(), "it went on:\n{told}");
    assert!(!differs.unpacked(), "it was unpacked anyway:\n{told}");
    let refusal = String::from_utf8_lossy(&out.stderr);
    assert!(
        refusal.contains("3 bytes") && refusal.contains("4 bytes"),
        "the refusal does not give the two lengths:\n{told}"
    );
}

/// A marker nobody can read records nothing, and nothing is not a yes.
#[test]
fn a_marker_that_says_nothing_readable_is_not_a_verification() {
    let place = Place::new("unreadable", VERIFIED, "verified, trust me\n");
    let out = place.build(&[]);
    let said = said(&out);

    assert!(!out.status.success(), "it went on:\n{said}");
    assert!(!place.unpacked(), "it was unpacked anyway:\n{said}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("otzaria_latest.zip.done"),
        "the refusal does not name the record it could not read:\n{said}"
    );
}
