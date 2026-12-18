//! A mitzvot registry: verses to the mitzvot rooted in them, with both
//! numberings and the source of every row (#49).
//!
//! A registry is editorial data rather than text. That makes its failure mode
//! quiet: a verse mapped to the wrong mitzvah, or one numbering silently picked
//! over another, still looks like a confident answer. This module therefore
//! refuses to lose any of the facts a reader needs to check a row:
//!
//! - **where each row came from**: `source` on the row, or on the file, and the
//!   file's own `version`, carried on every answer exactly as in
//!   [`crate::biography`];
//! - **both numberings**: a verse can be rooted in a positive or negative
//!   mitzvah under Rambam's count, under Sefer HaChinukh's count, or both. The
//!   row records its numbering and number; answers keep rows under every
//!   numbering rather than choosing one;
//! - **no invented answer for an absent verse**: no file, an unreadable file,
//!   a file that does not hold the verse and a malformed registry are four
//!   different answers ([`Answer`]).
//!
//! # The file
//!
//! `mitzvot.json` at the corpus root, next to `lexicon.tsv`:
//!
//! ```json
//! {
//!   "version": "2026-12-18",
//!   "source": "Sefaria's Sifrei Mitzvot links",
//!   "rows": [
//!     {
//!       "verse": "girsa:exodus/12:15#1",
//!       "numbering": "rambam",
//!       "kind": "positive",
//!       "number": 156,
//!       "ref": "girsa:mishneh-torah/positive-mitzvot/156#1",
//!       "source": "Sefaria links: Sifrei Mitzvot"
//!     }
//!   ]
//! }
//! ```
//!
//! Both `verse` and `ref` are segment ids (or at least parseable by
//! [`SegmentId`]) when present; a verse can be given as its `girsa:` id or as
//! a plain [`crate::segment::SegmentId`] string. Every row must carry a
//! numbering and a number, and must say where it came from either itself or
//! through the file's `source`. `ref` and `anchor` are optional because a row
//! can exist before the corpus holds the target segment.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use crate::segment::SegmentId;
use crate::standing::{Moved, Moves};

/// The file's name under the corpus root.
pub const FILE: &str = "mitzvot.json";

/// One verse-to-mitzvah row, with provenance.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Row {
    /// The verse (Tanakh segment) this row is rooted in.
    pub verse: String,
    /// The numbering this row uses: `rambam`, `chinuch`, `smag`, `smak`, `rasag`…
    pub numbering: String,
    /// `positive` or `negative` (other kinds are carried as written).
    pub kind: String,
    /// The mitzvah's number in that numbering, when the row is one of the
    /// numbered counts. A halakhic reference linked to the verse (`Tur,
    /// Orach Chayim 61`) has no number in a mitzvah count and carries `None`
    /// rather than borrowing zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    /// Where the mitzvah is stated in the corpus, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#ref: Option<String>,

    /// The work this row names, when given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work: Option<String>,
    /// An optional short title or text from the registry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// An optional anchor inside the mitzvah's work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
    /// Where this row came from (the row's own source, else the file's).
    pub source: String,
    /// The edition of the file this row was read out of.
    pub version: String,
}

/// A mitzvot registry that was read.
#[derive(Debug, Clone, Default)]
pub struct Mitzvot {
    version: String,
    rows: Vec<Row>,
    by_verse: BTreeMap<String, Vec<usize>>,
    by_mitzvah: BTreeMap<(String, String, u32), Vec<usize>>,
}

/// Why a registry file was not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("{FILE} could not be read: {0}")]
    Unreadable(String),
    #[error("{FILE} is not the shape this reads: {0}")]
    Shape(String),
    #[error("{FILE} states no version, so an answer could not say which edition it came from")]
    NoVersion,
    #[error("{FILE} row {at} has no verse")]
    VerseMissing { at: usize },
    #[error("{FILE} row {at} names a verse that is not a segment id: {verse}")]
    BadVerse { at: usize, verse: String },
    #[error("{FILE} row {at} names a mitzvah ref that is not a segment id: {r}")]
    BadRef { at: usize, r: String },
    #[error("{FILE} row {at} has no numbering")]
    NumberingMissing { at: usize },
    #[error("{FILE} row {at} has no kind")]
    KindMissing { at: usize },
    #[error("{FILE} row {at} has no number and is not marked halakhic")]
    NumberMissing { at: usize },
    #[error("{FILE} row {at} does not say where it came from")]
    NoSource { at: usize },
    #[error("{FILE} row {at} has a mitzvah number of zero")]
    ZeroNumber { at: usize },
}

#[derive(serde::Deserialize)]
struct OnDisk {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    source: Option<String>,
    rows: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    #[serde(default)]
    verse: Option<String>,
    #[serde(default)]
    numbering: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    number: Option<u32>,
    #[serde(default)]
    r#ref: Option<String>,
    #[serde(default)]
    work: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    anchor: Option<String>,
    #[serde(default)]
    source: Option<String>,
}

/// A field that is there and says something.
fn stated(field: Option<String>) -> Option<String> {
    field
        .map(|said| said.trim().to_string())
        .filter(|said| !said.is_empty())
}

fn normal_kind(raw: &str) -> Option<String> {
    let word = raw.trim().to_lowercase();
    match word.as_str() {
        "עשה" => Some("positive".to_string()),
        "לא תעשה" | "לא-תעשה" => Some("negative".to_string()),
        _ if word.is_empty() => None,
        _ => Some(word),
    }
}

fn normal_numbering(raw: &str) -> Option<String> {
    let word = raw.trim().to_lowercase().replace(['_', ' '], "-");
    match word.as_str() {
        "" => None,
        "rambam" | "mishneh-torah" | "sefer-hamitzvot" => Some("rambam".to_string()),
        "chinuch" | "sefer-hachinukh" => Some("chinuch".to_string()),
        "smag" | "sefer-mitzvot-gadol" => Some("smag".to_string()),
        "smak" | "sefer-mitzvot-katan" => Some("smak".to_string()),
        "rasag" | "sefer-hamitzvot-of-rasag" => Some("rasag".to_string()),
        _ => Some(word),
    }
}

impl Mitzvot {
    /// Read the registry's text.
    ///
    /// # Errors
    ///
    /// [`Refused`] for the whole file when any row could not be answered from
    /// honestly. One malformed row is not skipped: a reader told *the file
    /// holds nothing for this verse* cannot see what was dropped.
    pub fn read(json: &str) -> Result<Self, Refused> {
        let on_disk: OnDisk =
            serde_json::from_str(json).map_err(|e| Refused::Shape(e.to_string()))?;
        let version = stated(on_disk.version).ok_or(Refused::NoVersion)?;
        let file_source = stated(on_disk.source);
        let mut rows = Vec::new();
        for (at, entry) in on_disk.rows.into_iter().enumerate() {
            let at = at + 1;
            let Some(verse_raw) = stated(entry.verse) else {
                return Err(Refused::VerseMissing { at });
            };
            let verse_id: SegmentId = verse_raw.parse().map_err(|_| Refused::BadVerse {
                at,
                verse: verse_raw.clone(),
            })?;
            let verse = verse_id.to_string();
            let Some(numbering) = entry.numbering.as_deref().and_then(normal_numbering) else {
                return Err(Refused::NumberingMissing { at });
            };
            let Some(kind) = entry.kind.as_deref().and_then(normal_kind) else {
                return Err(Refused::KindMissing { at });
            };
            let kind_is_halakhah = kind == "halakhah" || kind == "halakhic";
            let number = entry.number;
            if number == Some(0) {
                return Err(Refused::ZeroNumber { at });
            }
            if !kind_is_halakhah && number.is_none() {
                return Err(Refused::NumberMissing { at });
            }
            let r#ref = match stated(entry.r#ref) {
                Some(raw) => {
                    let id: SegmentId = raw
                        .parse()
                        .map_err(|_| Refused::BadRef { at, r: raw.clone() })?;
                    Some(id.to_string())
                }
                None => None,
            };
            let Some(source) = stated(entry.source).or_else(|| file_source.clone()) else {
                return Err(Refused::NoSource { at });
            };
            rows.push(Row {
                verse,
                numbering,
                kind,
                number,
                r#ref,
                work: stated(entry.work),
                title: stated(entry.title).or_else(|| stated(entry.text)),
                anchor: stated(entry.anchor),
                source,
                version: version.clone(),
            });
        }
        let mut by_verse: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut by_mitzvah: BTreeMap<(String, String, u32), Vec<usize>> = BTreeMap::new();
        for (i, row) in rows.iter().enumerate() {
            by_verse.entry(row.verse.clone()).or_default().push(i);
            if let Some(number) = row.number {
                by_mitzvah
                    .entry((row.numbering.clone(), row.kind.clone(), number))
                    .or_default()
                    .push(i);
            }
        }
        Ok(Self {
            version,
            rows,
            by_verse,
            by_mitzvah,
        })
    }

    /// Open the registry under a corpus root. `Ok(None)` is a shelf with no
    /// registry file, which is the ordinary case and not a failure.
    ///
    /// # Errors
    ///
    /// [`Refused`] when a file is present and cannot be read as a registry.
    pub fn open(root: &Path) -> Result<Option<Self>, Refused> {
        match std::fs::read_to_string(root.join(FILE)) {
            Ok(json) => Self::read(&json).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Refused::Unreadable(e.to_string())),
        }
    }

    /// The registry's own edition string.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Every row, in file order.
    #[must_use]
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// How many rows the file holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether the file holds no rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The rows rooted in one verse, by any spelling `SegmentId` reads.
    ///
    /// A segment id's ordinal is the durable name: if an upstream
    /// re-segmentation leaves a lookup with the *old* path but the same work
    /// and ordinal, the id is matched by work and ordinal rather than by its
    /// descriptive section path. A row naming a different address inside the
    /// same work is not a match.
    #[must_use]
    pub fn for_verse(&self, verse: &str) -> Vec<&Row> {
        let Ok(id) = verse.parse::<SegmentId>() else {
            return Vec::new();
        };
        if let Some(hits) = self.by_verse.get(&id.to_string()) {
            return hits.iter().map(|&i| &self.rows[i]).collect();
        }
        self.rows
            .iter()
            .filter(|row| {
                row.verse.parse::<SegmentId>().ok().is_some_and(|stored| {
                    stored.work() == id.work() && stored.ordinal() == id.ordinal()
                })
            })
            .collect()
    }

    /// The rows for one mitzvah, as a full key or as (`numbering`, `kind`,
    /// `number`).
    #[must_use]
    pub fn for_mitzvah(&self, numbering: &str, kind: &str, number: u32) -> Vec<&Row> {
        let Some(numbering) = normal_numbering(numbering) else {
            return Vec::new();
        };
        let Some(kind) = normal_kind(kind) else {
            return Vec::new();
        };
        self.by_mitzvah
            .get(&(numbering, kind, number))
            .map(|hits| hits.iter().map(|&i| &self.rows[i]).collect())
            .unwrap_or_default()
    }

    /// The numberings present for a verse, in lexical order, so an answer can
    /// show every one without picking one.
    #[must_use]
    pub fn numberings_for_verse(&self, verse: &str) -> Vec<String> {
        let mut found = BTreeSet::new();
        for row in self.for_verse(verse) {
            found.insert(row.numbering.clone());
        }
        found.into_iter().collect()
    }
}

impl Mitzvot {
    /// The rows rooted in one verse, as it says it now.
    ///
    /// A registry row records a permanent `SegmentId`. If an upstream
    /// re-segmentation has moved that verse's words, `moves` (the work's
    /// redirect table, as the shelf has it now) resolves the stored id to the
    /// live id(s) spelling the same words; a registry that no longer has a
    /// row under a moved verse is not silently treated as a match. The same
    /// rule applies to a mitzvah's `ref`.
    #[must_use]
    pub fn for_verse_after(&self, verse: &str, moves: &Moves) -> Vec<&Row> {
        let Ok(id) = verse.parse::<SegmentId>() else {
            return Vec::new();
        };
        let mut out = self.for_verse(verse);
        match moves.of(&id) {
            Moved::Still => {}
            Moved::To(targets) => {
                for target in targets {
                    for row in self.for_verse(&target.to_string()) {
                        if !out.iter().any(|held| std::ptr::eq(*held, row)) {
                            out.push(row);
                        }
                    }
                }
            }
            Moved::Gone => {}
        }
        out
    }

    /// The rows for one mitzvah whose source verse still resolves after
    /// re-segmentation, with any `ref` that moved resolved through `moves_for`.
    ///
    /// `moves_for` answers the redirect table for a work slug. A row whose
    /// stored `ref` has no live destination (`Moved::Gone`) is returned with
    /// its original `ref`: the prose still says where it was written, and a
    /// missing target is visible rather than invented.
    #[must_use]
    pub fn for_mitzvah_after(
        &self,
        numbering: &str,
        kind: &str,
        number: u32,
        moves_for: &dyn Fn(&str) -> Moves,
    ) -> Vec<Row> {
        self.for_mitzvah(numbering, kind, number)
            .into_iter()
            .cloned()
            .map(|mut row| {
                row.r#ref = row.r#ref.and_then(|raw| {
                    let id = raw.parse::<SegmentId>().ok()?;
                    let moves = moves_for(id.work());
                    match moves.of(&id) {
                        Moved::To(targets) => Some(targets[0].to_string()),
                        Moved::Still | Moved::Gone => Some(raw),
                    }
                });
                row
            })
            .collect()
    }
}

#[derive(serde::Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum VerseAnswer {
    NoFile,
    Unread {
        why: String,
    },
    Silent {
        version: String,
        rows: usize,
    },
    Told {
        verse: String,
        rows: Vec<Row>,
        numberings: Vec<String>,
    },
}

#[derive(serde::Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum MitzvahAnswer {
    NoFile,
    Unread {
        why: String,
    },
    Silent {
        version: String,
        rows: usize,
    },
    Told {
        numbering: String,
        kind: String,
        number: u32,
        rows: Vec<Row>,
    },
}

/// A parsed registry or refusal tied to the metadata of the file it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stamp {
    path: PathBuf,
    modified: Option<SystemTime>,
    len: u64,
    #[cfg(unix)]
    inode: (u64, u64),
}

impl Stamp {
    fn of(path: &Path) -> Option<Self> {
        let metadata = std::fs::metadata(path).ok()?;
        Some(Self {
            path: path.to_path_buf(),
            modified: metadata.modified().ok(),
            len: metadata.len(),
            #[cfg(unix)]
            inode: {
                use std::os::unix::fs::MetadataExt;
                (metadata.dev(), metadata.ino())
            },
        })
    }
}

struct Cached {
    stamp: Stamp,
    value: Result<Mitzvot, Refused>,
}

fn cache() -> &'static Mutex<BTreeMap<PathBuf, Cached>> {
    static CACHE: OnceLock<Mutex<BTreeMap<PathBuf, Cached>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn read_cached(root: &Path) -> Result<Option<Mitzvot>, Refused> {
    let path = root.join(FILE);
    let Some(stamp) = Stamp::of(&path) else {
        return Mitzvot::open(root);
    };
    if let Ok(guard) = cache().lock() {
        if let Some(hit) = guard.get(&path) {
            if hit.stamp == stamp {
                return hit.value.clone().map(Some);
            }
        }
    }
    let value = Mitzvot::open(root);
    let value = match value {
        Ok(Some(file)) => Ok(file),
        Ok(None) => return Ok(None),
        Err(refused) => Err(refused),
    };
    if let Ok(mut guard) = cache().lock() {
        guard.insert(
            path,
            Cached {
                stamp,
                value: value.clone(),
            },
        );
    }
    value.map(Some)
}

/// Ask the shelf at `root` which mitzvot are rooted in `verse`.
#[must_use]
pub fn verse_answer(root: &Path, verse: &str) -> VerseAnswer {
    match read_cached(root) {
        Ok(None) => VerseAnswer::NoFile,
        Err(refused) => VerseAnswer::Unread {
            why: refused.to_string(),
        },
        Ok(Some(file)) => {
            let rows: Vec<Row> = file.for_verse(verse).into_iter().cloned().collect();
            if rows.is_empty() {
                VerseAnswer::Silent {
                    version: file.version().to_string(),
                    rows: file.len(),
                }
            } else {
                let numberings = file.numberings_for_verse(verse);
                VerseAnswer::Told {
                    verse: rows[0].verse.clone(),
                    rows,
                    numberings,
                }
            }
        }
    }
}

/// Ask the shelf at `root` where one numbered mitzvah is rooted and stated.
#[must_use]
pub fn mitzvah_answer(root: &Path, numbering: &str, kind: &str, number: u32) -> MitzvahAnswer {
    match read_cached(root) {
        Ok(None) => MitzvahAnswer::NoFile,
        Err(refused) => MitzvahAnswer::Unread {
            why: refused.to_string(),
        },
        Ok(Some(file)) => {
            let rows: Vec<Row> = file
                .for_mitzvah(numbering, kind, number)
                .into_iter()
                .cloned()
                .collect();
            let numbering = normal_numbering(numbering).unwrap_or_default();
            let kind = normal_kind(kind).unwrap_or_default();
            if rows.is_empty() {
                MitzvahAnswer::Silent {
                    version: file.version().to_string(),
                    rows: file.len(),
                }
            } else {
                MitzvahAnswer::Told {
                    numbering,
                    kind,
                    number,
                    rows,
                }
            }
        }
    }
}

/// What the shelf's registry itself says, without asking for a verse or a
/// mitzvah. Used by callers that want to know whether there is a file at all
/// and which edition and size it has.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum RegistryAnswer {
    NoFile,
    Unread { why: String },
    Held { version: String, rows: usize },
}

/// Ask the shelf at `root` what the registry file itself holds.
#[must_use]
pub fn registry_answer(root: &Path) -> RegistryAnswer {
    match read_cached(root) {
        Ok(None) => RegistryAnswer::NoFile,
        Err(refused) => RegistryAnswer::Unread {
            why: refused.to_string(),
        },
        Ok(Some(file)) => RegistryAnswer::Held {
            version: file.version().to_string(),
            rows: file.len(),
        },
    }
}

/// The rows derived from a verse—mitzvah relation, grouped by numbering while
/// preserving all rows. Helper for callers that need both numberings side by
/// side without selecting one.
#[must_use]
pub fn by_numbering(rows: &[Row]) -> BTreeMap<String, Vec<Row>> {
    let mut grouped: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    for row in rows {
        grouped
            .entry(row.numbering.clone())
            .or_default()
            .push(row.clone());
    }
    grouped
}
