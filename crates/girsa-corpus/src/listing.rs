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
//! [`COLUMNS`]. Every value is the catalogue's own. A work that states no
//! author, edition or licence has an **empty field** there: a blank is something
//! a reader can act on, and a licence filled in by this module would be a claim
//! nobody made (spec.md §13).
//!
//! `file` is where the text was read from, as the catalogue recorded it, so two
//! rows that look like one sefer can be told apart by where each came from.

use crate::csv;
use crate::work::Work;

/// The header, in the order [`row`] fills it.
pub const COLUMNS: [&str; 12] = [
    "id",
    "title",
    "english_title",
    "author",
    "era",
    "date",
    "category",
    "source",
    "edition",
    "provenance",
    "licence",
    "file",
];

/// What stands between the levels of a category path in one field.
const BETWEEN_CATEGORIES: &str = " / ";

/// One work as the fields of its row, in the order of [`COLUMNS`].
#[must_use]
pub fn row(work: &Work) -> [String; 12] {
    let said = |field: &Option<String>| field.clone().unwrap_or_default();
    let version = work.version.as_ref();
    [
        work.slug.clone(),
        work.he_title.clone(),
        work.en_title.clone(),
        said(&work.author),
        said(&work.era),
        said(&work.comp_date),
        work.categories.join(BETWEEN_CATEGORIES),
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
/// [`csv::fields`] reads every line back as [`COLUMNS`]`.len()` fields.
#[must_use]
pub fn csv<'a>(works: impl IntoIterator<Item = &'a Work>) -> String {
    let mut out = csv::line(&COLUMNS);
    out.push('\n');
    for work in works {
        out.push_str(&csv::line(&row(work)));
        out.push('\n');
    }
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

    #[test]
    fn a_title_with_a_comma_and_a_quote_in_it_is_still_one_field() {
        let sefer = work(
            r#"{"slug":"mine/notes","he_title":"Notes, \"second\" draft","en_title":"",
                "categories":["Mine","Drafts"],"source":"mine","origin":"/home/me/notes, old.txt"}"#,
        );
        let list = csv(std::iter::once(&sefer));
        let lines: Vec<&str> = list.lines().collect();
        assert_eq!(lines.len(), 2, "a header and the one sefer");
        assert_eq!(csv::fields(lines[0]), COLUMNS);

        let fields = csv::fields(lines[1]);
        assert_eq!(fields.len(), COLUMNS.len());
        assert_eq!(fields[column("id")], "mine/notes");
        assert_eq!(fields[column("title")], "Notes, \"second\" draft");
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

        let blank = row(&silent);
        for name in [
            "author",
            "era",
            "date",
            "category",
            "edition",
            "provenance",
            "licence",
        ] {
            assert_eq!(blank[column(name)], "", "{name} was not stated");
        }

        let full = row(&stated);
        assert_eq!(full[column("author")], "Someone");
        assert_eq!(full[column("era")], "RI");
        assert_eq!(full[column("date")], "1105");
        assert_eq!(full[column("edition")], "An edition");
        assert_eq!(full[column("provenance")], "https://example.org");
        assert_eq!(full[column("licence")], "CC0");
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
        let list = csv(&works);
        let ids: Vec<String> = list
            .lines()
            .skip(1)
            .map(|line| csv::fields(line)[column("id")].clone())
            .collect();
        assert_eq!(ids, ["c", "a", "b"]);
    }
}
