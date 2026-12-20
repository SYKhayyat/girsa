//! Where a sefer opens when the reader has said so (C12).
//!
//! The session already remembers where every sefer was left ([`crate::session::Session::positions`]),
//! and that is the right default: it follows the reader. A *declared* start
//! page is a different thing — a Gemara being learned opens at today's daf even
//! after the reader scrolled ahead to look something up, and it survives
//! finishing the sefer. So it lives in the personal layer, beside the
//! arrangement and the kept mefarshim, not in the session.
//!
//! A sefer with no entry here uses the last position, which keeps the old
//! behaviour the default rather than an option the reader has to find.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use girsa_corpus::segment::SegmentId;
use serde::{Deserialize, Serialize};

use crate::shelf::{Shelf, ShelfError};
use crate::trouble::{refuse, Code};

/// Sefer → the segment it is declared to open at.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Starts {
    #[serde(flatten)]
    pub of: BTreeMap<String, SegmentId>,
}

/// Where they live under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("starts.json")
}

impl Starts {
    /// Read yours. A file that will not parse is moved aside rather than
    /// overwritten, like the shelf's arrangement and the kept mefarshim.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let Ok(body) = std::fs::read_to_string(&path) else {
            return (Self::default(), None);
        };
        match serde_json::from_str::<Self>(&body) {
            Ok(starts) => (starts, None),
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
                            "the start pages you set for seforim would not read ({e}) — \
                             {where_it_went}, and every sefer opens where it was left"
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

    /// The declared start page for a sefer, if it has one.
    #[must_use]
    pub fn at(&self, slug: &str) -> Option<&SegmentId> {
        self.of.get(slug)
    }
}

/// Set or clear a sefer's declared start page.
///
/// The file is written before memory moves: an edit that will not save is not
/// held in memory either, the same rule as the arrangement and the book note.
///
/// # Errors
///
/// If there is no such sefer, the place is not in it, or the personal layer
/// will not take the write.
pub fn set_start(
    shelf: &Shelf,
    starts: &mut Starts,
    personal: &Path,
    slug: &str,
    at: Option<SegmentId>,
) -> Result<Option<SegmentId>, ShelfError> {
    if shelf.work(slug).is_none() {
        return Err(ShelfError::NoSuchWork(slug.to_string()));
    }
    if let Some(place) = &at {
        if place.work() != slug {
            return Err(ShelfError::Refused(refuse(
                Code::NoSuch,
                format!("{place} is not in {slug}"),
            )));
        }
    }
    let mut next = starts.clone();
    let saved = match &at {
        Some(place) => {
            next.of.insert(slug.to_string(), place.clone());
            Some(place.clone())
        }
        None => {
            next.of.remove(slug);
            None
        }
    };
    next.save(personal).map_err(|e| {
        ShelfError::Refused(refuse(
            Code::ReadOnly,
            format!("the start page could not be written: {e}"),
        ))
    })?;
    *starts = next;
    Ok(saved)
}

/// The declared start page for a sefer, or `None` when it opens at the last
/// position. Refuses a sefer the shelf does not have.
///
/// # Errors
///
/// If there is no such sefer.
pub fn start_of(
    starts: &Starts,
    shelf: &Shelf,
    slug: &str,
) -> Result<Option<SegmentId>, ShelfError> {
    if shelf.work(slug).is_none() {
        return Err(ShelfError::NoSuchWork(slug.to_string()));
    }
    Ok(starts.at(slug).cloned())
}

/// The place a sefer should open at: its declared start if it has one, and
/// otherwise wherever the session last left it.
#[must_use]
pub fn opening_at(starts: &Starts, last: Option<SegmentId>, slug: &str) -> Option<SegmentId> {
    starts.at(slug).cloned().or(last)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn id(work: &str, n: u32) -> SegmentId {
        SegmentId::new(
            work,
            vec![n.to_string()],
            girsa_corpus::segment::Ordinal::root(n),
        )
    }

    #[test]
    fn a_start_page_is_kept_in_the_personal_layer_and_can_be_cleared() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-starts-{}-{}",
            std::process::id(),
            "round-trip"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let mut starts = Starts::default();
        let place = id("bavli/berakhot", 7);
        let kept = set_start(
            &shelf,
            &mut starts,
            &personal,
            "bavli/berakhot",
            Some(place.clone()),
        )
        .expect("the start page is kept");
        assert_eq!(kept.as_ref(), Some(&place));
        assert_eq!(starts.at("bavli/berakhot"), Some(&place));
        assert_eq!(
            start_of(&starts, &shelf, "bavli/berakhot").expect("the declared start"),
            Some(place.clone())
        );

        let (loaded, trouble) = Starts::load(&personal);
        assert!(trouble.is_none());
        assert_eq!(loaded.at("bavli/berakhot"), Some(&place));

        let cleared = set_start(&shelf, &mut starts, &personal, "bavli/berakhot", None)
            .expect("the start page is cleared");
        assert!(cleared.is_none());
        assert!(starts.at("bavli/berakhot").is_none());
        let (loaded, _) = Starts::load(&personal);
        assert!(loaded.of.is_empty());
    }

    #[test]
    fn a_start_page_refuses_another_sefers_place_and_an_unknown_sefer() {
        let personal =
            std::env::temp_dir().join(format!("girsa-starts-{}-{}", std::process::id(), "refusal"));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let mut starts = Starts::default();
        let foreign = id("bavli/shabbat", 2);
        let said = set_start(
            &shelf,
            &mut starts,
            &personal,
            "bavli/berakhot",
            Some(foreign),
        )
        .expect_err("another sefer's place is refused")
        .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSuch));
        let said = set_start(&shelf, &mut starts, &personal, "no/such/sefer", None)
            .expect_err("an unknown sefer is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSefer));
        let said = start_of(&starts, &shelf, "no/such/sefer")
            .expect_err("an unknown sefer has no start page")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSefer));
        assert!(starts.of.is_empty());
    }

    #[test]
    fn an_unreadable_starts_file_is_kept_aside_and_said() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-starts-{}-{}",
            std::process::id(),
            "unreadable"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        std::fs::create_dir_all(&personal).expect("dir");
        std::fs::write(path_in(&personal), "{not json").expect("writes");
        let (loaded, trouble) = Starts::load(&personal);
        assert!(loaded.of.is_empty());
        let trouble = trouble.expect("the unreadable file is reported");
        assert_eq!(crate::trouble::named(&trouble), Some(Code::Unreadable));
        assert!(personal.join("starts.json.unreadable").exists());
    }

    #[test]
    fn opening_at_prefers_the_declared_page_over_the_last_position() {
        let mut starts = Starts::default();
        let last = id("bavli/berakhot", 2);
        let declared = id("bavli/berakhot", 9);
        assert_eq!(
            opening_at(&starts, Some(last.clone()), "bavli/berakhot"),
            Some(last.clone())
        );
        starts.of.insert("bavli/berakhot".into(), declared.clone());
        assert_eq!(
            opening_at(&starts, Some(last), "bavli/berakhot"),
            Some(declared)
        );
    }
}
