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
//!   after it — so a missing row is a missing sefer;
//! * the rows are in the order the bookcase is read, top to bottom, and not
//!   in the order of the catalogue file, so the list can be read against the
//!   window and Genesis is not wherever the importer happened to write it;
//! * a title with a comma in it (`Shulchan Arukh, Orach Chayim`) is one field,
//!   which is the whole difficulty of the format;
//! * what the catalogue does not state is blank. No work on the fixture shelf
//!   states a licence, and one states no edition at all, so a value in either
//!   place would be one this tool made up (spec.md §13);
//! * a sefer of the reader's own is on the list like any other;
//! * `shelf` is where the bookcase stands each sefer, shelf by shelf from the
//!   top, and a sefer the reader moved is listed where they put it. `category`
//!   stays what the corpus said. The list had only `category`, so it could not
//!   be checked against the window and did not know about a move;
//! * given a file, it writes the file itself: the byte-order mark Excel needs
//!   to read the Hebrew, then byte for byte what it prints without one. The
//!   mark is in the file and never down the pipe.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use girsa_app::shelf::Shelf;
use girsa_app::taxonomy::Branch;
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

    for work in works {
        let mut of_this: Vec<&Vec<String>> = rows
            .iter()
            .filter(|row| row[column("id")] == work.slug)
            .collect();
        assert_eq!(of_this.len(), 1, "{} is on the list once", work.slug);
        let row = of_this.remove(0);
        assert_eq!(row.len(), listing::COLUMNS.len(), "{}: {row:?}", work.slug);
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

/// Every sefer the bookcase shows, with the titles of the shelves above it.
///
/// The way the window gets there: down the tree, and on each shelf the seforim
/// `works_on` says stand on it. The gathered-seforim child shares its parent's
/// key and is not a level of its own.
fn as_the_bookcase_draws_it(shelf: &Shelf) -> Vec<(String, Vec<String>)> {
    fn walk(
        shelf: &Shelf,
        branch: &Branch,
        above: &[String],
        out: &mut Vec<(String, Vec<String>)>,
    ) {
        if branch.loose {
            return;
        }
        let mut path = above.to_vec();
        path.push(branch.title.clone());
        for work in shelf.works_on(&branch.key) {
            out.push((work.slug.clone(), path.clone()));
        }
        for child in &branch.children {
            walk(shelf, child, &path, out);
        }
    }

    let mut out = Vec::new();
    for root in shelf.tree() {
        walk(shelf, &root, &[], &mut out);
    }
    out
}

/// Each row's sefer and shelf, in the order the rows came.
fn placed(rows: &[Vec<String>]) -> Vec<(String, String)> {
    rows.iter()
        .map(|row| (row[column("id")].clone(), row[column("shelf")].clone()))
        .collect()
}

/// The same pairs, as the bookcase has them.
fn drawn(shelf: &Shelf) -> Vec<(String, String)> {
    as_the_bookcase_draws_it(shelf)
        .into_iter()
        .map(|(slug, path)| (slug, path.join(" / ")))
        .collect()
}

#[test]
fn the_rows_are_the_bookcase_read_top_to_bottom_each_with_its_shelf() {
    let fixture = girsa_fixture::shelf();
    let shelf = Shelf::open(fixture.root(), fixture.personal()).expect("the shelf opens");
    let bookcase = as_the_bookcase_draws_it(&shelf);
    assert_eq!(
        bookcase.len(),
        shelf.works().len(),
        "the bookcase shows every sefer once"
    );
    assert!(
        bookcase.iter().any(|(_, path)| path.len() > 1),
        "some sefer stands on a shelf inside a shelf, or a path is never more than a name"
    );
    // Or the order below would be the catalogue's by coincidence, and a list
    // that never left the order of the file would pass.
    let in_the_file: Vec<&str> = shelf.works().iter().map(|w| w.slug.as_str()).collect();
    let on_the_shelf: Vec<&str> = bookcase.iter().map(|(slug, _)| slug.as_str()).collect();
    assert_ne!(
        in_the_file, on_the_shelf,
        "the fixture's catalogue is not in bookcase order"
    );

    let rows = rows(&listed(fixture.root(), fixture.personal()));
    assert_eq!(
        placed(&rows),
        drawn(&shelf),
        "sefer by sefer, in the order and on the shelf the bookcase has it"
    );
}

#[test]
fn a_sefer_you_moved_is_listed_where_you_put_it_and_its_category_is_unchanged() {
    const MOVED: &str = "bavli/berakhot";
    const LEFT: &str = "genesis";

    let fixture = girsa_fixture::shelf();
    let scratch: PathBuf = std::env::temp_dir().join("girsa-shelf-list-moved");
    let _ = std::fs::remove_dir_all(&scratch);
    let personal = scratch.join("personal");
    std::fs::create_dir_all(&personal).expect("a personal layer");

    let before = rows(&listed(fixture.root(), &personal));
    let row_of = |rows: &[Vec<String>], id: &str| {
        rows.iter()
            .find(|row| row[column("id")] == id)
            .unwrap_or_else(|| panic!("{id} is not on the list"))
            .clone()
    };
    assert_ne!(row_of(&before, MOVED)[column("shelf")], "Lent out");

    let moved = Command::new(env!("CARGO_BIN_EXE_girsa-shelf"))
        .arg(fixture.root())
        .arg(&personal)
        .args(["move", MOVED, "Lent out"])
        .output()
        .expect("girsa-shelf runs");
    assert!(
        moved.status.success(),
        "girsa-shelf move: {}",
        String::from_utf8_lossy(&moved.stderr)
    );

    let after = rows(&listed(fixture.root(), &personal));
    assert_eq!(row_of(&after, MOVED)[column("shelf")], "Lent out");
    assert_eq!(
        row_of(&after, MOVED)[column("category")],
        row_of(&before, MOVED)[column("category")],
        "where the corpus files it is not the reader's to change"
    );
    assert_eq!(
        row_of(&after, LEFT),
        row_of(&before, LEFT),
        "a sefer nobody moved is where it was"
    );

    // And the row itself went with it: the list is still the bookcase read
    // top to bottom, with a shelf in it that the reader made.
    let shelf = Shelf::open(fixture.root(), &personal).expect("the shelf opens");
    assert_eq!(placed(&after), drawn(&shelf));
    assert_ne!(
        placed(&after)
            .iter()
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>(),
        placed(&before)
            .iter()
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>(),
        "moving a sefer to a new shelf moves its row"
    );
}

#[test]
fn a_loop_in_a_hand_edited_shelf_does_not_take_a_row_off_the_list() {
    let fixture = girsa_fixture::shelf();
    let scratch: PathBuf = std::env::temp_dir().join("girsa-shelf-list-loop");
    let _ = std::fs::remove_dir_all(&scratch);
    let personal = scratch.join("personal");
    std::fs::create_dir_all(&personal).expect("a personal layer");
    // `put_shelf` refuses this; a text editor does not.
    std::fs::write(
        personal.join("shelf.json"),
        r#"{"works":{"genesis":"A"},"shelves":{"A":"B","B":"A"}}"#,
    )
    .expect("an arrangement with a loop in it");

    let shelf = Shelf::open(fixture.root(), &personal).expect("the shelf opens");
    let rows = rows(&listed(fixture.root(), &personal));
    assert_eq!(
        rows.len(),
        shelf.works().len(),
        "every sefer is still a row"
    );
    assert_eq!(placed(&rows), drawn(&shelf));
    let genesis = rows
        .iter()
        .find(|row| row[column("id")] == "genesis")
        .expect("the sefer on the looped shelf is on the list");
    assert!(
        genesis[column("shelf")].contains('A'),
        "and it says which shelf: {:?}",
        genesis[column("shelf")]
    );
}

#[test]
fn given_a_file_it_writes_the_same_list_there_marked_for_a_spreadsheet() {
    let fixture = girsa_fixture::shelf();
    let printed = listed(fixture.root(), fixture.personal());
    assert!(
        printed.starts_with("id,"),
        "down a pipe the first field of the first line is `id`, with no mark before it"
    );

    let scratch: PathBuf = std::env::temp_dir().join("girsa-shelf-list-file");
    let _ = std::fs::remove_dir_all(&scratch);
    // A directory that is not there yet, and a name with a space in it.
    let file = scratch.join("lists").join("my shelf.csv");

    let out = Command::new(env!("CARGO_BIN_EXE_girsa-shelf"))
        .arg(fixture.root())
        .arg(fixture.personal())
        .arg("list")
        .arg(&file)
        .output()
        .expect("girsa-shelf runs");
    assert!(
        out.status.success(),
        "girsa-shelf list <file>: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let written = std::fs::read(&file).expect("the file it was given is there");
    assert_eq!(
        written[..3],
        [0xEF, 0xBB, 0xBF],
        "the file begins with the UTF-8 byte-order mark"
    );
    assert_eq!(
        &written[3..],
        printed.as_bytes(),
        "after the mark, the file is what `list` prints"
    );
    assert!(
        !girsa_corpus::beside::temp_path(&file).exists(),
        "nothing half-written is left beside it"
    );

    // What it says it did, and not the list a second time.
    let said = String::from_utf8(out.stdout).expect("UTF-8");
    let seforim = printed.lines().count() - 1;
    assert_eq!(
        said.trim_end(),
        format!("{seforim} seforim listed in {}", file.display())
    );
}

#[test]
fn a_file_that_cannot_be_written_is_a_failure_that_names_it() {
    let fixture = girsa_fixture::shelf();
    let scratch: PathBuf = std::env::temp_dir().join("girsa-shelf-list-refused");
    let _ = std::fs::remove_dir_all(&scratch);
    // A directory where the file should go: nothing can be renamed over it.
    let taken = scratch.join("shelf.csv");
    std::fs::create_dir_all(taken.join("inside")).expect("a directory in the way");

    let out = Command::new(env!("CARGO_BIN_EXE_girsa-shelf"))
        .arg(fixture.root())
        .arg(fixture.personal())
        .arg("list")
        .arg(&taken)
        .output()
        .expect("girsa-shelf runs");
    assert_eq!(out.status.code(), Some(1), "a run that failed exits 1");
    assert!(out.stdout.is_empty(), "and does not say it listed anything");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(
        said.contains(&taken.display().to_string()),
        "the file is named: {said}"
    );
    assert!(
        !girsa_corpus::beside::temp_path(&taken).exists(),
        "nothing half-written is left beside it"
    );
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
