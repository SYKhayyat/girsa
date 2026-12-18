//! #21: a newer library is carried through the whole shelf, and a run that
//! stopped on the way leaves a shelf that still reads and says where it is.
//!
//! `tools/build-a-shelf.mjs --download-otzaria` was written to build a shelf
//! once. Everything it had done it knew by a yes or a no: the library was a
//! folder with something in it, and each long step was a `.done` file holding a
//! date. So the day the archive beside it was a newer one, the tool looked at
//! the folder, said *already unpacked*, looked at five dates, said *already
//! done* five times, and ended on **Done** over the shelf it had found. Nothing
//! was wrong on the screen. The same yes was said of a folder an interrupted
//! unpacking had left a third full.
//!
//! What is held here, over the real tool:
//!
//! 1. **A library is a whole one or it is not there.** An archive is unpacked
//!    beside the place it is going and takes its name by a rename, with a record
//!    of which archive it came from. A tree with no such record is unpacked
//!    again, and an unpacking that fails leaves the library that was there.
//! 2. **A step is done for a library.** Its marker says which, and a step done
//!    for another library is run again for this one.
//! 3. **A step that began is written down before it runs.** A run that stopped
//!    in it, or was stopped before the steps after it, leaves a shelf between
//!    two libraries. The next run says so step by step, and so does the plan
//!    that `--dry-run` prints, which changes nothing.
//! 4. **The shelf that was there is still read.** After a stop at each of the
//!    five steps every sefer of the shelf opens with the segments it had.
//! 5. **An archive that is fetched is recorded as what arrived, or it is not
//!    kept.** The tool's requests — the release list, its provenance, and the
//!    archive — are answered from `tests/stand-in/otzaria-release.response.json`.
//!    What arrives whole is on the disk byte for byte, with a record of its
//!    length and its hash that the next run holds it to; what arrives short of
//!    the length the server gave, or does not match the release's provenance,
//!    leaves no archive, no record and no library.
//!
//! # What this does not cover
//!
//! The five binaries are stand-ins that only say they ran
//! (`tests/stand-in/a-step-that-only-says-it-ran.rs`). So the fourth claim is a claim
//! about the **tool**: its unpacking and its markers do not touch what a shelf
//! is read from. What a real step leaves when it is stopped in the middle of
//! its own writing is that binary's to hold. `girsa-import` writes every file
//! beside and renames it, and `girsa-companions` does since this file was
//! written; neither is run here, and none of them has been stopped on a real
//! library.
//!
//! Nothing here reaches a network. In the first four claims an archive is put
//! where a download would have left it, with a record written by the test. In
//! the fifth the tool does its own fetching, and what answers is
//! `tests/stand-in/a-download-that-answers-from-a-file.mjs`, which is not a
//! server: no name is resolved, no connection is opened or dropped, no
//! redirect is followed, and the release answers with one first. The answer's
//! status and three of its headers were recorded from the release; its body is
//! 318 bytes where the release holds 1.28 GB. So that the tool asks the right
//! place, that the place still answers so, and what a real connection does
//! when it ends early, are not under test. Nor is the day a newer archive
//! replaces one: the tool fetches only when no archive and no record of one is
//! there.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use girsa_app::Shelf;

/// The folder a `.txt` library keeps its seforim in. It is the library's name
/// in its own letters, which is how the tool knows a tree for a library.
const SEFORIM: &str = "\u{5d0}\u{5d5}\u{5e6}\u{5e8}\u{5d9}\u{5d0}";

/// The five long steps: the name a marker is kept under, and the binary.
const STEPS: [(&str, &str); 5] = [
    ("import", "girsa-import"),
    ("links", "girsa-link-import"),
    ("types", "girsa-link-types"),
    ("companions", "girsa-companions"),
    ("index", "girsa-index"),
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The stand-in for a step: `tests/stand-in/a-step-that-only-says-it-ran.rs`.
const STAND_IN: &str = env!("CARGO_BIN_EXE_a-step-that-only-says-it-ran");

/// The stand-in for the server, as node is told to load it from the
/// repository root: `fetch` answers one request, from a file.
const ANSWERS_FROM_A_FILE: &str =
    "./crates/girsa-app/tests/stand-in/a-download-that-answers-from-a-file.mjs";

/// What the release answered, cut down to a body a repository can carry.
struct Canned {
    path: PathBuf,
    /// The whole file, to write a different answer from.
    json: serde_json::Value,
    /// The request it is the answer to.
    url: String,
    /// What its `content-length` says is coming.
    promised: usize,
    body: Vec<u8>,
}

fn the_canned_response() -> Canned {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stand-in/otzaria-release.response.json");
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("the canned response is there"))
            .expect("the canned response is JSON");
    let answers = json["answers"].as_array().expect("it holds answers");
    let archive = answers
        .iter()
        .find(|answer| {
            answer["request"]["url"]
                .as_str()
                .is_some_and(|url| url.ends_with("/otzaria_latest.zip"))
        })
        .expect("one answer is the archive");
    let response = &archive["response"];
    let hex: String = response["body"]["lines"]
        .as_array()
        .expect("the body is lines")
        .iter()
        .map(|line| line.as_str().expect("a line of the body is text"))
        .collect();
    let body = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("the body is hex"))
        .collect();
    Canned {
        url: archive["request"]["url"]
            .as_str()
            .expect("it names its request")
            .to_string(),
        promised: response["headers"]["content-length"]
            .as_str()
            .and_then(|length| length.parse().ok())
            .expect("it gives a length"),
        body,
        json,
        path,
    }
}

/// The sha256 of a file, as node counts it.
fn sha256_of(path: &Path) -> String {
    let hashed = Command::new("node")
        .arg("-e")
        .arg(
            "const { createHash } = require('node:crypto');\
             const { readFileSync } = require('node:fs');\
             process.stdout.write(createHash('sha256')\
             .update(readFileSync(process.argv[1])).digest('hex'));",
        )
        .arg(path)
        .output()
        .expect("node hashes the archive");
    let sha256 = String::from_utf8(hashed.stdout).unwrap();
    assert_eq!(sha256.len(), 64, "node did not hash the archive");
    sha256
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// One file of an archive. `sound` is whether its checksum is the true one: an
/// entry with a false one is what stops an unpacking part of the way through.
struct Entry {
    name: String,
    body: &'static str,
    sound: bool,
}

fn entry(name: &str, body: &'static str) -> Entry {
    Entry {
        name: format!("{SEFORIM}/{name}"),
        body,
        sound: true,
    }
}

/// A zip archive, stored and not compressed, with its names marked as UTF-8.
fn zip(entries: &[Entry]) -> Vec<u8> {
    fn short(out: &mut Vec<u8>, n: usize) {
        out.extend_from_slice(&u16::try_from(n).expect("fits").to_le_bytes());
    }
    fn long(out: &mut Vec<u8>, n: usize) {
        out.extend_from_slice(&u32::try_from(n).expect("fits").to_le_bytes());
    }
    // Version 2.0, names in UTF-8, stored, 1 January 1980.
    const COMMON: [u8; 10] = [20, 0, 0x00, 0x08, 0, 0, 0, 0, 0x21, 0];

    let mut out = Vec::new();
    let mut directory = Vec::new();
    for entry in entries {
        let (name, body) = (entry.name.as_bytes(), entry.body.as_bytes());
        let sum = if entry.sound {
            crc32(body)
        } else {
            !crc32(body)
        };
        let at = out.len();

        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        out.extend_from_slice(&COMMON);
        out.extend_from_slice(&sum.to_le_bytes());
        long(&mut out, body.len());
        long(&mut out, body.len());
        short(&mut out, name.len());
        short(&mut out, 0);
        out.extend_from_slice(name);
        out.extend_from_slice(body);

        directory.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02, 20, 3]);
        directory.extend_from_slice(&COMMON);
        directory.extend_from_slice(&sum.to_le_bytes());
        long(&mut directory, body.len());
        long(&mut directory, body.len());
        short(&mut directory, name.len());
        // No extra field or comment, disk 0, no internal attributes, and a
        // Unix regular file whose mode lets the unpacked library be read: a
        // zero external attribute is mode 000 to `unzip`, which writes files
        // nobody can open. (The extra length and comment length are the first
        // two of these ten bytes; the external attributes are the last four.)
        directory.extend_from_slice(&[0; 8]);
        directory.extend_from_slice(&(0o100_644_u32 << 16).to_le_bytes());
        long(&mut directory, at);
        directory.extend_from_slice(name);
    }
    let starts = out.len();
    out.extend_from_slice(&directory);
    out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0]);
    short(&mut out, entries.len());
    short(&mut out, entries.len());
    long(&mut out, directory.len());
    long(&mut out, starts);
    short(&mut out, 0);
    out
}

/// The library a shelf was first built from.
fn the_older_archive() -> Vec<u8> {
    zip(&[
        entry("first.txt", "as it was"),
        entry("only-in-the-older-one.txt", "taken out since"),
    ])
}

/// The one that came after it: a sefer corrected, one gone, one new.
fn the_newer_archive() -> Vec<u8> {
    zip(&[
        entry("first.txt", "as it is now"),
        entry("only-in-the-newer-one.txt", "added since"),
    ])
}

/// A newer one that will not unpack to the end: its first sefer comes out, and
/// the second fails its checksum.
fn an_archive_that_breaks_half_way() -> Vec<u8> {
    let mut entries = vec![entry("first.txt", "as it is now")];
    entries.push(Entry {
        sound: false,
        ..entry("only-in-the-newer-one.txt", "added since")
    });
    zip(&entries)
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for item in fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        let target = to.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copy_tree(&item.path(), &target);
        } else {
            fs::copy(item.path(), &target).unwrap();
        }
    }
}

/// Every file under a folder with what it holds, in order: what a run that
/// was only asked for its plan must leave exactly as it found it.
fn everything_in(dir: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(dir: &Path, under: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let Ok(items) = fs::read_dir(dir) else {
            return;
        };
        for item in items {
            let path = item.unwrap().path();
            if path.is_dir() {
                walk(&path, under, out);
            } else {
                let name = path.strip_prefix(under).unwrap().display().to_string();
                out.push((name, fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// A place a shelf stands: the fixture's own shelf, with Sefaria counted as
/// fetched, a folder of stand-in tools, and `libraries/` for the case to fill.
struct Place {
    dir: PathBuf,
}

impl Place {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("girsa-update-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let fixture = girsa_fixture::linked();
        copy_tree(fixture.root(), &dir.join("corpus"));
        fs::create_dir_all(dir.join("corpus/sefaria/schemas")).unwrap();
        fs::write(dir.join("corpus/sefaria/schemas/Genesis.json"), "{}").unwrap();
        for folder in ["libraries", "personal", "index", "tools"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        for (_, binary) in STEPS {
            let name = format!("{binary}{}", std::env::consts::EXE_SUFFIX);
            fs::copy(STAND_IN, dir.join("tools").join(name)).unwrap();
        }
        Self { dir }
    }

    fn libraries(&self) -> PathBuf {
        self.dir.join("libraries")
    }

    fn tree(&self) -> PathBuf {
        self.libraries().join("otzaria_latest")
    }

    fn markers(&self) -> PathBuf {
        self.dir.join("corpus/.shelf-build")
    }

    /// Put an archive where a download would have left it, with the record a
    /// download writes beside it, and answer with its sha256.
    fn arrives(&self, archive: &[u8]) -> String {
        let zip = self.libraries().join("otzaria_latest.zip");
        fs::write(&zip, archive).unwrap();
        let sha256 = sha256_of(&zip);
        fs::write(
            self.libraries().join("otzaria_latest.zip.done"),
            format!(
                "{{\"bytes\":{},\"sha256\":\"{sha256}\",\"from\":\"a test\"}}\n",
                archive.len()
            ),
        )
        .unwrap();
        sha256
    }

    fn build(&self, extra: &[&str]) -> Output {
        self.run(None, extra)
    }

    /// The same run, where every request the tool makes is answered from
    /// this file and every other request fails.
    fn build_answered_from(&self, canned: &Path, extra: &[&str]) -> Output {
        self.run(Some(canned), extra)
    }

    fn run(&self, canned: Option<&Path>, extra: &[&str]) -> Output {
        let mut node = Command::new("node");
        if let Some(canned) = canned {
            node.arg("--import")
                .arg(ANSWERS_FROM_A_FILE)
                .env("GIRSA_CANNED_RESPONSE", canned);
        }
        node.arg("tools/build-a-shelf.mjs")
            .arg(self.dir.join("corpus"))
            .arg("--download-otzaria")
            .arg("--libraries")
            .arg(self.libraries())
            .arg("--tools")
            .arg(self.dir.join("tools"))
            .arg("--index")
            .arg(self.dir.join("index"))
            .arg("--personal")
            .arg(self.dir.join("personal"))
            .args(extra)
            // Nothing here is meant to reach the network. If a case starts to,
            // it fails on a refused connection and not on 1.28 GB.
            .env("NODE_USE_ENV_PROXY", "1")
            .env("HTTPS_PROXY", "http://127.0.0.1:9")
            .env("HTTP_PROXY", "http://127.0.0.1:9")
            .current_dir(repo())
            .output()
            .expect("node runs the tool")
    }

    /// A run that is expected to end well.
    fn built(&self) -> String {
        let out = self.build(&[]);
        let said = said(&out);
        assert!(out.status.success(), "the run did not finish:\n{said}");
        said
    }

    /// The steps that ran since the last time this was asked, in order.
    fn ran(&self) -> Vec<String> {
        let log = self.dir.join("tools/ran.log");
        let ran = fs::read_to_string(&log)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.split('\t').next())
            .map(|binary| {
                STEPS
                    .iter()
                    .find(|(_, of)| *of == binary)
                    .map_or(binary, |(step, _)| step)
                    .to_string()
            })
            .collect();
        let _ = fs::remove_file(&log);
        ran
    }

    /// Make a step fail when it is run, or let it finish again.
    fn stops_at(&self, binary: &str, stops: bool) {
        let says = self.dir.join("tools").join(format!("{binary}.exits"));
        if stops {
            fs::write(says, "1").unwrap();
        } else {
            fs::remove_file(says).unwrap();
        }
    }

    fn sefer(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.tree().join(SEFORIM).join(name)).ok()
    }

    /// How many segments the shelf reads, sefer by sefer. It panics on a
    /// sefer that will not open, which is the failure this file is about.
    fn reads(&self) -> Vec<(String, usize)> {
        let shelf = Shelf::open(&self.dir.join("corpus"), &self.dir.join("personal"))
            .expect("the shelf opens");
        shelf
            .works()
            .iter()
            .map(|work| {
                let sefer = shelf
                    .read(&work.slug)
                    .unwrap_or_else(|e| panic!("{} no longer opens: {e}", work.slug));
                (work.slug.clone(), sefer.segments.len())
            })
            .collect()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The line that speaks of this step in what the tool says of a shelf between
/// two libraries, or nothing.
fn the_line_of<'a>(said: &'a str, step: &str) -> &'a str {
    said.lines()
        .skip_while(|line| !line.contains("between two libraries"))
        .find(|line| line.split_whitespace().next() == Some(step))
        .unwrap_or_default()
}

fn all_five() -> Vec<String> {
    STEPS.iter().map(|(step, _)| (*step).to_string()).collect()
}

#[test]
fn a_library_left_half_unpacked_is_unpacked_again_and_not_taken_as_it_is() {
    // What an unpacking stopped part of the way used to leave: a tree under the
    // library's own name, with some of it there and nothing to say so.
    let place = Place::new("half");
    place.arrives(&the_older_archive());
    fs::create_dir_all(place.tree().join(SEFORIM)).unwrap();
    fs::write(place.tree().join(SEFORIM).join("first.txt"), "as it").unwrap();

    let said = place.built();

    assert_eq!(
        place.sefer("only-in-the-older-one.txt").as_deref(),
        Some("taken out since"),
        "a tree with part of the archive in it was taken for the library:\n{said}"
    );
    assert_eq!(
        place.sefer("first.txt").as_deref(),
        Some("as it was"),
        "the half-written sefer was left as the stopped run wrote it:\n{said}"
    );
    assert!(
        said.contains("unpacked again"),
        "it does not say that it would not take the tree as it found it:\n{said}"
    );
    assert_eq!(place.ran(), all_five(), "{said}");

    // And what a stopped unpacking leaves now is beside the library's place
    // and never in it, so the next run finds no tree to mistake.
    let again = Place::new("arriving");
    again.arrives(&the_older_archive());
    let left = again.libraries().join("otzaria_latest.arriving");
    fs::create_dir_all(left.join(SEFORIM)).unwrap();
    fs::write(left.join(SEFORIM).join("left-by-a-stopped-run.txt"), "x").unwrap();

    let said = again.built();

    assert_eq!(
        again.sefer("first.txt").as_deref(),
        Some("as it was"),
        "{said}"
    );
    assert_eq!(
        again.sefer("left-by-a-stopped-run.txt"),
        None,
        "what a stopped unpacking left was kept as part of the library:\n{said}"
    );
    assert!(
        !left.exists(),
        "the unpacking left its working folder behind:\n{said}"
    );
}

#[test]
fn an_unpacking_that_fails_leaves_the_library_that_was_there() {
    let place = Place::new("breaks");
    let older = place.arrives(&the_older_archive());
    place.built();
    assert_eq!(place.ran(), all_five());
    let before = place.reads();

    // The newer archive is the one its record says it is, and it breaks while
    // it is being unpacked: its first sefer comes out and its second does not.
    place.arrives(&an_archive_that_breaks_half_way());
    let out = place.build(&[]);
    let said = said(&out);

    assert!(
        !out.status.success(),
        "an archive that would not unpack to the end was taken:\n{said}"
    );
    assert_eq!(
        place.sefer("first.txt").as_deref(),
        Some("as it was"),
        "the library that was there was written over by the one that broke:\n{said}"
    );
    assert_eq!(
        place.sefer("only-in-the-older-one.txt").as_deref(),
        Some("taken out since"),
        "the library that was there lost a sefer to an unpacking that failed:\n{said}"
    );
    let record = fs::read_to_string(place.libraries().join("otzaria_latest.done")).unwrap();
    assert!(
        record.contains(&older),
        "the library is no longer recorded as the older archive's:\n{record}\n{said}"
    );
    assert!(
        place.ran().is_empty(),
        "a step was run for a library that never arrived:\n{said}"
    );
    assert!(
        said.contains("was left as it was"),
        "it does not say the library that was there is still the library:\n{said}"
    );
    assert_eq!(
        place.reads(),
        before,
        "the shelf reads differently:\n{said}"
    );
}

#[test]
fn a_newer_archive_is_unpacked_in_place_of_the_library_the_older_one_left() {
    let place = Place::new("newer");
    let older = place.arrives(&the_older_archive());
    place.built();
    assert_eq!(place.sefer("first.txt").as_deref(), Some("as it was"));

    let newer = place.arrives(&the_newer_archive());
    let said = place.built();

    assert_eq!(
        place.sefer("first.txt").as_deref(),
        Some("as it is now"),
        "the newer archive is on the disk and the older library is still the library:\n{said}"
    );
    assert_eq!(
        place.sefer("only-in-the-newer-one.txt").as_deref(),
        Some("added since"),
        "{said}"
    );
    assert_eq!(
        place.sefer("only-in-the-older-one.txt"),
        None,
        "a sefer the newer archive does not hold was left in the library:\n{said}"
    );
    let record = fs::read_to_string(place.libraries().join("otzaria_latest.done")).unwrap();
    assert!(
        record.contains(&newer) && !record.contains(&older),
        "the library is not recorded as the newer archive's:\n{record}"
    );
    assert!(
        said.contains(&older) && said.contains(&newer),
        "it does not name the archive the library came from and the one replacing it:\n{said}"
    );
}

#[test]
fn a_step_done_for_another_library_is_run_again_for_this_one() {
    let place = Place::new("steps");
    place.arrives(&the_older_archive());
    place.built();
    assert_eq!(place.ran(), all_five(), "a first build runs every step");
    place.built();
    assert!(
        place.ran().is_empty(),
        "a step done for this library was run again"
    );

    place.arrives(&the_newer_archive());
    let said = place.built();
    assert_eq!(
        place.ran(),
        all_five(),
        "the library changed and a step done for another library was called done:\n{said}"
    );
    let said = place.built();
    assert!(
        place.ran().is_empty(),
        "a step done for this library was run again:\n{said}"
    );

    // A marker from before a marker said which library holds a date. It does
    // not say the step was done for this one, so it is not taken to.
    fs::write(
        place.markers().join("links.done"),
        "2026-11-30T10:00:00.000Z\n",
    )
    .unwrap();
    let said = place.built();
    assert_eq!(
        place.ran(),
        ["links"],
        "a marker that names no library was read as a yes:\n{said}"
    );
    assert!(
        said.contains("does not say which library"),
        "it does not say why the step was run again:\n{said}"
    );
}

#[test]
fn an_update_stopped_at_any_step_says_where_and_the_shelf_still_reads() {
    for (at, (step, binary)) in STEPS.iter().enumerate() {
        let place = Place::new(&format!("stopped-{step}"));
        let older = place.arrives(&the_older_archive());
        place.built();
        place.ran();
        let before = place.reads();

        let newer = place.arrives(&the_newer_archive());
        place.stops_at(binary, true);
        let out = place.build(&[]);
        let stopped = said(&out);

        assert!(
            !out.status.success(),
            "{step} failed and the run went on:\n{stopped}"
        );
        assert_eq!(
            place.ran(),
            all_five()[..=at],
            "{step} failed and a step after it was run:\n{stopped}"
        );
        assert!(
            stopped
                .lines()
                .any(|line| line.contains(step) && line.contains("did not finish")),
            "the run that stopped does not say which step did not finish:\n{stopped}"
        );
        assert_eq!(
            place.reads(),
            before,
            "the shelf reads differently after a stop at {step}:\n{stopped}"
        );

        // The plan of the next run says where the shelf stands, step by step,
        // and is only a plan.
        let (libraries, markers) = (
            everything_in(&place.libraries()),
            everything_in(&place.markers()),
        );
        let out = place.build(&["--dry-run"]);
        let plan = said(&out);
        assert!(out.status.success(), "the plan would not print:\n{plan}");
        assert!(
            plan.contains("between two libraries"),
            "nothing says the shelf is part one library and part another:\n{plan}"
        );
        for (other, (name, _)) in STEPS.iter().enumerate() {
            let line = the_line_of(&plan, name);
            match other.cmp(&at) {
                std::cmp::Ordering::Less => assert!(
                    line.contains("done for") && line.contains(&newer),
                    "{name} finished for the newer library and is not said to have:\n{plan}"
                ),
                std::cmp::Ordering::Equal => assert!(
                    line.contains("did not finish")
                        && line.contains(&newer)
                        && line.contains(&older),
                    "{name} began for the newer library, did not finish, and was last \
                     done for the older one; the plan does not say so:\n{plan}"
                ),
                std::cmp::Ordering::Greater => assert!(
                    line.contains("done for") && line.contains(&older),
                    "{name} is still the older library's and is not said to be:\n{plan}"
                ),
            }
        }
        assert!(place.ran().is_empty(), "a plan ran a step:\n{plan}");
        assert_eq!(
            (
                everything_in(&place.libraries()),
                everything_in(&place.markers())
            ),
            (libraries, markers),
            "a plan changed what it was asked about:\n{plan}"
        );

        // Run again, it goes on from the step that stopped and not from the top.
        place.stops_at(binary, false);
        let resumed = place.built();
        assert_eq!(
            place.ran(),
            all_five()[at..],
            "the run after a stop at {step} did not go on from there:\n{resumed}"
        );
        let out = place.build(&["--dry-run"]);
        let plan = said(&out);
        assert!(
            out.status.success() && !plan.contains("between two libraries"),
            "every step is done for the newer library and the shelf is still \
             said to be between two:\n{plan}"
        );
        assert_eq!(place.reads(), before);
    }
}

/// The one real step that is run here, because it was the one that did not
/// keep the rule. `girsa-companions` wrote its table with a truncating write,
/// and `Shelf` reads that table a line at a time and passes over a line that
/// will not parse. So a run stopped inside the write left the front of a table,
/// and a shelf that offered companions beside some seforim and none beside the
/// rest, which is what a shelf looks like when nothing is beside them.
///
/// A second name for the old file is how the write is seen without stopping
/// it: written in place, the old file changes under that name; written beside
/// and renamed, it never does.
#[test]
fn the_companions_that_were_there_are_whole_until_the_new_ones_are() {
    const OLDER: &str = "{\"work\":\"bavli/berakhot\",\"joined\":0,\"with\":[]}\n";
    let place = Place::new("companions");
    let corpus = place.dir.join("corpus");
    let table = corpus.join("links/companions.jsonl");
    fs::write(&table, OLDER).unwrap();
    let still_held = corpus.join("links/the-table-as-it-was.jsonl");
    fs::hard_link(&table, &still_held).unwrap();

    let status = Command::new(env!("CARGO_BIN_EXE_girsa-companions"))
        .arg(&corpus)
        .status()
        .expect("the step runs");
    assert!(status.success(), "girsa-companions over the fixture shelf");

    let written = fs::read_to_string(&table).unwrap();
    assert!(
        written != OLDER && written.contains("bavli/berakhot"),
        "the step did not write a table of its own:\n{written}"
    );
    assert_eq!(
        fs::read_to_string(&still_held).unwrap(),
        OLDER,
        "the table that was there was written over in place, so a run stopped \
         in the write leaves part of one and nothing to say so"
    );
}

#[test]
fn a_folder_of_tools_with_one_missing_is_refused_before_anything_is_done() {
    let place = Place::new("tools");
    place.arrives(&the_older_archive());
    let missing = format!("girsa-link-types{}", std::env::consts::EXE_SUFFIX);
    fs::remove_file(place.dir.join("tools").join(&missing)).unwrap();

    let out = place.build(&[]);
    let said = said(&out);

    assert!(
        !out.status.success(),
        "a run with a binary missing was started:\n{said}"
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(&missing),
        "the refusal does not name the binary that is not there:\n{said}"
    );
    assert!(
        place.ran().is_empty() && !place.tree().exists(),
        "something was done before the run was refused:\n{said}"
    );
}

/// The half of an update the cases above put on the disk by hand. Here the
/// tool has no archive and no record of one, so it asks for the library, and
/// the answer is the checked-in one: what the release answered, with a body of
/// two seforim.
#[test]
fn an_archive_that_is_fetched_is_recorded_as_what_arrived_and_held_to_it_after() {
    let canned = the_canned_response();
    // The file is not taken at its word about what it holds.
    assert_eq!(
        canned.body,
        the_older_archive(),
        "the canned response no longer carries the archive this file builds as the older one"
    );
    assert_eq!(
        canned.promised,
        canned.body.len(),
        "the canned response is meant to be a whole one"
    );

    let place = Place::new("fetched");
    let zip = place.libraries().join("otzaria_latest.zip");
    let out = place.build_answered_from(&canned.path, &[]);
    let said = said(&out);
    assert!(out.status.success(), "the run did not finish:\n{said}");

    assert!(
        said.contains(&format!("GET {}", canned.url)),
        "the tool did not ask for the request the file holds the answer to:\n{said}"
    );
    assert_eq!(
        fs::read(&zip).ok(),
        Some(canned.body.clone()),
        "what is on the disk is not, byte for byte, what was sent:\n{said}"
    );
    assert!(
        !place.libraries().join("otzaria_latest.zip.part").exists(),
        "the name the archive arrived under was left beside it:\n{said}"
    );
    let record = fs::read_to_string(place.libraries().join("otzaria_latest.zip.done"))
        .unwrap_or_else(|e| panic!("nothing records the archive that arrived ({e}):\n{said}"));
    let recorded: serde_json::Value = serde_json::from_str(&record).expect("the record is JSON");
    let arrived = sha256_of(&zip);
    assert_eq!(
        (
            recorded["bytes"].as_u64(),
            recorded["sha256"].as_str(),
            recorded["from"].as_str()
        ),
        (
            u64::try_from(canned.body.len()).ok(),
            Some(arrived.as_str()),
            Some(canned.url.as_str())
        ),
        "the record is not of the archive that arrived:\n{record}"
    );

    // What was fetched is the library, and the steps were run for it.
    assert_eq!(
        place.sefer("first.txt").as_deref(),
        Some("as it was"),
        "{said}"
    );
    assert_eq!(
        place.sefer("only-in-the-older-one.txt").as_deref(),
        Some("taken out since"),
        "{said}"
    );
    let tree = fs::read_to_string(place.libraries().join("otzaria_latest.done")).unwrap();
    assert!(
        tree.contains(&arrived),
        "the library is not recorded as that archive's:\n{tree}"
    );
    assert_eq!(place.ran(), all_five(), "{said}");

    // The next run has nothing to answer it and asks for nothing.
    let again = place.built();
    assert!(
        !again.contains("GET ") && place.ran().is_empty(),
        "a library that is here and recorded was asked for again:\n{again}"
    );

    // And the record a download writes is one the archive is held to: with the
    // library gone, the archive is measured against it and unpacked, not
    // fetched.
    fs::remove_dir_all(place.tree()).unwrap();
    fs::remove_file(place.libraries().join("otzaria_latest.done")).unwrap();
    let held = place.built();
    assert!(
        held.contains("is the one that was verified") && !held.contains("GET "),
        "the archive was not held to the record its own download wrote:\n{held}"
    );
    assert_eq!(
        place.sefer("first.txt").as_deref(),
        Some("as it was"),
        "{held}"
    );
}

/// The same answer from a server that says one byte more is coming than
/// comes. Every byte that did arrive is a whole archive that would unpack,
/// which is how a download that ended early was taken for the library: the
/// length was read for the progress line and never held against what arrived.
#[test]
fn an_archive_that_arrives_short_of_what_was_promised_is_not_kept() {
    let canned = the_canned_response();
    let place = Place::new("short");
    let mut answer = canned.json.clone();
    let archive = answer["answers"]
        .as_array_mut()
        .expect("it holds answers")
        .iter_mut()
        .find(|answer| {
            answer["request"]["url"]
                .as_str()
                .is_some_and(|url| url.ends_with("/otzaria_latest.zip"))
        })
        .expect("one answer is the archive");
    archive["response"]["headers"]["content-length"] = (canned.promised + 1).to_string().into();
    let short = place.dir.join("an-answer-that-ends-a-byte-short.json");
    fs::write(&short, serde_json::to_string(&answer).unwrap()).unwrap();

    let out = place.build_answered_from(&short, &[]);
    let said = said(&out);

    assert!(
        !out.status.success(),
        "an archive a byte short of what the server said was coming was taken:\n{said}"
    );
    assert!(
        said.contains("the partial file was deleted"),
        "it does not say what became of what did arrive:\n{said}"
    );
    let left: Vec<String> = everything_in(&place.libraries())
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        left,
        Vec::<String>::new(),
        "something of a download that ended short was left where an archive is looked for:\n{said}"
    );
    assert!(
        place.ran().is_empty(),
        "a step was run for a library that never arrived:\n{said}"
    );
}

/// What GitHub publishes beside the archive is the sha256 and size the release
/// itself says the archive has (#90). A server that hands over different bytes
/// of the same length — or the right bytes for another release — is refused,
/// and nothing of it is left where a library would be looked for.
#[test]
fn an_archive_that_is_not_the_releases_provenance_is_refused() {
    let canned = the_canned_response();
    let place = Place::new("provenance");
    let mut answer = canned.json.clone();
    let provenance = answer["answers"]
        .as_array_mut()
        .expect("it holds answers")
        .iter_mut()
        .find(|answer| {
            answer["request"]["url"]
                .as_str()
                .is_some_and(|url| url.ends_with("/otzaria_release_provenance.json"))
        })
        .expect("one answer is the provenance");
    let text = provenance["response"]["body"]["text"]
        .as_str()
        .expect("the provenance answer is text");
    let mut document: serde_json::Value =
        serde_json::from_str(text).expect("the provenance is JSON");
    document["asset"]["sha256"] = "0".repeat(64).into();
    provenance["response"]["body"]["text"] = serde_json::to_string(&document).unwrap().into();
    let wrong = place.dir.join("an-answer-with-another-releases-sha.json");
    fs::write(&wrong, serde_json::to_string(&answer).unwrap()).unwrap();

    let out = place.build_answered_from(&wrong, &[]);
    let said = said(&out);

    assert!(
        !out.status.success(),
        "an archive whose sha256 was not the release's was taken:\n{said}"
    );
    assert!(
        said.contains("release provenance") && said.contains("sha256"),
        "it does not say which provenance the archive failed:\n{said}"
    );
    let left: Vec<String> = everything_in(&place.libraries())
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        left,
        Vec::<String>::new(),
        "something of an archive that failed its provenance was left behind:\n{said}"
    );
    assert!(
        place.ran().is_empty(),
        "a step was run for an archive that failed its provenance:\n{said}"
    );
}
