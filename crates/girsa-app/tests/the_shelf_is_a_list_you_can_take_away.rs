//! `girsa-shelf list` hands the whole shelf over as a table: one row per sefer,
//! the catalogue's own words, and nothing else on standard output.
//!
//! # Why this exists
//!
//! Issue #67, finding A6. A library that publishes its catalogue as a list lets
//! a reader see what is and is not there without asking. Girsa's catalogue was
//! `works/index.jsonl` — complete, and one JSON object per line, which no
//! spreadsheet opens. The only way to see the shelf outside the window was the
//! tree `girsa-shelf` prints, which stops at two levels and names no sefer.
//!
//! # What is held here
//!
//! The real binary, over the fixture shelf:
//!
//! * the first line is the header and every sefer the shelf holds is one row
//!   after it, in the shelf's own order — so a missing row is a missing sefer;
//! * a title with a comma in it (`Shulchan Arukh, Orach Chayim`) is one field,
//!   which is the whole difficulty of the format;
//! * what the catalogue does not state is blank. No work on the fixture shelf
//!   states a licence, and one states no edition at all, so a value in either
//!   place would be one this tool made up (spec.md §13);
//! * a sefer of the reader's own is on the list like any other.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use girsa_app::shelf::Shelf;
use girsa_corpus::{csv, listing};

/// What `girsa-shelf <corpus> <personal> list` wrote to standard output.
fn listed(corpus: &Path, personal: &Path) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_girsa-shelf"))
        .arg(corpus)
        .arg(personal)
        .arg("list")
        .output()
        .expect("girsa-shelf runs");
    assert!(
        out.status.success(),
        "girsa-shelf list: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("the list is UTF-8")
}

fn column(name: &str) -> usize {
    listing::COLUMNS
        .iter()
        .position(|c| *c == name)
        .expect("a column of that name")
}

/// The rows after the header, each split into its fields.
fn rows(list: &str) -> Vec<Vec<String>> {
    let mut lines = list.lines();
    assert_eq!(
        csv::fields(lines.next().expect("a header")),
        listing::COLUMNS,
        "the first line names the columns"
    );
    lines.map(csv::fields).collect()
}

#[test]
fn every_sefer_on_the_shelf_is_one_row_and_nothing_else_is_printed() {
    let fixture = girsa_fixture::shelf();
    let shelf = Shelf::open(fixture.root(), fixture.personal()).expect("the shelf opens");
    let works = shelf.works();
    assert!(works.len() > 20, "only {} works to list", works.len());

    let rows = rows(&listed(fixture.root(), fixture.personal()));
    assert_eq!(
        rows.len(),
        works.len(),
        "one row per sefer and no tree under them"
    );

    for (row, work) in rows.iter().zip(works) {
        assert_eq!(row.len(), listing::COLUMNS.len(), "{}: {row:?}", work.slug);
        assert_eq!(row[column("id")], work.slug);
        assert_eq!(row[column("title")], work.he_title);
        assert_eq!(row[column("english_title")], work.en_title);
        assert_eq!(
            row[column("author")],
            work.author.clone().unwrap_or_default()
        );
        assert_eq!(row[column("source")], work.source.as_str());
        assert_eq!(row[column("file")], work.origin.display().to_string());
    }
}

#[test]
fn a_title_with_a_comma_is_one_field_and_what_is_not_stated_is_blank() {
    let fixture = girsa_fixture::shelf();
    let rows = rows(&listed(fixture.root(), fixture.personal()));
    let row_of = |id: &str| {
        rows.iter()
            .find(|row| row[column("id")] == id)
            .unwrap_or_else(|| panic!("{id} is not on the list"))
    };

    let orach_chayim = row_of("shulchan-arukh/orach-chayim");
    assert_eq!(
        orach_chayim[column("english_title")],
        "Shulchan Arukh, Orach Chayim"
    );
    assert_eq!(orach_chayim[column("date")], "1563 CE");
    assert_eq!(
        orach_chayim[column("provenance")],
        "https://www.sefaria.org/"
    );
    assert!(
        !orach_chayim[column("author")].is_empty(),
        "the fixture names its author"
    );
    assert!(!orach_chayim[column("category")].is_empty());

    // The one work the fixture reads out of a tree that declares nothing.
    let tzlach = row_of("otzaria/tzlach-berakhot");
    assert_eq!(tzlach[column("source")], "otzaria");
    assert_eq!(tzlach[column("edition")], "");
    assert_eq!(tzlach[column("provenance")], "");

    for row in &rows {
        assert_eq!(
            row[column("licence")],
            "",
            "{} states no licence, and the list gave it one",
            row[column("id")]
        );
    }
}

#[test]
fn a_sefer_of_your_own_is_on_the_list_like_any_other() {
    let fixture = girsa_fixture::shelf();
    let scratch: PathBuf = std::env::temp_dir().join("girsa-shelf-list-mine");
    let _ = std::fs::remove_dir_all(&scratch);
    let personal = scratch.join("personal");
    std::fs::create_dir_all(&personal).expect("a personal layer");
    let handout = scratch.join("handout.txt");
    std::fs::write(&handout, "the first paragraph\n\nand the second").expect("a file to drop");

    let mut shelf = Shelf::open(fixture.root(), &personal).expect("the shelf opens");
    let slug = shelf
        .add_mine(&handout, Some("My notes, second draft"))
        .expect("it is added");
    let before = shelf.works().len();

    let rows = rows(&listed(fixture.root(), &personal));
    assert_eq!(rows.len(), before, "the corpus's seforim and the one added");
    let mine = rows
        .iter()
        .find(|row| row[column("id")] == slug)
        .expect("the sefer just added is on the list");
    assert_eq!(mine[column("title")], "My notes, second draft");
    assert_eq!(mine[column("source")], "mine");
}
