//! A font chosen for one sefer (C3).
//!
//! The reading settings already choose a Hebrew family for the whole window.
//! A reader who wants Rashi script on a commentary and a different face on the
//! base sefer should not have to change the window back and forth. Like every
//! other choice about the reader's own reading, this lives in the personal
//! layer: `personal/book-fonts.json`, moved aside and reported when damaged.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::shelf::{Shelf, ShelfError};
use crate::trouble::{refuse, Code};

/// Sefer slug → the Hebrew font chosen for it. An absent sefer uses the
/// window's own `Look::hebrew_font`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookFonts {
    #[serde(flatten)]
    pub of: BTreeMap<String, String>,
}

/// Where the per-book fonts live under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("book-fonts.json")
}

impl BookFonts {
    /// Read yours. A damaged file is moved aside and reported, never written
    /// over, like the arrangement and the pins.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let Ok(body) = std::fs::read_to_string(&path) else {
            return (Self::default(), None);
        };
        match serde_json::from_str::<Self>(&body) {
            Ok(fonts) => (fonts, None),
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
                            "the fonts you chose for seforim would not read ({e}) — \
                             {where_it_went}, and every sefer uses the window's font"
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

    /// The font chosen for a sefer, if it has one of its own.
    #[must_use]
    pub fn at(&self, slug: &str) -> Option<&str> {
        self.of.get(slug).map(String::as_str)
    }
}

/// Set or clear the font of one sefer.
///
/// Empty or whitespace-only text clears the choice and returns the sefer to
/// the window's font. The file is written before memory moves.
///
/// # Errors
///
/// If there is no such sefer, or the personal layer will not take the write.
pub fn set_font(
    shelf: &Shelf,
    fonts: &mut BookFonts,
    personal: &Path,
    slug: &str,
    font: Option<&str>,
) -> Result<Option<String>, ShelfError> {
    if shelf.work(slug).is_none() {
        return Err(ShelfError::NoSuchWork(slug.to_string()));
    }
    let chosen = font
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string);
    let mut next = fonts.clone();
    match &chosen {
        Some(value) => {
            next.of.insert(slug.to_string(), value.clone());
        }
        None => {
            next.of.remove(slug);
        }
    }
    next.save(personal).map_err(|e| {
        ShelfError::Refused(refuse(
            Code::ReadOnly,
            format!("the font for this sefer could not be written: {e}"),
        ))
    })?;
    *fonts = next;
    Ok(chosen)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn a_font_for_one_sefer_is_kept_in_the_personal_layer_and_can_be_cleared() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-book-fonts-{}-{}",
            std::process::id(),
            "round-trip"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let slug = "bavli/berakhot";
        let mut fonts = BookFonts::default();
        assert_eq!(fonts.at(slug), None);
        let kept = set_font(
            &shelf,
            &mut fonts,
            &personal,
            slug,
            Some("  Frank Ruehl CLM "),
        )
        .expect("the font is kept");
        assert_eq!(kept.as_deref(), Some("Frank Ruehl CLM"));
        assert_eq!(fonts.at(slug), Some("Frank Ruehl CLM"));
        let (loaded, trouble) = BookFonts::load(&personal);
        assert!(trouble.is_none());
        assert_eq!(loaded.at(slug), Some("Frank Ruehl CLM"));

        let cleared = set_font(&shelf, &mut fonts, &personal, slug, Some("   "))
            .expect("an empty choice clears it");
        assert_eq!(cleared, None);
        assert_eq!(fonts.at(slug), None);
        let (loaded, _) = BookFonts::load(&personal);
        assert!(loaded.of.is_empty());
    }

    #[test]
    fn a_font_for_an_unknown_sefer_is_refused() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-book-fonts-{}-{}",
            std::process::id(),
            "refusal"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let mut fonts = BookFonts::default();
        let said = set_font(
            &shelf,
            &mut fonts,
            &personal,
            "no/such/sefer",
            Some("David CLM"),
        )
        .expect_err("an unknown sefer is refused")
        .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSefer));
        assert!(fonts.of.is_empty());
    }

    #[test]
    fn an_unreadable_fonts_file_is_kept_aside_and_said() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-book-fonts-{}-{}",
            std::process::id(),
            "unreadable"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        std::fs::create_dir_all(&personal).expect("dir");
        std::fs::write(path_in(&personal), "{not json").expect("writes");
        let (loaded, trouble) = BookFonts::load(&personal);
        assert!(loaded.of.is_empty());
        let trouble = trouble.expect("the unreadable file is reported");
        assert_eq!(crate::trouble::named(&trouble), Some(Code::Unreadable));
        assert!(personal.join("book-fonts.json.unreadable").exists());
    }
}
