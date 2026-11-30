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
//! unpacked, and the refusal names the file, the hash it expected and the hash
//! that is there, each on a line that says which it is.
//!
//! **And a marker with no hash in it is not a verification.** One written
//! before hashes were kept holds a count of bytes; one somebody edited may hold
//! anything. Neither says what the archive's content was, so neither lets it be
//! unpacked — a length that agrees is exactly what a file with one byte changed
//! still has.
//!
//! # What this does not cover
//!
//! The record is made by the run that downloaded the archive, from the bytes
//! that arrived; no test here downloads anything, so the writing of the record
//! is not held by this file — only the reading of it, in the form the tool
//! writes. And the release the archive comes from publishes no hash of its own,
//! so there is nothing to hold the download itself to but its length.
//!
//! An archive with no marker at all is not refused either: it is what an
//! interrupted download leaves, and the tool fetches it again, as it always
//! did. It is never unpacked, which is the half that matters here.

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

    /// The archive, spelled the way the tool was told where to find it.
    fn archive(&self) -> String {
        self.dir
            .join("libraries")
            .join("otzaria_latest.zip")
            .display()
            .to_string()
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

fn refusal(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The line of a refusal that carries this, or nothing.
fn the_line_with<'a>(refusal: &'a str, what: &str) -> &'a str {
    refusal
        .lines()
        .find(|line| line.contains(what))
        .unwrap_or_default()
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
    assert!(
        !said.contains("could not unpack"),
        "it was handed to the unpacker before anybody measured it:\n{said}"
    );
    assert!(
        refusal(&out).contains(&format!("sha256 {ITS_OWN_HASH}")),
        "it was refused for some other reason than what it is:\n{said}"
    );
}

/// Two hashes and no word for which is which is a puzzle, not a reason.
#[test]
fn the_refusal_names_the_file_and_the_hash_it_expected() {
    let place = Place::new("named", CHANGED, &recorded(VERIFIED.len(), ITS_HASH));
    let refusal = refusal(&place.build(&[]));

    assert!(
        refusal.contains(&place.archive()),
        "the refusal does not name the file, path and all:\n{refusal}"
    );
    let expected = the_line_with(&refusal, ITS_HASH);
    assert!(
        expected.contains("expected") && expected.contains("sha256"),
        "no line says this is the hash that was expected:\n{refusal}"
    );
    assert!(
        expected.contains("otzaria_latest.zip.done"),
        "the expected hash is not said to come from the record beside the file:\n{refusal}"
    );
    let found = the_line_with(&refusal, ITS_OWN_HASH);
    assert!(
        found.contains("on disk") && !found.contains("expected"),
        "no line says this is the hash the file has instead:\n{refusal}"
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
/// nothing else — and here the count agrees, which is the case that used to be
/// let through. A length is what a file with one byte changed still has.
#[test]
fn an_archive_with_no_recorded_hash_is_refused_though_its_length_agrees() {
    let place = Place::new("length-only", VERIFIED, "3\n");
    let out = place.build(&[]);
    let said = said(&out);

    assert!(
        !out.status.success(),
        "an archive nobody recorded a hash for was taken:\n{said}"
    );
    assert!(!place.unpacked(), "it was unpacked anyway:\n{said}");
    let refusal = refusal(&out);
    assert!(
        refusal.contains(&place.archive()),
        "the refusal does not name the file:\n{said}"
    );
    assert!(
        refusal.contains("no recorded hash"),
        "the refusal does not say that there is no hash to hold it to:\n{said}"
    );
    let expected = the_line_with(&refusal, "expected");
    assert!(
        expected.contains("otzaria_latest.zip.done") && expected.contains("3 bytes"),
        "the refusal does not say what the record does hold, and where:\n{said}"
    );
    assert!(
        the_line_with(&refusal, ITS_HASH).contains("on disk"),
        "the refusal does not say what the file is, for whoever has a hash to compare:\n{said}"
    );
}

/// The plan is held to the same thing as the run.
#[test]
fn a_plan_does_not_take_an_archive_with_no_recorded_hash_either() {
    let place = Place::new("length-only-plan", VERIFIED, "3\n");
    let out = place.build(&["--dry-run"]);

    assert!(!out.status.success(), "the plan went on:\n{}", said(&out));
    assert!(
        refusal(&out).contains("no recorded hash"),
        "the plan does not say why it stopped:\n{}",
        said(&out)
    );
}

/// Every way a marker can be there and hold no hash. None of them is a yes.
#[test]
fn a_record_with_no_hash_in_it_is_not_a_verification() {
    let hashless = [
        ("no-field", "{\"bytes\":3}\n"),
        ("null", "{\"bytes\":3,\"sha256\":null}\n"),
        ("blank", "{\"bytes\":3,\"sha256\":\"\"}\n"),
        ("not-a-hash", "{\"bytes\":3,\"sha256\":\"yes\"}\n"),
        ("prose", "verified, trust me\n"),
        ("empty", ""),
    ];
    for (name, marker) in hashless {
        let place = Place::new(name, VERIFIED, marker);
        let out = place.build(&[]);
        let said = said(&out);

        assert!(
            !out.status.success(),
            "a record of {marker:?} was taken for a verification:\n{said}"
        );
        assert!(
            !place.unpacked(),
            "a record of {marker:?}: unpacked anyway:\n{said}"
        );
        let refusal = refusal(&out);
        assert!(
            refusal.contains(&place.archive()) && refusal.contains("no recorded hash"),
            "a record of {marker:?}: the refusal does not name the file or say why:\n{said}"
        );
        assert!(
            the_line_with(&refusal, "expected").contains("otzaria_latest.zip.done"),
            "a record of {marker:?}: the refusal does not name the record that holds no hash:\n{said}"
        );
    }
}
