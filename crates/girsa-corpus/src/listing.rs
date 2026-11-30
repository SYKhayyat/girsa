//! The shelf as a list a reader can take away.
//!
//! A catalogue you can open in a spreadsheet is how a library shows what is on
//! it and what is not without being asked. `works/index.jsonl` already holds
//! every fact here; it is one JSON object per line, which a program reads and a
//! person does not.
//!
//! # What a row says, and what it leaves blank
//!
//! One row per work, in the order the works were given, with the columns in
//! [`COLUMNS`]. Every value but one is the catalogue's own. A work that states
//! no author, edition or licence has an **empty field** there: a blank is
//! something a reader can act on, and a licence filled in by this module would
//! be a claim nobody made (spec.md §13).
//!
//! `file` is where the text was read from, as the catalogue recorded it, so two
//! rows that look like one sefer can be told apart by where each came from.
//!
//! # `shelf` is the one the catalogue does not know
//!
//! `category` is where the corpus the sefer came from files it, in that
//! corpus's words. `shelf` is where it stands in the reader's bookcase, which
//! is the shipped taxonomy with their own moves and renames on top. Only the
//! caller holds that, so the caller hands it in with each work: the shelves
//! from the top of the bookcase down to the sefer's own.
//!
//! # Down a pipe, or into a file
//!
//! [`csv`] is the list as plain UTF-8, for a pipe and for anything that reads
//! the first field of the first line as `id`. [`file`] is the same list with
//! [`MARK`] in front, for a file somebody opens by double-clicking it: without
//! the mark Excel reads a `.csv` in the machine's own code page, and every
//! Hebrew title in it comes out as noise.

use crate::csv;
use crate::work::Work;

/// The header, in the order [`row`] fills it.
pub const COLUMNS: [&str; 13] = [
    "id",
    "title",
    "english_title",
    "author",
    "era",
    "date",
    "shelf",
    "category",
    "source",
    "edition",
    "provenance",
    "licence",
    "file",
];

/// What stands between the levels of a path in one field.
const BETWEEN_LEVELS: &str = " / ";

/// One work as the fields of its row, in the order of [`COLUMNS`].
///
/// `shelf` is the shelves it stands under, outermost first.
#[must_use]
pub fn row(work: &Work, shelf: &[String]) -> [String; 13] {
    let said = |field: &Option<String>| field.clone().unwrap_or_default();
    let version = work.version.as_ref();
    [
        work.slug.clone(),
        work.he_title.clone(),
        work.en_title.clone(),
        said(&work.author),
        said(&work.era),
        said(&work.comp_date),
        shelf.join(BETWEEN_LEVELS),
        work.categories.join(BETWEEN_LEVELS),
        work.source.as_str().to_string(),
        version.map(|v| v.edition.clone()).unwrap_or_default(),
        version
            .and_then(|v| v.provenance.clone())
            .unwrap_or_default(),
        version.and_then(|v| v.license.clone()).unwrap_or_default(),
        work.origin.display().to_string(),
    ]
}

/// The header and one line per work, each ended by a newline.
///
/// Each work comes with the shelves it stands under, outermost first.
/// [`csv::fields`] reads every line back as [`COLUMNS`]`.len()` fields.
#[must_use]
pub fn csv<'a>(works: impl IntoIterator<Item = (&'a Work, Vec<String>)>) -> String {
    let mut out = csv::line(&COLUMNS);
    out.push('\n');
    for (work, shelf) in works {
        out.push_str(&csv::line(&row(work, &shelf)));
        out.push('\n');
    }
    out
}

/// The byte-order mark: what tells a spreadsheet that a `.csv` is UTF-8.
///
/// It belongs to a file and not to the list. A reader that does not expect it
/// sees it as part of the first column's name, which is why [`csv`] has none.
pub const MARK: &str = "\u{feff}";

/// [`csv`] as the contents of a file a spreadsheet opens: [`MARK`], then the
/// same lines.
#[must_use]
pub fn file<'a>(works: impl IntoIterator<Item = (&'a Work, Vec<String>)>) -> String {
    let mut out = String::from(MARK);
    out.push_str(&csv(works));
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn work(json: &str) -> Work {
        serde_json::from_str(json).expect("a catalogue line")
    }

    fn column(name: &str) -> usize {
        COLUMNS.iter().position(|c| *c == name).expect("a column")
    }

    fn on(shelves: &[&str]) -> Vec<String> {
        shelves.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_title_with_a_comma_and_a_quote_in_it_is_still_one_field() {
        let sefer = work(
            r#"{"slug":"mine/notes","he_title":"Notes, \"second\" draft","en_title":"",
                "categories":["Mine","Drafts"],"source":"mine","origin":"/home/me/notes, old.txt"}"#,
        );
        let list = csv([(&sefer, on(&["My own", "Drafts, old"]))]);
        let lines: Vec<&str> = list.lines().collect();
        assert_eq!(lines.len(), 2, "a header and the one sefer");
        assert_eq!(csv::fields(lines[0]), COLUMNS);

        let fields = csv::fields(lines[1]);
        assert_eq!(fields.len(), COLUMNS.len());
        assert_eq!(fields[column("id")], "mine/notes");
        assert_eq!(fields[column("title")], "Notes, \"second\" draft");
        assert_eq!(fields[column("shelf")], "My own / Drafts, old");
        assert_eq!(fields[column("category")], "Mine / Drafts");
        assert_eq!(fields[column("source")], "mine");
        assert_eq!(fields[column("file")], "/home/me/notes, old.txt");
    }

    #[test]
    fn what_the_catalogue_does_not_state_is_blank_and_what_it_states_is_copied() {
        let silent = work(
            r#"{"slug":"a","he_title":"A","en_title":"A","categories":[],
                "source":"otzaria","origin":"a.txt"}"#,
        );
        let stated = work(
            r#"{"slug":"b","he_title":"B","en_title":"B","categories":["Tanakh"],
                "source":"sefaria","origin":"b/merged.json","author":"Someone",
                "era":"RI","comp_date":"1105",
                "version":{"edition":"An edition","provenance":"https://example.org",
                           "license":"CC0"}}"#,
        );

        let blank = row(&silent, &[]);
        for name in [
            "author",
            "era",
            "date",
            "shelf",
            "category",
            "edition",
            "provenance",
            "licence",
        ] {
            assert_eq!(blank[column(name)], "", "{name} was not stated");
        }

        let full = row(&stated, &on(&["Tanakh", "Torah"]));
        assert_eq!(full[column("shelf")], "Tanakh / Torah");
        assert_eq!(full[column("category")], "Tanakh");
        assert_eq!(full[column("author")], "Someone");
        assert_eq!(full[column("era")], "RI");
        assert_eq!(full[column("date")], "1105");
        assert_eq!(full[column("edition")], "An edition");
        assert_eq!(full[column("provenance")], "https://example.org");
        assert_eq!(full[column("licence")], "CC0");
    }

    #[test]
    fn the_file_is_the_list_with_the_mark_in_front_and_the_list_has_none() {
        let sefer = work(
            r#"{"slug":"a","he_title":"A","en_title":"A","categories":[],
                "source":"sefaria","origin":"a.json"}"#,
        );
        let list = csv([(&sefer, on(&["A shelf"]))]);
        let for_a_file = file([(&sefer, on(&["A shelf"]))]);

        assert!(list.starts_with("id,"), "a pipe reads `id` first: {list}");
        assert_eq!(for_a_file.as_bytes()[..3], [0xEF, 0xBB, 0xBF]);
        assert_eq!(for_a_file.strip_prefix(MARK), Some(list.as_str()));
    }

    #[test]
    fn the_rows_are_in_the_order_the_works_were_given() {
        let works: Vec<Work> = ["c", "a", "b"]
            .iter()
            .map(|slug| {
                work(&format!(
                    r#"{{"slug":"{slug}","he_title":"","en_title":"","categories":[],
                        "source":"sefaria","origin":""}}"#
                ))
            })
            .collect();
        let list = csv(works.iter().map(|work| (work, Vec::new())));
        let ids: Vec<String> = list
            .lines()
            .skip(1)
            .map(|line| csv::fields(line)[column("id")].clone())
            .collect();
        assert_eq!(ids, ["c", "a", "b"]);
    }
}
