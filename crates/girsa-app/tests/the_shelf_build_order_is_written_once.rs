//! The order the shelf is built in is written down in four venues, and the
//! one that performs it is a program.
//!
//! Lamdan item 7 (`audit/README.md`) counted them: `tools/build-a-shelf.mjs`,
//! `docs/tools.md`, `docs/the-libraries.md` and `docs/troubleshooting.md`, all
//! describing six steps. Prose that restates a list is a second copy of it, and
//! the copy that is not edited drifts — the audit already found one that had.
//! Two ways to end that: stop restating it, or check the restatements. A reader
//! who wants to do the steps by hand needs the list in prose, so this does the
//! second half: **the program is the order, and the prose has to agree with it,
//! in sequence.**
//!
//! What this catches is the shape the audit reported, which no spell-check
//! would. A step inserted into the program and not the docs, a step dropped from
//! a block that still says "the six below", a list that stops before the step
//! everybody forgets (`girsa-companions`), and a reordering. It does not judge
//! the words around the commands: what a step is *for* is one place's job and
//! that place is `docs/tools.md`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root resolves")
}

fn read(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join(name)).unwrap_or_else(|e| panic!("{name} reads: {e}"))
}

/// The binaries `tools/build-a-shelf.mjs` runs, in the order it runs them.
///
/// Read out of the program rather than listed here, so the program is the one
/// copy. A `tool("girsa-x")` whose line starts with `run(` or `runStep(` is a
/// step; the crate map at the top of the file names the same binaries and is
/// not a step, which is why the check is on the call and not on the name.
fn performed(shelf: &str) -> Vec<String> {
    let mut steps: Vec<(usize, String)> = Vec::new();
    for (index, line) in shelf.lines().enumerate() {
        let trimmed = line.trim_start();
        if !(trimmed.starts_with("run(") || trimmed.starts_with("runStep(")) {
            continue;
        }
        if let Some(at) = line.find("tool(\"girsa-") {
            let rest = &line[at + "tool(\"".len()..];
            if let Some(end) = rest.find('"') {
                steps.push((index, rest[..end].to_string()));
            }
        }
    }
    steps.sort();
    steps.into_iter().map(|(_, name)| name).collect()
}

/// Every `girsa-*` a document names inside a fenced `sh` block, in order.
///
/// Fenced shell blocks and not prose, because prose mentions a binary in a
/// sentence about what it does — the audit's complaint was about the *lists*,
/// where a missing line is a missing step.
fn listed(doc: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut inside = false;
    for line in doc.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            inside = trimmed == "```sh";
            continue;
        }
        if !inside {
            continue;
        }
        for tool in binaries_in(line) {
            // First appearance only. A page that explains a command twice is
            // not claiming an order twice, and a document that runs a step in
            // two places has said the same thing twice rather than contradicted
            // itself.
            if !found.contains(&tool) {
                found.push(tool);
            }
        }
    }
    found
}

/// The `girsa-…` names on one line, preferring the binary after `--bin`.
///
/// `cargo run -p girsa-link --bin girsa-link-types` names a crate and a
/// binary; the step is the binary, and reading the crate would make every
/// line's answer `girsa-link`.
fn binaries_in(line: &str) -> Vec<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    for (at, word) in words.iter().enumerate() {
        if *word == "--bin" {
            if let Some(name) = words.get(at + 1) {
                return vec![name.trim_matches('"').to_string()];
            }
        }
    }
    words
        .iter()
        .find(|word| word.starts_with("girsa-") && !word.contains('/'))
        .map(|word| vec![word.trim_matches('"').to_string()])
        .unwrap_or_default()
}

/// Whether `sub` appears in `all`, in order, allowing gaps.
fn in_order(all: &[String], sub: &[String]) -> bool {
    let mut at = 0;
    for want in sub {
        match all[at..].iter().position(|have| have == want) {
            Some(found) => at += found + 1,
            None => return false,
        }
    }
    true
}

/// The shelf steps, as the program performs them.
#[test]
fn the_program_performs_six_steps_and_this_is_their_order() {
    let steps = performed(&read(&repo(), "tools/build-a-shelf.mjs"));
    assert_eq!(
        steps,
        [
            "girsa-fetch",
            "girsa-import",
            "girsa-link-import",
            "girsa-link-types",
            "girsa-companions",
            "girsa-index",
        ],
        "the shelf build's own order, and the count its documentation states"
    );
}

/// `docs/tools.md` is the list a reader types, so it is the whole order.
#[test]
fn the_manual_list_is_the_whole_order_in_the_same_order() {
    let root = repo();
    let steps = performed(&read(&root, "tools/build-a-shelf.mjs"));
    let doc = read(&root, "docs/tools.md");
    let listed: Vec<String> = listed(&doc)
        .into_iter()
        .filter(|tool| steps.contains(tool))
        .collect();
    assert_eq!(
        listed, steps,
        "docs/tools.md's shell block is the shelf order, all of it and in order"
    );
    assert!(
        doc.contains("It runs the six below in order"),
        "and it says how many, so a step added to the program is a sentence to edit"
    );
}

/// The other venues list the part of the order they are talking about, and a
/// list that stops before the step everybody forgets is the audit's finding.
#[test]
fn every_venue_lists_its_steps_in_the_programs_order() {
    let root = repo();
    let steps = performed(&read(&root, "tools/build-a-shelf.mjs"));
    let mut wrong = Vec::new();
    for name in [
        "docs/tools.md",
        "docs/the-libraries.md",
        "docs/troubleshooting.md",
        "docs/start-here.md",
    ] {
        let doc = read(&root, name);
        let listed: Vec<String> = listed(&doc)
            .into_iter()
            .filter(|tool| steps.contains(tool))
            .collect();
        if listed.is_empty() {
            continue;
        }
        if !in_order(&steps, &listed) {
            wrong.push(format!("{name}: {listed:?} is not the program's order"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a venue restates the order wrongly:\n  {}",
        wrong.join("\n  ")
    );
}

/// And none of them stops one short of the cache that goes silently short.
///
/// `girsa-companions` is the step the audit called easiest to miss: nothing
/// refuses without it, the מפרשים list is simply shorter than it should be, in
/// a way a reader reads as *this sefer has no commentaries*. A hand list that
/// reaches `girsa-link-types` and stops is that failure written down.
#[test]
fn a_list_that_reaches_the_caches_reaches_companions() {
    let root = repo();
    let mut wrong = Vec::new();
    for name in [
        "docs/tools.md",
        "docs/the-libraries.md",
        "docs/troubleshooting.md",
        "docs/start-here.md",
    ] {
        let doc = read(&root, name);
        let listed = listed(&doc);
        if listed.iter().any(|t| t == "girsa-link-types")
            && !listed.iter().any(|t| t == "girsa-companions")
        {
            wrong.push(name.to_string());
        }
    }
    assert!(
        wrong.is_empty(),
        "a venue lists the caches and not the companions step, which nothing refuses without: {wrong:?}"
    );
}

/// Every tool the shelf build runs is built and packed into the release archive.
///
/// F20: the archive held five tools and the program runs six. A reader who
/// installed from a release stopped at `girsa-companions`, or skipped it and
/// got a shelf whose מפרשים list was silently short. The workflow's own comment
/// had already been wrong twice about the count; this reads the commands it
/// actually runs rather than trusting the comment.
#[test]
fn the_release_tools_archive_packs_every_step_of_the_shelf_build() {
    let root = repo();
    let ci = read(&root, ".github/workflows/ci.yml");
    let start = ci
        .find("- name: The corpus tools")
        .expect("ci.yml has the corpus tools step");
    let rest = &ci[start..];
    let block = rest
        .split_once("- uses:")
        .map_or(rest, |(before, _)| before);
    let steps = performed(&read(&root, "tools/build-a-shelf.mjs"));
    let mut wrong = Vec::new();
    for tool in &steps {
        if !block.contains(&format!("--bin {tool}")) {
            wrong.push(format!("{tool} is not built with `--bin`"));
        }
        let copied = format!("target/release/{tool}${{{{ matrix.ext }}}}");
        if !block.contains(&copied) {
            wrong.push(format!("{tool} is not copied into tools-out"));
        }
    }
    assert!(
        wrong.is_empty(),
        "the release tools archive does not hold every shelf-build step:\n  {}",
        wrong.join("\n  ")
    );
}

/// #89: the extractor order follows the archive's extension and a failed
/// extractor's stderr is kept quiet until every one has failed. GNU tar on
/// Linux used to print five errors on every `.zip` before the `unzip` that
/// worked, and `unzip` itself is now first for a `.zip`; a UTF-8 locale is
/// passed to the child so `אוצריא` does not become `??????` on macOS (#80).
#[test]
fn the_extractor_that_matches_the_archive_is_tried_first_and_failures_stay_quiet() {
    let shelf = read(&repo(), "tools/build-a-shelf.mjs");
    let start = shelf
        .find("function unzip(")
        .expect("build-a-shelf has unzip");
    let end = shelf[start..]
        .find("\n}\n")
        .map(|at| start + at + 3)
        .expect("unzip ends");
    let unzip = &shelf[start..end];
    assert!(
        unzip.contains("if (named.endsWith(\".rar\")) candidates = [rar, unrar, sevenZip];"),
        "a RAR archive tries unar, unrar and 7z, in that order:\n{unzip}"
    );
    assert!(
        unzip.contains("else if (named.endsWith(\".zip\")) candidates = [zip, tar, winzip];"),
        "a zip tries unzip before GNU tar:\n{unzip}"
    );
    assert!(
        unzip.contains("candidates = [tar, sevenZip, zip, rar, winzip];"),
        "a tar archive tries tar first and only then the others:\n{unzip}"
    );
    assert!(
        unzip.contains("LANG:") && unzip.contains("LC_ALL:"),
        "the child gets a UTF-8 locale so a Hebrew top folder survives:\n{unzip}"
    );
    assert!(
        unzip.contains("stdio: [\"ignore\", \"inherit\", \"pipe\"]")
            && !unzip.contains("stdio: \"inherit\""),
        "failed candidates' stderr is captured rather than printed as it happens:\n{unzip}"
    );
    assert!(
        unzip.contains("result.stderr") && unzip.contains("Every extractor failed"),
        "stderr is shown only when every extractor failed:\n{unzip}"
    );
}

/// #90/#93: the maintained repository is the default, the release's own
/// provenance is what an archive is held to, and the shelf's marked counts are
/// tied to the lockfile naming both releases, their hashes and metadata counts.
#[test]
fn the_shelf_counts_are_measured_against_the_named_releases_in_the_lock() {
    let root = repo();
    let shelf = read(&root, "tools/build-a-shelf.mjs");
    assert!(
        shelf.contains("const OTZARIA_REPO = \"Otzaria/otzaria-library\";"),
        "the default repository is the maintained one (#90)"
    );
    assert!(
        shelf.contains("otzaria_release_provenance.json")
            && shelf.contains("archiveProvenance")
            && shelf.contains("expected.sha256"),
        "the release's provenance sha256 is fetched and checked before keeping the archive (#90)"
    );

    let lock: serde_json::Value =
        serde_json::from_str(&read(&root, "docs/shelf/shelf.lock.json")).expect("lock is JSON");
    let inputs = lock["inputs"].as_array().expect("inputs are listed");
    let maintained = inputs
        .iter()
        .find(|input| input["repo"] == "Otzaria/otzaria-library")
        .expect("the maintained release is named in the lock");
    assert_eq!(
        maintained["release"], "library-links-50092592439-1-af8a84aad326",
        "the lock names the exact release tag"
    );
    assert_eq!(
        maintained["metadata_entries"], 9572,
        "the maintained release's metadata count is pinned"
    );
    assert_eq!(
        maintained["sha256"], "0f4e0f516d2bdec6ce2dd98bdbe326401f0f94f8f1cb010e02f956242b1d60f9",
        "the maintained archive's sha256 is pinned"
    );
    let mirror = inputs
        .iter()
        .find(|input| input["repo"] == "Sivan22/otzaria-library")
        .expect("the 2024 mirror is named in the lock");
    assert_eq!(mirror["metadata_entries"], 7041);
    assert_eq!(
        lock["output"]["works"], 8743,
        "the union output's work count is pinned"
    );
    let imported = &lock["import"];
    assert_eq!(imported["works"], 9324);
    assert_eq!(imported["shared_with_sefaria"], 5639);
    assert_eq!(imported["otzaria_only"], 3104);
    assert_eq!(imported["sefaria_only"], 581);

    let spec = read(&root, "spec.md");
    assert!(
        spec.contains("**3,104**<!--=otzaria-only-->")
            && spec.contains("**9,324**<!--=union-works-->"),
        "spec.md §2.3 carries the re-measured marked counts"
    );
    // #92: the chosen library is the union shelf, where shared is thousands
    // rather than the 17 of the unaligned 2026 release alone.
    assert!(
        imported["shared_with_sefaria"].as_u64().unwrap_or(0) > 1_000,
        "shared with Sefaria is the union shelf's thousands, not the 17 of the raw 2026 release"
    );

    let libraries = read(&root, "docs/the-libraries.md");
    for need in [
        "library-links-50092592439-1-af8a84aad326",
        "0f4e0f516d2bdec6ce2dd98bdbe326401f0f94f8f1cb010e02f956242b1d60f9",
        "2cb748c031f56ed2a04e5506d3589fb37746c3b60c39edc8d744e5f0b0aa77ce",
        "9,572",
        "7,041",
        "2026-12-18",
    ] {
        assert!(
            libraries.contains(need),
            "docs/the-libraries.md does not carry the named release fact `{need}`"
        );
    }
}

/// #91: OtzarLib keeps books in Git LFS, so a two-line pointer file is
/// detected by name and the run refuses with the count and the install line
/// before laying out a shelf of pointers.
#[test]
fn a_git_lfs_pointer_in_a_checkout_is_named_and_refused_not_laid_out() {
    let root = repo();
    let shelf = read(&root, "tools/build-a-shelf.mjs");
    assert!(
        shelf.contains("version https://git-lfs")
            && shelf.contains("settleLfs")
            && shelf.contains("git lfs pull")
            && shelf.contains("git-lfs is not installed"),
        "build-a-shelf has the pointer detector and refusal"
    );
    let layout = read(&root, "tools/lay-out-otzarlib.mjs");
    assert!(
        layout.contains("SKIPPED ${count} ${kind} files"),
        "the layout tool says how many files were skipped and of what kind"
    );

    let scratch = std::env::temp_dir().join(format!("girsa-lfs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let pointers = scratch.join("pointers");
    let real = scratch.join("real");
    std::fs::create_dir_all(pointers.join("books")).unwrap();
    std::fs::create_dir_all(real.join("books")).unwrap();
    std::fs::write(
        pointers.join("books/book.rar"),
        "version https://git-lfs.github.com/spec/v1\noid sha256:0123456789abcdef\nsize 42\n",
    )
    .unwrap();
    std::fs::write(
        real.join("books/book.pdf"),
        "not a pointer, and long enough to skip by size",
    )
    .unwrap();

    let tool = root.join("tools/build-a-shelf.mjs");
    let script = r#"
import { pathToFileURL } from "node:url";
const { settleLfs } = await import(pathToFileURL(process.env.GIRSA_SHELF_TOOL).href);
try {
  settleLfs(process.env.GIRSA_REAL);
  process.stdout.write("REAL_OK\n");
} catch (error) {
  process.stdout.write(`REAL_FAILED: ${error.message}\n`);
}
try {
  settleLfs(process.env.GIRSA_POINTERS);
  process.stdout.write("POINTERS_ACCEPTED\n");
} catch (error) {
  process.stdout.write(`POINTERS_REFUSED: ${error.message}\n`);
}
"#;
    let node = std::env::var_os("PATH")
        .and_then(|path| {
            std::env::split_paths(&path)
                .map(|dir| dir.join("node"))
                .find(|candidate| candidate.is_file())
        })
        .unwrap_or_else(|| std::path::PathBuf::from("node"));
    let out = Command::new(node)
        .arg("--input-type=module")
        .arg("-e")
        .arg(script)
        .env("GIRSA_SHELF_TOOL", &tool)
        .env("GIRSA_REAL", &real)
        .env("GIRSA_POINTERS", &pointers)
        // git is not on this child's PATH, so settleLfs's git-lfs pull fails
        // the way a machine without git-lfs fails it. The executable is already
        // in hand: clearing PATH before spawning `node` would hide the very
        // program the test means to run.
        .env("PATH", "")
        .output()
        .expect("node runs the pointer fixture");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&scratch);
    assert!(out.status.success(), "node did not finish:\n{said}");
    assert!(
        said.contains("REAL_OK"),
        "a non-pointer was refused:\n{said}"
    );
    assert!(
        said.contains("POINTERS_REFUSED:")
            && said.contains("1 Git LFS pointer file")
            && said.contains("book.rar")
            && said.contains("git-lfs is not installed"),
        "the pointer fixture was not named and refused:\n{said}"
    );
}

/// #91: laying out a checkout says how many files of each skipped kind it
/// left out, rather than quietly shelving a fraction of the library.
#[test]
fn laying_out_otzarlib_reports_the_kinds_it_cannot_shelve() {
    let root = repo();
    let scratch = std::env::temp_dir().join(format!("girsa-layout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let books = scratch.join("checkout/ספרים/תשובות/ראשונים");
    std::fs::create_dir_all(&books).unwrap();
    std::fs::write(books.join("שו''ת.txt"), "ענה\n").unwrap();
    std::fs::write(books.join("סרוק.pdf"), "not really a pdf").unwrap();
    std::fs::write(books.join("דחוס.rar"), "not really a rar").unwrap();
    let out = scratch.join("shelf");
    let run = Command::new("node")
        .arg(root.join("tools/lay-out-otzarlib.mjs"))
        .arg(scratch.join("checkout"))
        .arg(&out)
        .output()
        .expect("node runs the layout tool");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let _ = std::fs::remove_dir_all(&scratch);
    assert!(run.status.success(), "layout tool failed:\n{said}");
    assert!(
        said.contains("SKIPPED 1 .pdf files") && said.contains("SKIPPED 1 .rar files"),
        "the layout report does not say how many files were skipped and of what kind:\n{said}"
    );
    assert!(said.contains("placed 1 seforim"), "{said}");
}
