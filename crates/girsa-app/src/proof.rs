//! A reader's proof status for the pages of a scan (I1).
//!
//! A correction layer says what was changed; it does not say which pages a
//! reader has checked or read against the image. This is that separate record,
//! kept in the personal layer because it is the reader's own work:
//! `personal/proof-levels.json`, moved aside and reported when damaged.
//!
//! Levels are the review's three states: absent/none, 1 checked the suspicious
//! words, 2 read the page against the photograph. Level 2 implies level 1.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::shelf::ShelfError;
use crate::trouble::{refuse, Code};
use crate::view::{ProofBook, ProofPage};

/// Sefer slug → page number → level (1 checked, 2 read against the image).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofLevels {
    #[serde(flatten)]
    pub of: BTreeMap<String, BTreeMap<String, u8>>,
}

/// Where proof levels live under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("proof-levels.json")
}

impl ProofLevels {
    /// Read yours. A damaged file is moved aside and reported, never written
    /// over, like the arrangement and the fonts.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let Ok(body) = std::fs::read_to_string(&path) else {
            return (Self::default(), None);
        };
        match serde_json::from_str::<Self>(&body) {
            Ok(levels) => (levels, None),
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
                            "the proof you recorded for scans would not read ({e}) — \
                             {where_it_went}, and every page starts unchecked"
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

    /// One page's level, zero when it has not been marked.
    #[must_use]
    pub fn level(&self, slug: &str, page: u32) -> u8 {
        self.of
            .get(slug)
            .and_then(|pages| pages.get(&page.to_string()))
            .copied()
            .unwrap_or(0)
    }

    /// The book's pages, counted from the stored levels that are still pages of
    /// the book in front of us.
    #[must_use]
    pub fn at(&self, slug: &str) -> Option<&BTreeMap<String, u8>> {
        self.of.get(slug)
    }
}

/// The aggregate for one work, ignoring levels left beyond its current pages.
#[must_use]
pub fn book(levels: Option<&BTreeMap<String, u8>>, pages: usize) -> ProofBook {
    let mut checked = 0usize;
    let mut read = 0usize;
    if let Some(levels) = levels {
        for (page, &level) in levels {
            let Ok(page) = page.parse::<usize>() else {
                continue;
            };
            if page == 0 || page > pages {
                continue;
            }
            if level >= 1 {
                checked += 1;
            }
            if level >= 2 {
                read += 1;
            }
        }
    }
    let percent = checked
        .saturating_mul(100)
        .saturating_add(pages / 2)
        .checked_div(pages)
        .map_or(0, |rounded| u8::try_from(rounded).unwrap_or(100));
    ProofBook {
        pages,
        checked,
        read,
        proofed: checked,
        percent,
    }
}

/// One page's state and the book's aggregate, refusing a page the work does
/// not have and a level that is not one of the three states.
///
/// # Errors
///
/// If the page is outside the work or the level is not 0, 1 or 2.
pub fn page(
    levels: &ProofLevels,
    slug: &str,
    page: u32,
    pages: usize,
) -> Result<ProofPage, ShelfError> {
    if page == 0 || page as usize > pages {
        return Err(ShelfError::Refused(refuse(
            Code::NoPage,
            format!("page {page} is not one of the {pages} pages of {slug}"),
        )));
    }
    Ok(ProofPage {
        page,
        level: levels.level(slug, page),
        book: book(levels.at(slug), pages),
    })
}

/// Set or clear one page's proof level, writing the file before memory moves.
///
/// # Errors
///
/// If the page is outside the work, the level is not 0, 1 or 2, or the personal
/// layer will not take the write.
pub fn set_level(
    levels: &mut ProofLevels,
    personal: &Path,
    slug: &str,
    page: u32,
    level: u8,
    pages: usize,
) -> Result<ProofPage, ShelfError> {
    if page == 0 || page as usize > pages {
        return Err(ShelfError::Refused(refuse(
            Code::NoPage,
            format!("page {page} is not one of the {pages} pages of {slug}"),
        )));
    }
    if level > 2 {
        return Err(ShelfError::Refused(refuse(
            Code::NoSuch,
            format!("there is no proof level {level}"),
        )));
    }
    let mut next = levels.clone();
    if level == 0 {
        if let Some(book) = next.of.get_mut(slug) {
            book.remove(&page.to_string());
            if book.is_empty() {
                next.of.remove(slug);
            }
        }
    } else {
        next.of
            .entry(slug.to_string())
            .or_default()
            .insert(page.to_string(), level);
    }
    next.save(personal).map_err(|e| {
        ShelfError::Refused(refuse(
            Code::ReadOnly,
            format!("the proof status for this scan could not be written: {e}"),
        ))
    })?;
    *levels = next;
    self::page(levels, slug, page, pages)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn proof_levels_round_trip_and_summarise_for_a_book() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-proof-{}-{}",
            std::process::id(),
            "round-trip"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let mut levels = ProofLevels::default();
        let slug = "mine/scan";
        let answer = set_level(&mut levels, &personal, slug, 1, 1, 4).expect("checked");
        assert_eq!(answer.level, 1);
        assert_eq!(answer.book.pages, 4);
        assert_eq!(answer.book.checked, 1);
        assert_eq!(answer.book.read, 0);
        assert_eq!(answer.book.proofed, 1);
        assert_eq!(answer.book.percent, 25);
        set_level(&mut levels, &personal, slug, 2, 2, 4).expect("read");
        let (loaded, trouble) = ProofLevels::load(&personal);
        assert!(trouble.is_none());
        assert_eq!(loaded.level(slug, 1), 1);
        assert_eq!(loaded.level(slug, 2), 2);
        assert_eq!(book(loaded.at(slug), 4).checked, 2);
        assert_eq!(book(loaded.at(slug), 4).read, 1);
        assert_eq!(book(loaded.at(slug), 4).percent, 50);

        let cleared = set_level(&mut levels, &personal, slug, 1, 0, 4).expect("cleared");
        assert_eq!(cleared.level, 0);
        assert_eq!(cleared.book.checked, 1);
        let (loaded, _) = ProofLevels::load(&personal);
        assert_eq!(loaded.level(slug, 1), 0);
        assert_eq!(loaded.level(slug, 2), 2);
        // A level beyond the current page count is not counted.
        assert_eq!(book(loaded.at(slug), 1).checked, 0);
    }

    #[test]
    fn a_page_outside_the_work_or_a_level_outside_the_states_is_refused() {
        let personal =
            std::env::temp_dir().join(format!("girsa-proof-{}-{}", std::process::id(), "refusal"));
        let _ = std::fs::remove_dir_all(&personal);
        let mut levels = ProofLevels::default();
        let said = set_level(&mut levels, &personal, "mine/scan", 0, 1, 3)
            .expect_err("page zero is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoPage));
        let said = set_level(&mut levels, &personal, "mine/scan", 4, 1, 3)
            .expect_err("a page past the end is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoPage));
        let said = set_level(&mut levels, &personal, "mine/scan", 1, 3, 3)
            .expect_err("a fourth proof state is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSuch));
        assert!(levels.of.is_empty());
    }

    #[test]
    fn an_unreadable_proof_file_is_kept_aside_and_said() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-proof-{}-{}",
            std::process::id(),
            "unreadable"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        std::fs::create_dir_all(&personal).expect("dir");
        std::fs::write(path_in(&personal), "{not json").expect("writes");
        let (loaded, trouble) = ProofLevels::load(&personal);
        assert!(loaded.of.is_empty());
        let trouble = trouble.expect("the unreadable file is reported");
        assert_eq!(crate::trouble::named(&trouble), Some(Code::Unreadable));
        assert!(personal.join("proof-levels.json.unreadable").exists());
    }
}
