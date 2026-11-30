//! One base text, and the commentators you read it with — kept for a shelf.
//!
//! Issue #44. Girsa already puts a commentary in a column and keeps it in step
//! with the text ([`crate::beside`]), and already lets a reader open several at
//! once. What it could not do is **remember**: the columns were chosen on one
//! sefer, so a reader who reads Gemara with Rashi and Tosfos built that
//! arrangement again on every masechta, thirty-seven times, out of a list of
//! forty.
//!
//! The issue calls the result *the Gedolah desk*. **Desk** already means
//! something here — `Session::desks`, the arrangements a reader names — so this
//! tree calls it a gedolah, after the Mikraos Gedolos: a text with its
//! mefarshim round it.
//!
//! # A class, not a sefer
//!
//! `Rashi on Berakhot` is a sefer. *Rashi* is what the reader chose, and on
//! Shabbos it is a different sefer and on Nedarim there is none. So what is
//! kept is the **commentator** — [`girsa_corpus::commentator::key_of`], the same
//! normalized author the register groups people by — and on each base text he is
//! looked up among the seforim the corpus places **on** it
//! ([`crate::shelf::Related::On`]). Nothing is matched on a title: `Rashi on
//! Berakhot` would attach itself to the Yerushalmi's masechta of the same name,
//! which is the guess `Work::commentary_on` was written to stop.
//!
//! A commentary the catalogue carries with no author is therefore **not a
//! class**. It can be opened beside a sefer like anything else; it cannot be
//! kept for a shelf, because there is nothing to find it by on the next sefer
//! except its title. [`Keeping::unnamed`] says which those were, rather than
//! dropping them quietly.
//!
//! # Kept for a shelf
//!
//! The issue says *per corpus* — one set for Shas, another for Tanach. This
//! tree already has a word for that and it is a **shelf**: the reader's own
//! arrangement of the bookcase, keyed so that moving or renaming a shelf does
//! not break what names it ([`crate::arrangement`]). So classes are kept under
//! a shelf key and apply to every sefer beneath it, and where two shelves on
//! the way up both have some, the **nearest** wins — `סדר נשים` may differ from
//! the rest of `בבלי` without a second mechanism. Which shelf is the reader's
//! to say; nothing here decides that Tanach is one corpus and Halacha is three.
//!
//! # What is in your layer and what is in the session
//!
//! [`Profiles`] is `personal/mefarshim.json`: a thing the reader made, with no
//! copy upstream. *Which tabs were opened that way* is the session's, with the rest of the
//! workspace ([`crate::workspace::Gedolah`]) — and a gedolah keeps its own copy of the
//! classes it was opened with, for the reason written there.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use girsa_corpus::commentator::{en_stem, key_of};
use girsa_corpus::work::Work;
use serde::{Deserialize, Serialize};

use crate::shelf::{Related, Shelf};
use crate::taxonomy::shelf_key_of;
use crate::trouble::{refuse, Code};
use girsa_corpus::segment::SegmentId;

use crate::workspace::{Class, PaneId, Standing, Tab, Workspace};

/// One commentator kept for a shelf.
///
/// The key is what he is found by. The names are what he was called on the
/// sefer he was kept from, written down because a shelf's classes are shown on
/// seforim where he has nothing — and there the catalogue has no work to read
/// a name off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub class: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en_name: Option<String>,
}

/// The classes you keep, by the shelf you keep them for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profiles {
    /// Shelf key → the commentators, in the order their columns stand.
    #[serde(flatten)]
    pub of: BTreeMap<String, Vec<Kept>>,
}

/// Where they live under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("mefarshim.json")
}

/// How far up a shelf is looked for. A bookcase is four or five deep; this is
/// only what stops a hand-edited arrangement with a loop in it from being
/// walked for ever.
const DEEPEST: usize = 32;

impl Profiles {
    /// Read yours.
    ///
    /// A file that will not parse is **moved aside rather than overwritten**,
    /// the same as the shelf's arrangement and for the same reason: the next
    /// thing the reader keeps would otherwise be written over every shelf they
    /// had already set up.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let Ok(body) = std::fs::read_to_string(&path) else {
            return (Self::default(), None);
        };
        match serde_json::from_str::<Self>(&body) {
            Ok(profiles) => (profiles, None),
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
                            "the mefarshim you keep for your shelves would not read ({e}) — \
                             {where_it_went}, and no shelf has any kept"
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

    /// Keep these for a shelf, in place of whatever it had.
    ///
    /// Keeping **nothing** is forgetting: a shelf with an empty list would be
    /// the nearest shelf with an answer, and its answer would be *open no
    /// columns* — which is not what a reader who shut every column and pressed
    /// keep was asking for on every sefer beneath it. That is [`Self::forget`].
    pub fn keep(&mut self, shelf: &str, classes: Vec<Kept>) {
        if classes.is_empty() {
            self.of.remove(shelf);
        } else {
            self.of.insert(shelf.to_string(), classes);
        }
    }

    /// Stop keeping anything for a shelf. Answers whether there was anything.
    pub fn forget(&mut self, shelf: &str) -> bool {
        self.of.remove(shelf).is_some()
    }

    /// The classes that apply on a sefer whose shelves, nearest first, are
    /// `above`: those of the first shelf that has any.
    #[must_use]
    pub fn nearest<'a>(&'a self, above: &'a [String]) -> Option<(&'a str, &'a [Kept])> {
        above
            .iter()
            .find_map(|key| self.of.get(key).map(|kept| (key.as_str(), kept.as_slice())))
    }
}

/// The shelves a sefer stands on, nearest first: its own, then each one that
/// shelf hangs under, to the top.
///
/// Through [`shelf_key_of`] and the reader's arrangement, so a sefer they moved
/// is under the shelf they moved it to and a shelf they moved brings its seforim
/// with it — the same answer the bookcase gives.
#[must_use]
pub fn shelves_above(shelf: &Shelf, slug: &str) -> Vec<String> {
    let Some(work) = shelf.work(slug) else {
        return Vec::new();
    };
    let arrangement = shelf.arrangement();
    let mut out = vec![shelf_key_of(work, arrangement, shelf.shipped())];
    while out.len() < DEEPEST {
        let Some(up) = out.last().and_then(|key| arrangement.parent_of(key)) else {
            break;
        };
        if out.contains(&up) {
            break;
        }
        out.push(up);
    }
    out
}

/// The seforim the corpus places **on** this one, in the order they are printed
/// in — the mefarshim a column can be opened for.
///
/// [`Shelf::companions`] is the one answer to *which seforim relate*; this
/// keeps the ones that are commentaries on the sefer and leaves the sefer it
/// is itself a commentary on, the ones that keep its order, and the ones that
/// only share links.
#[must_use]
pub fn standing_on<'a>(shelf: &'a Shelf, base: &str) -> Vec<&'a Work> {
    let mut on: Vec<&Work> = shelf
        .companions(base)
        .iter()
        .filter(|companion| companion.stands == Some(Related::On))
        .filter_map(|companion| shelf.work(&companion.slug))
        .collect();
    on.sort_by(|a, b| Work::by_order(a, b));
    on
}

/// What a sefer opens with: the shelf whose classes apply, and each class with
/// the seforim it has here.
///
/// `None` where no shelf above this sefer has anything kept — and where one
/// does and **none** of its classes has a sefer here. The second is a sefer
/// like `Rashi on Berakhot` itself, which stands under `בבלי` with the Gemara:
/// a gedolah of three empty lanes round a commentary is not what was kept, and it
/// would be drawn on every mefaresh a reader opened in a tab of its own.
///
/// A class with nothing here is otherwise **in** the answer, with no works. The
/// reader chose the Ran for Shas; on Shabbos that is said, not left out.
#[must_use]
pub fn seating(shelf: &Shelf, profiles: &Profiles, slug: &str) -> Option<(String, Vec<Class>)> {
    let above = shelves_above(shelf, slug);
    let (key, kept) = profiles.nearest(&above)?;
    let classes = on_this_sefer(shelf, kept, slug);
    classes
        .iter()
        .any(|class| !class.works.is_empty())
        .then(|| (key.to_string(), classes))
}

/// Each kept commentator with the seforim he has on one base text.
fn on_this_sefer(shelf: &Shelf, kept: &[Kept], slug: &str) -> Vec<Class> {
    let on = standing_on(shelf, slug);
    kept.iter()
        .map(|kept| Class {
            key: kept.class.clone(),
            name: kept.name.clone(),
            en_name: kept.en_name.clone(),
            works: on
                .iter()
                .filter(|work| key_of(work).as_deref() == Some(kept.class.as_str()))
                .map(|work| work.slug.clone())
                .collect(),
        })
        .collect()
}

/// Open a sefer, with the mefarshim kept for its shelf where it opened in a
/// tab of its own.
///
/// **Only where a tab was made.** *Open Berakhos* while Berakhos is open means
/// go to it ([`Workspace::open`]), and a reader who shut Rashi there an hour
/// ago did not ask for him back by clicking the shelf. `again` is the other
/// verb — a second view in a new tab — and a new tab opens as one.
///
/// Here and not in the shell, because *when does a sefer open with columns* is
/// a decision, and the shell does not make those. `shelf` is `None` in a
/// window that has no corpus: a sefer still opens, into the pane that says so.
pub fn open(
    workspace: &mut Workspace,
    shelf: Option<&Shelf>,
    profiles: &Profiles,
    slug: &str,
    at: Option<SegmentId>,
    again: bool,
) -> PaneId {
    let before = workspace.tabs.len();
    let pane = if again {
        workspace.open_again(slug, at)
    } else {
        workspace.open(slug, at)
    };
    if workspace.tabs.len() > before {
        if let Some((key, classes)) = shelf.and_then(|shelf| seating(shelf, profiles, slug)) {
            workspace.seat(pane, &key, classes);
        }
    }
    pane
}

/// Keep the columns of the tab being read for one of the shelves its base
/// stands on, write that down, and make the tab a gedolah of what was kept.
///
/// # Errors
///
/// A refusal with a code, and nothing changed:
///
/// - `nothing-to-keep` where the tab has no base with a mefaresh beside it, or
///   every mefaresh beside it is one the catalogue names no author for;
/// - `no-such` where `key` is not a shelf this sefer stands on. The window
///   offers only those, so this is a click on a strip that has gone stale —
///   and keeping Rashi for Tanach because of a click made on a Gemara is not a
///   thing to do on a guess;
/// - `read-only` where your layer would not take the write. The file is
///   written **before** anything in memory moves, so a window that could not
///   keep them does not go on behaving until it is closed as though it had.
pub fn keep(
    workspace: &mut Workspace,
    shelf: &Shelf,
    profiles: &mut Profiles,
    key: &str,
) -> Result<Keeping, String> {
    let nothing = || {
        refuse(
            Code::NothingToKeep,
            "no mefaresh the catalogue names an author for is open beside a sefer here",
        )
    };
    let tab = workspace.active_tab().ok_or_else(nothing)?;
    let base = tab.base().ok_or_else(nothing)?;
    let base_slug = tab.pane(base).ok_or_else(nothing)?.slug.clone();
    if !shelves_above(shelf, &base_slug)
        .iter()
        .any(|above| above == key)
    {
        return Err(refuse(
            Code::NoSuch,
            format!("{base_slug} does not stand on the shelf {key}"),
        ));
    }
    let keeping = keeping(tab, shelf);
    if keeping.kept.is_empty() {
        return Err(nothing());
    }
    let mut next = profiles.clone();
    next.keep(key, keeping.kept.clone());
    next.save(shelf.personal())
        .map_err(|e| refuse(Code::ReadOnly, e))?;
    *profiles = next;
    let classes = on_this_sefer(shelf, &keeping.kept, &base_slug);
    workspace.adopt(base, key, classes);
    Ok(keeping)
}

/// Stop keeping anything for a shelf. Tabs that were opened from it keep
/// their columns and stop being gedolahs of it. Answers whether there was
/// anything kept.
///
/// # Errors
///
/// `read-only` where your layer would not take the write, with nothing
/// forgotten.
pub fn forget(
    workspace: &mut Workspace,
    personal: &Path,
    profiles: &mut Profiles,
    key: &str,
) -> Result<bool, String> {
    let mut next = profiles.clone();
    let had = next.forget(key);
    if had {
        next.save(personal).map_err(|e| refuse(Code::ReadOnly, e))?;
        *profiles = next;
    }
    workspace.unseat(key);
    Ok(had)
}

/// One column beside a base text that is a mefaresh on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub slug: String,
    /// Whose it is, where the catalogue names him.
    pub class: Option<String>,
}

/// The columns of a tab that are mefarshim on its base, in the order they
/// stand.
///
/// Not *the panes that follow it*: a reader who gave Rashi his own scroll has
/// not stopped reading with Rashi, and a sefer that follows the base because
/// it keeps the same order — the Shulchan Arukh under the Tur — is not a
/// commentator to keep for a shelf.
#[must_use]
pub fn columns(tab: &Tab, shelf: &Shelf) -> Vec<Column> {
    let Some(base) = tab.base() else {
        return Vec::new();
    };
    let Some(base_slug) = tab.pane(base).map(|pane| pane.slug.as_str()) else {
        return Vec::new();
    };
    let on = standing_on(shelf, base_slug);
    let mut out: Vec<Column> = Vec::new();
    for pane in tab.beside(base) {
        let Some(work) = on.iter().find(|work| work.slug == pane.slug) else {
            continue;
        };
        if out.iter().any(|column| column.slug == pane.slug) {
            continue;
        }
        out.push(Column {
            slug: pane.slug.clone(),
            class: key_of(work),
        });
    }
    out
}

/// What keeping a tab's columns would keep.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keeping {
    pub kept: Vec<Kept>,
    /// Columns that are mefarshim here and that the catalogue carries with no
    /// author, by slug. They stay open; they are not kept, and the window says
    /// so.
    pub unnamed: Vec<String>,
}

/// The classes a tab's columns come to.
///
/// # A gedolah is kept differently from a row of columns
///
/// From a tab that is not a gedolah, this is the commentators of its columns, in
/// the order they stand.
///
/// From a gedolah it cannot be only that. A reader who kept Rashi, Tosfos and the
/// Ran for Shas and is standing on Shabbos — where there is no Ran — has two
/// columns open, and keeping *what is open* would take the Ran off every
/// masechta because of the one he is not on. So the gedolah's own classes are the
/// starting point: one that has **nothing here** stays, because the reader
/// could not have shut it; one whose column the reader **shut** goes, because
/// that is what shutting it and pressing keep means; and a commentator opened
/// since is added at the end, where his column stands.
#[must_use]
pub fn keeping(tab: &Tab, shelf: &Shelf) -> Keeping {
    let open = columns(tab, shelf);
    let mut out = Keeping::default();
    if let Some(gedolah) = &tab.gedolah {
        for class in &gedolah.classes {
            if tab.standing(class) != Standing::Shut {
                out.kept.push(Kept {
                    class: class.key.clone(),
                    name: class.name.clone(),
                    en_name: class.en_name.clone(),
                });
            }
        }
    }
    for column in open {
        let Some(class) = column.class else {
            out.unnamed.push(column.slug);
            continue;
        };
        if out.kept.iter().any(|kept| kept.class == class) {
            continue;
        }
        let Some((name, en_name)) = shelf.work(&column.slug).map(named) else {
            continue;
        };
        out.kept.push(Kept {
            class,
            name,
            en_name,
        });
    }
    out
}

/// What a commentator is called on one sefer of his: the author as that sefer
/// writes it, and in English the stem of its title — `Rashi on Berakhot` is
/// *Rashi*.
///
/// Read off the one sefer and not out of the register of commentators, which
/// names a man by his most frequent spelling across the catalogue. That is the
/// better name and it is the wrong table: the register only reads works that
/// **declare** a base text, and most of Otzaria's mefarshim are placed by their
/// shelf instead — so half the classes a reader keeps would have had a name
/// from one rule and half from another.
#[must_use]
pub fn named(work: &Work) -> (String, Option<String>) {
    let written = work.author.as_deref().map(str::trim).unwrap_or_default();
    (written.to_string(), en_stem(&work.en_title))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn kept(class: &str) -> Kept {
        Kept {
            class: class.to_string(),
            name: class.to_string(),
            en_name: None,
        }
    }

    #[test]
    fn the_nearest_shelf_with_anything_kept_is_the_one_that_applies() {
        let mut profiles = Profiles::default();
        profiles.keep("Talmud/Bavli", vec![kept("rashi"), kept("tosafot")]);
        profiles.keep("Talmud/Bavli/Seder Nashim", vec![kept("ran")]);

        let nashim = [
            "Talmud/Bavli/Seder Nashim".to_string(),
            "Talmud/Bavli".to_string(),
            "Talmud".to_string(),
        ];
        let (shelf, classes) = profiles.nearest(&nashim).unwrap();
        assert_eq!(shelf, "Talmud/Bavli/Seder Nashim");
        assert_eq!(classes, [kept("ran")]);

        let zeraim = [
            "Talmud/Bavli/Seder Zeraim".to_string(),
            "Talmud/Bavli".to_string(),
            "Talmud".to_string(),
        ];
        let (shelf, classes) = profiles.nearest(&zeraim).unwrap();
        assert_eq!(shelf, "Talmud/Bavli");
        assert_eq!(classes.len(), 2);

        assert_eq!(
            profiles.nearest(&["Tanakh/Torah".to_string(), "Tanakh".to_string()]),
            None
        );
    }

    #[test]
    fn keeping_nothing_for_a_shelf_is_forgetting_it() {
        let mut profiles = Profiles::default();
        profiles.keep("Tanakh", vec![kept("rashi")]);
        profiles.keep("Tanakh", Vec::new());
        assert_eq!(profiles, Profiles::default());
        assert!(
            !profiles.forget("Tanakh"),
            "there was nothing left to forget"
        );
    }

    #[test]
    fn what_is_kept_is_read_back_as_it_was_written() {
        let dir = std::env::temp_dir().join(format!("girsa-gedolah-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let (empty, trouble) = Profiles::load(&dir);
        assert_eq!(
            (empty, trouble),
            (Profiles::default(), None),
            "no file is no classes"
        );

        let mut profiles = Profiles::default();
        profiles.keep(
            "תלמוד/בבלי",
            vec![Kept {
                class: "רשי".to_string(),
                name: "רש\"י".to_string(),
                en_name: Some("Rashi".to_string()),
            }],
        );
        profiles.save(&dir).unwrap();
        let (back, trouble) = Profiles::load(&dir);
        assert_eq!(trouble, None);
        assert_eq!(back, profiles);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_that_will_not_read_is_moved_aside_and_not_written_over() {
        let dir = std::env::temp_dir().join(format!("girsa-gedolah-bad-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(path_in(&dir), "{ this is not json").unwrap();

        let (profiles, trouble) = Profiles::load(&dir);
        assert_eq!(profiles, Profiles::default());
        let said = trouble.expect("a file that would not read is said");
        assert!(said.starts_with(Code::Unreadable.as_str()), "{said}");
        assert!(
            !path_in(&dir).exists(),
            "the bad file is out of the way of the next save"
        );
        let aside = path_in(&dir).with_extension("json.unreadable");
        assert_eq!(
            std::fs::read_to_string(aside).unwrap(),
            "{ this is not json"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
