//! A sefer's own page, and the credits that come with it.
//!
//! The catalogue already carries who wrote a sefer, where its text came from
//! and under what terms (spec.md §13). What was missing was one place a reader
//! can see all of it — A4 — and the same credit said on paper and in an export
//! — A5/I5. Both are generated here from [`Work`]'s record, never typed by hand,
//! so a correction to the catalogue reaches every surface that repeats it.
//!
//! The reader's own note is the one field on the page they may change. It is
//! kept in `personal/book-notes.json`, beside the arrangement and the rest of
//! the personal layer, and written whole the same way: a failed write leaves
//! memory as it was.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use girsa_corpus::work::Work;
use serde::{Deserialize, Serialize};

use crate::shelf::{Open, Shelf, ShelfError};
use crate::trouble::{refuse, Code};
use crate::view::{BookView, CreditRow, ReadingRow};

/// A line of credit, generated from the catalogue record.
///
/// `of` names what the value is (`source`, `edition`, `provenance`, `license`),
/// so the window can label it in the reader's own language. [`Credit::said`] is
/// the same line for a file leaving the application: a printed sheet or a
/// `.docx` has no `say.ts` to ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    pub of: &'static str,
    pub value: String,
}

impl Credit {
    /// Every credit the record supports, in a stable order.
    ///
    /// The source is always there — every work has one. The edition,
    /// provenance and licence are added only where the catalogue actually says
    /// them; an absent field is not an empty credit line.
    #[must_use]
    pub fn lines(work: &Work) -> Vec<Self> {
        let mut out = vec![Self {
            of: "source",
            value: work.source.as_str().to_string(),
        }];
        if let Some(version) = work.version.as_ref() {
            let edition = version.edition.trim();
            if !edition.is_empty() {
                out.push(Self {
                    of: "edition",
                    value: edition.to_string(),
                });
            }
            if let Some(provenance) = version.provenance.as_deref().map(str::trim) {
                if !provenance.is_empty() {
                    out.push(Self {
                        of: "provenance",
                        value: provenance.to_string(),
                    });
                }
            }
            if let Some(license) = version.license.as_deref().map(str::trim) {
                if !license.is_empty() {
                    out.push(Self {
                        of: "license",
                        value: license.to_string(),
                    });
                }
            }
        }
        out
    }

    /// The credit as a line of Hebrew prose for a sheet or an exported file.
    #[must_use]
    pub fn said(&self) -> String {
        match self.of {
            "source" => format!("מקור: {}", self.value),
            "edition" => format!("מהדורה: {}", self.value),
            "provenance" => format!("מקור ההעתק: {}", self.value),
            "license" => format!("רישיון: {}", self.value),
            _ => self.value.clone(),
        }
    }
}

/// The reader's own note about a sefer, by slug.
///
/// Kept apart from [`Work`] because the corpus is read-only: this is the
/// reader's layer, not an edit to the catalogue.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookNotes {
    #[serde(flatten)]
    pub of: BTreeMap<String, String>,
}

/// Where the notes live under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("book-notes.json")
}

impl BookNotes {
    /// Read yours. A file that will not parse is moved aside rather than
    /// overwritten, like the shelf's arrangement and the kept mefarshim.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let Ok(body) = std::fs::read_to_string(&path) else {
            return (Self::default(), None);
        };
        match serde_json::from_str::<Self>(&body) {
            Ok(notes) => (notes, None),
            Err(e) => {
                let aside = path.with_extension("json.unreadable");
                let where_it_went = if std::fs::rename(&path, &aside).is_ok() {
                    format!("it is at {}", aside.display())
                } else {
                    "it could not be moved aside either".to_string()
                };
                (
                    Self::default(),
                    Some(refuse(
                        Code::Unreadable,
                        format!(
                            "the notes you wrote about seforim would not read ({e}) — \
                             {where_it_went}, and none of them are here"
                        ),
                    )),
                )
            }
        }
    }

    /// # Errors
    ///
    /// If the personal layer cannot be written.
    pub fn save(&self, personal: &Path) -> std::io::Result<()> {
        let body = serde_json::to_vec_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        girsa_personal::beside::write(&path_in(personal), body)
    }

    /// The note for a sefer, or the empty note nobody has written yet.
    #[must_use]
    pub fn note(&self, slug: &str) -> &str {
        self.of.get(slug).map_or("", String::as_str)
    }

    /// Put a note down, or remove it when the field is empty.
    pub fn set(&mut self, slug: &str, note: &str) {
        let said = note.trim();
        if said.is_empty() {
            self.of.remove(slug);
        } else {
            self.of.insert(slug.to_string(), said.to_string());
        }
    }
}

/// The page a reader sees for one sefer, built from the catalogue and what the
/// shelf holds about it.
#[must_use]
pub fn book_about(shelf: &Shelf, sefer: &Open, reading: Option<ReadingRow>) -> BookView {
    let work = &sefer.work;
    let slug = sefer.slug();
    let scan = crate::scanning::scan_of(shelf, sefer);
    let version = work.version.as_ref();
    let not_empty = |value: Option<&str>| {
        value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string)
    };
    let shelves = shelf
        .standing()
        .into_iter()
        .find(|(standing, _)| standing.slug == slug)
        .map(|(_, shelves)| shelves)
        .unwrap_or_default();
    BookView {
        work: crate::view::Card::of(work),
        path: work.origin.display().to_string(),
        shelves,
        comp_date: work.comp_date.clone(),
        sections: work.he_sections.clone(),
        edition: not_empty(version.map(|v| v.edition.as_str())),
        provenance: not_empty(version.and_then(|v| v.provenance.as_deref())),
        license: not_empty(version.and_then(|v| v.license.as_deref())),
        segments: sefer.segments.len(),
        pages: crate::scanning::pages_of(sefer),
        fixes: shelf.fixes().in_work(slug).count(),
        marks: shelf.marks().in_work(slug).count(),
        paged: scan.as_ref().is_some_and(girsa_scan::Scan::is_paged),
        scan_of: scan.and_then(|scan| scan.paging().of().map(ToString::to_string)),
        reading,
        note: shelf.book_note(slug).to_string(),
        font: None,
        fonts: Vec::new(),
        look: None,
        proof: None,
        credits: Credit::lines(work)
            .into_iter()
            .map(|credit| CreditRow {
                of: credit.of,
                value: credit.value,
            })
            .collect(),
    }
}

/// Write the reader's note about one sefer down.
///
/// The file is written before memory moves: an edit that will not save is not
/// held in memory either, the same rule as the arrangement.
///
/// # Errors
///
/// If there is no such sefer, or the personal layer will not take the write.
pub fn write_book_note(shelf: &mut Shelf, slug: &str, note: &str) -> Result<(), ShelfError> {
    shelf.set_book_note(slug, note)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use girsa_corpus::work::{Source, Version};

    fn a_work(version: Option<Version>) -> Work {
        Work {
            slug: "mishnah-berurah".into(),
            he_title: "משנה ברורה".into(),
            en_title: "Mishnah Berurah".into(),
            categories: vec!["Halakhah".into()],
            order: Vec::new(),
            source: Source::Sefaria,
            origin: PathBuf::from("/corpus/mishnah-berurah.txt"),
            schema: None,
            he_sections: vec!["סימן".into(), "סעיף".into()],
            author: Some("ישראל מאיר הכהן".into()),
            era: Some("AH".into()),
            comp_date: None,
            version,
            commentary_on: Vec::new(),
        }
    }

    #[test]
    fn book_about_credits_are_generated_from_the_record() {
        let credits = Credit::lines(&a_work(Some(Version {
            edition: "Lemberg, 1893".into(),
            provenance: Some("https://www.sefaria.org/".into()),
            license: Some("Public Domain".into()),
        })));
        assert_eq!(
            credits
                .iter()
                .map(|c| (c.of, c.value.as_str()))
                .collect::<Vec<_>>(),
            [
                ("source", "sefaria"),
                ("edition", "Lemberg, 1893"),
                ("provenance", "https://www.sefaria.org/"),
                ("license", "Public Domain"),
            ]
        );
        assert!(credits[0].said().contains("sefaria"));
        assert!(credits[1].said().contains("Lemberg, 1893"));
        assert!(credits[2].said().contains("https://www.sefaria.org/"));
        assert!(credits[3].said().contains("Public Domain"));
    }

    #[test]
    fn book_about_omits_credits_the_record_does_not_carry() {
        let credits = Credit::lines(&a_work(None));
        assert_eq!(credits.len(), 1);
        assert_eq!(credits[0].of, "source");
        let only_edition = Credit::lines(&a_work(Some(Version {
            edition: "Vilna".into(),
            provenance: None,
            license: Some("  ".into()),
        })));
        assert_eq!(
            only_edition.iter().map(|c| c.of).collect::<Vec<_>>(),
            ["source", "edition"]
        );
    }

    #[test]
    fn book_about_notes_round_trip_and_remove_when_empty() {
        let notes = std::env::temp_dir().join(format!(
            "girsa-book-notes-{}-{}",
            std::process::id(),
            "round-trip"
        ));
        let _ = std::fs::remove_dir_all(&notes);
        let mut kept = BookNotes::default();
        assert_eq!(kept.note("mishnah-berurah"), "");
        kept.set("mishnah-berurah", "  read siman 1  ");
        kept.save(&notes).expect("writes");
        let (loaded, trouble) = BookNotes::load(&notes);
        assert!(trouble.is_none());
        assert_eq!(loaded.note("mishnah-berurah"), "read siman 1");
        let mut loaded = loaded;
        loaded.set("mishnah-berurah", "   ");
        assert_eq!(loaded.note("mishnah-berurah"), "");
        loaded.save(&notes).expect("writes");
        let (loaded, _) = BookNotes::load(&notes);
        assert!(loaded.of.is_empty());
    }

    #[test]
    fn book_about_notes_keep_an_unreadable_file_aside_and_say_so() {
        let notes = std::env::temp_dir().join(format!(
            "girsa-book-notes-{}-{}",
            std::process::id(),
            "unreadable"
        ));
        let _ = std::fs::remove_dir_all(&notes);
        std::fs::create_dir_all(&notes).expect("dir");
        std::fs::write(path_in(&notes), "{not json").expect("writes");
        let (loaded, trouble) = BookNotes::load(&notes);
        assert!(loaded.of.is_empty());
        let trouble = trouble.expect("the unreadable file is reported");
        assert_eq!(crate::trouble::named(&trouble), Some(Code::Unreadable));
        assert!(notes.join("book-notes.json.unreadable").exists());
    }

    #[test]
    fn write_book_note_is_kept_and_refuses_an_unknown_sefer() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-book-notes-{}-{}",
            std::process::id(),
            "shelf"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let mut shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let slug = "bavli/berakhot";
        write_book_note(&mut shelf, slug, "  what to remember  ").expect("the note is kept");
        assert_eq!(shelf.book_note(slug), "what to remember");

        let sefer = shelf.read(slug).expect("the sefer opens");
        let about = book_about(&shelf, &sefer, None);
        assert_eq!(about.note, "what to remember");
        assert_eq!(about.work.slug, slug);
        assert_eq!(about.segments, sefer.segments.len());
        assert!(about.credits.iter().any(|credit| credit.of == "source"));
        assert!(!about.path.is_empty());

        let reopened = Shelf::open(girsa_fixture::shelf().root(), &personal)
            .expect("the shelf reopens with the note");
        assert_eq!(reopened.book_note(slug), "what to remember");

        let said = write_book_note(&mut shelf, "no/such/sefer", "x")
            .expect_err("an unknown sefer is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSefer));
    }
}
