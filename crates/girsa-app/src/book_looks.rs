//! A paper and width chosen for one sefer (K2).
//!
//! The reading settings choose a paper tone and measure for every pane. A
//! reader who wants one sefer on its own paper, or narrower columns in a
//! particular volume, should not have to change the window back and forth.
//! Like the per-sefer font, this lives in the personal layer:
//! `personal/book-looks.json`, moved aside and reported when damaged.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::shelf::{Shelf, ShelfError};
use crate::trouble::{refuse, Code};

/// The paper tones a sefer may override with. Absent fields use the window's.
pub const PAPERS: [&str; 3] = ["light", "sepia", "night"];

/// One sefer's own paper and width, either of which may be absent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookLook {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_ch: Option<u32>,
}

impl BookLook {
    /// Whether this override says nothing at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paper.is_none() && self.column_ch.is_none()
    }
}

/// Sefer slug → the look chosen for it. An absent sefer uses the window's own
/// `Look`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookLooks {
    #[serde(flatten)]
    pub of: BTreeMap<String, BookLook>,
}

/// Where the per-book looks live under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("book-looks.json")
}

/// The widest measure a sefer may be given. The same bound the window uses for
/// its own measure, so a stored file cannot ask for a column that never ends.
pub const WIDEST_CH: u32 = 200;

impl BookLooks {
    /// Read yours. A damaged file is moved aside and reported, never written
    /// over, like the fonts and the arrangement.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let Ok(body) = std::fs::read_to_string(&path) else {
            return (Self::default(), None);
        };
        match serde_json::from_str::<Self>(&body) {
            Ok(looks) => (looks, None),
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
                            "the looks you chose for seforim would not read ({e}) — \
                             {where_it_went}, and every sefer uses the window's look"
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

    /// The look chosen for a sefer, if it has one of its own.
    #[must_use]
    pub fn at(&self, slug: &str) -> Option<&BookLook> {
        self.of.get(slug)
    }
}

/// Set or clear the paper and width of one sefer.
///
/// An absent or empty paper clears the paper override; an absent, zero or
/// over-wide width is refused when negative-looking, and zero clears the width
/// override. The file is written before memory moves.
///
/// # Errors
///
/// If there is no such sefer, the paper or width is not allowed, or the
/// personal layer will not take the write.
pub fn set_look(
    shelf: &Shelf,
    looks: &mut BookLooks,
    personal: &Path,
    slug: &str,
    paper: Option<&str>,
    column_ch: Option<u32>,
) -> Result<Option<BookLook>, ShelfError> {
    if shelf.work(slug).is_none() {
        return Err(ShelfError::NoSuchWork(slug.to_string()));
    }
    let chosen_paper = paper
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase);
    if let Some(value) = &chosen_paper {
        if !PAPERS.contains(&value.as_str()) {
            return Err(ShelfError::Refused(refuse(
                Code::NoSuch,
                format!("there is no paper called {value}"),
            )));
        }
    }
    let chosen_width = match column_ch {
        None | Some(0) => None,
        Some(ch) if ch <= WIDEST_CH => Some(ch),
        Some(ch) => {
            return Err(ShelfError::Refused(refuse(
                Code::NoSuch,
                format!("a column of {ch} characters is wider than {WIDEST_CH}"),
            )));
        }
    };
    let look = BookLook {
        paper: chosen_paper,
        column_ch: chosen_width,
    };
    let mut next = looks.clone();
    if look.is_empty() {
        next.of.remove(slug);
    } else {
        next.of.insert(slug.to_string(), look.clone());
    }
    next.save(personal).map_err(|e| {
        ShelfError::Refused(refuse(
            Code::ReadOnly,
            format!("the look for this sefer could not be written: {e}"),
        ))
    })?;
    *looks = next;
    Ok((!look.is_empty()).then_some(look))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn a_look_for_one_sefer_is_kept_and_cleared_field_by_field() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-book-looks-{}-{}",
            std::process::id(),
            "round-trip"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let slug = "bavli/berakhot";
        let mut looks = BookLooks::default();
        assert_eq!(looks.at(slug), None);
        let kept = set_look(
            &shelf,
            &mut looks,
            &personal,
            slug,
            Some(" Sepia "),
            Some(44),
        )
        .expect("the look is kept")
        .expect("it is not empty");
        assert_eq!(kept.paper.as_deref(), Some("sepia"));
        assert_eq!(kept.column_ch, Some(44));
        let (loaded, trouble) = BookLooks::load(&personal);
        assert!(trouble.is_none());
        assert_eq!(loaded.at(slug), Some(&kept));

        let kept = set_look(&shelf, &mut looks, &personal, slug, None, Some(44))
            .expect("paper clears")
            .expect("the width remains");
        assert_eq!(kept.paper, None);
        assert_eq!(kept.column_ch, Some(44));

        let cleared = set_look(&shelf, &mut looks, &personal, slug, None, Some(0))
            .expect("an empty width clears it");
        assert_eq!(cleared, None);
        assert_eq!(looks.at(slug), None);
        let (loaded, _) = BookLooks::load(&personal);
        assert!(loaded.of.is_empty());
    }

    #[test]
    fn an_unknown_sefer_or_paper_or_too_wide_is_refused() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-book-looks-{}-{}",
            std::process::id(),
            "refusal"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let mut looks = BookLooks::default();
        let said = set_look(
            &shelf,
            &mut looks,
            &personal,
            "no/such/sefer",
            Some("sepia"),
            None,
        )
        .expect_err("an unknown sefer is refused")
        .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSefer));
        let said = set_look(
            &shelf,
            &mut looks,
            &personal,
            "bavli/berakhot",
            Some("paper"),
            None,
        )
        .expect_err("an unknown paper is refused")
        .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSuch));
        let said = set_look(
            &shelf,
            &mut looks,
            &personal,
            "bavli/berakhot",
            None,
            Some(201),
        )
        .expect_err("an over-wide column is refused")
        .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSuch));
        assert!(looks.of.is_empty());
    }

    #[test]
    fn an_unreadable_looks_file_is_kept_aside_and_said() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-book-looks-{}-{}",
            std::process::id(),
            "unreadable"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        std::fs::create_dir_all(&personal).expect("dir");
        std::fs::write(path_in(&personal), "{not json").expect("writes");
        let (loaded, trouble) = BookLooks::load(&personal);
        assert!(loaded.of.is_empty());
        let trouble = trouble.expect("the unreadable file is reported");
        assert_eq!(crate::trouble::named(&trouble), Some(Code::Unreadable));
        assert!(personal.join("book-looks.json.unreadable").exists());
    }
}
