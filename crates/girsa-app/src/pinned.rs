//! The commentary a reader pinned first for a base sefer (D4).
//!
//! Girsa already lets a reader tick several mefarshim and keeps a shelf's
//! classes (#44). What it did not have is a *preference*: on this masechta,
//! this commentary comes first in the links panel — the one you are learning
//! with. Like every other thing the reader chose, it belongs in the personal
//! layer rather than in the session: it is theirs, the corpus stays read-only,
//! and it survives a finished sefer.
//!
//! The pin affects **order, not inclusion**. A lens that filters the pinned
//! commentary out still does; a link that is gone still is; the only thing the
//! pin does is move that sefer's group to the front of what remains.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::shelf::{Shelf, ShelfError};
use crate::trouble::{refuse, Code};

/// Base sefer → the commentary pinned first for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pinned {
    #[serde(flatten)]
    pub of: BTreeMap<String, String>,
}

/// Where the pins live under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("pinned.json")
}

impl Pinned {
    /// Read yours. A damaged file is moved aside and reported, never written
    /// over, like the arrangement and the kept mefarshim.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let Ok(body) = std::fs::read_to_string(&path) else {
            return (Self::default(), None);
        };
        match serde_json::from_str::<Self>(&body) {
            Ok(pins) => (pins, None),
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
                            "the commentaries you pinned would not read ({e}) — \
                             {where_it_went}, and no sefer has one pinned first"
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

    /// The commentary pinned for a base sefer, if it is still on the shelf.
    #[must_use]
    pub fn at(&self, base: &str) -> Option<&str> {
        self.of.get(base).map(String::as_str)
    }

    /// The pinned commentary for a base sefer, refused for a base this shelf
    /// does not have. A pin naming a commentary that has since left the shelf
    /// is ignored rather than shown as a ghost preference.
    ///
    /// # Errors
    ///
    /// If there is no such base sefer.
    pub fn pinned_of(&self, shelf: &Shelf, base: &str) -> Result<Option<String>, ShelfError> {
        if shelf.work(base).is_none() {
            return Err(ShelfError::NoSuchWork(base.to_string()));
        }
        Ok(self
            .at(base)
            .filter(|work| shelf.work(work).is_some())
            .map(str::to_string))
    }
}

/// Move the pinned item to the front, keeping the order of everything else.
///
/// Stable on purpose: the pin is a preference about **one** sefer, not a new
/// opinion about the order of the rest. When nothing is pinned the list comes
/// back untouched.
#[must_use]
pub fn pinned_first<T>(
    pinned: &Pinned,
    base: &str,
    mut items: Vec<T>,
    is_pinned: impl Fn(&T) -> bool,
) -> Vec<T> {
    if pinned.at(base).is_some() {
        items.sort_by_key(|item| !is_pinned(item));
    }
    items
}

/// Set or clear the commentary pinned first for a base sefer.
///
/// The file is written before memory moves, so a failed write leaves the panel
/// as it was. `work` is a commentary on the shelf and not the base sefer itself.
///
/// # Errors
///
/// If the base or the commentary is not on the shelf, or the personal layer
/// will not take the write.
pub fn set_pin(
    shelf: &Shelf,
    pinned: &mut Pinned,
    personal: &Path,
    base: &str,
    work: Option<&str>,
) -> Result<Option<String>, ShelfError> {
    if shelf.work(base).is_none() {
        return Err(ShelfError::NoSuchWork(base.to_string()));
    }
    if let Some(work) = work {
        if work == base || shelf.work(work).is_none() {
            return Err(ShelfError::Refused(refuse(
                Code::NoSuch,
                format!("{work} is not a commentary on this shelf for {base}"),
            )));
        }
    }
    let mut next = pinned.clone();
    let saved = match work {
        Some(work) => {
            next.of.insert(base.to_string(), work.to_string());
            Some(work.to_string())
        }
        None => {
            next.of.remove(base);
            None
        }
    };
    next.save(personal).map_err(|e| {
        ShelfError::Refused(refuse(
            Code::ReadOnly,
            format!("the pinned commentary could not be written: {e}"),
        ))
    })?;
    *pinned = next;
    Ok(saved)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn a_pinned_commentary_is_kept_in_the_personal_layer_and_can_be_cleared() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-pinned-{}-{}",
            std::process::id(),
            "round-trip"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let base = "bavli/berakhot";
        let work = "bavli/rashi-on-berakhot";
        let mut pinned = Pinned::default();
        assert_eq!(
            pinned
                .pinned_of(&shelf, base)
                .expect("no pin is not a refusal"),
            None
        );
        let kept =
            set_pin(&shelf, &mut pinned, &personal, base, Some(work)).expect("the pin is kept");
        assert_eq!(kept.as_deref(), Some(work));
        assert_eq!(
            pinned.pinned_of(&shelf, base).expect("the pin comes back"),
            Some(work.to_string())
        );

        let (loaded, trouble) = Pinned::load(&personal);
        assert!(trouble.is_none());
        assert_eq!(loaded.at(base), Some(work));

        let cleared =
            set_pin(&shelf, &mut pinned, &personal, base, None).expect("the pin is cleared");
        assert_eq!(cleared, None);
        let (loaded, _) = Pinned::load(&personal);
        assert!(loaded.of.is_empty());
    }

    #[test]
    fn a_pin_refuses_the_base_itself_an_unknown_work_and_an_unknown_base() {
        let personal =
            std::env::temp_dir().join(format!("girsa-pinned-{}-{}", std::process::id(), "refusal"));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let mut pinned = Pinned::default();
        let said = set_pin(
            &shelf,
            &mut pinned,
            &personal,
            "bavli/berakhot",
            Some("bavli/berakhot"),
        )
        .expect_err("pinning the base itself is refused")
        .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSuch));
        let said = set_pin(
            &shelf,
            &mut pinned,
            &personal,
            "bavli/berakhot",
            Some("no/such/commentary"),
        )
        .expect_err("an unknown commentary is refused")
        .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSuch));
        let said = pinned
            .pinned_of(&shelf, "no/such/base")
            .expect_err("an unknown base is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSefer));
        assert!(pinned.of.is_empty());
    }

    #[test]
    fn a_pinned_commentary_that_left_the_shelf_is_ignored_not_shown() {
        let personal =
            std::env::temp_dir().join(format!("girsa-pinned-{}-{}", std::process::id(), "stale"));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let mut pinned = Pinned::default();
        pinned
            .of
            .insert("bavli/berakhot".into(), "no/such/commentary".into());
        assert_eq!(
            pinned
                .pinned_of(&shelf, "bavli/berakhot")
                .expect("the base exists"),
            None
        );
    }

    #[test]
    fn pinned_first_moves_one_sefer_and_leaves_the_rest_in_order() {
        let mut pinned = Pinned::default();
        let rows = vec!["tosafot", "rashi", "ramban", "rashba"];
        assert_eq!(
            pinned_first(&pinned, "bavli/berakhot", rows.clone(), |w| *w == "rashi"),
            rows
        );
        pinned.of.insert("bavli/berakhot".into(), "rashba".into());
        assert_eq!(
            pinned_first(&pinned, "bavli/berakhot", rows.clone(), |w| *w == "rashba"),
            vec!["rashba", "tosafot", "rashi", "ramban"]
        );
        assert_eq!(
            pinned_first(&pinned, "bavli/shabbat", rows.clone(), |w| *w == "rashba"),
            rows
        );
        assert_eq!(
            pinned_first(&pinned, "bavli/berakhot", rows, |_| false),
            vec!["tosafot", "rashi", "ramban", "rashba"]
        );
    }

    #[test]
    fn an_unreadable_pins_file_is_kept_aside_and_said() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-pinned-{}-{}",
            std::process::id(),
            "unreadable"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        std::fs::create_dir_all(&personal).expect("dir");
        std::fs::write(path_in(&personal), "{not json").expect("writes");
        let (loaded, trouble) = Pinned::load(&personal);
        assert!(loaded.of.is_empty());
        let trouble = trouble.expect("the unreadable file is reported");
        assert_eq!(crate::trouble::named(&trouble), Some(Code::Unreadable));
        assert!(personal.join("pinned.json.unreadable").exists());
    }
}
