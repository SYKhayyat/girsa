//! What is told of an author beyond his dates, and who told it (#52).
//!
//! The register ([`crate::commentator`]) answers *who, when, on what* out of the
//! catalogue's own fields. A biography is prose somebody else wrote, and it is
//! the one thing said about a person on this shelf that the corpus cannot check
//! against itself. So nothing is answered here without the two things a reader
//! needs in order to check it: **where the words came from**, and **which
//! edition of the file** they were read out of.
//!
//! # The file
//!
//! `biographies.json` at the corpus root, beside `lexicon.tsv`:
//!
//! ```json
//! {
//!   "version": "2026-11-30",
//!   "source": "the collection these were copied from",
//!   "people": [
//!     {"name": "Rashi", "text": "Born in Troyes."},
//!     {"name": "Ramban", "text": "Born in Girona.", "source": "another book"}
//!   ]
//! }
//! ```
//!
//! `version` is the file's own word for its edition and is not parsed: it is
//! carried into every answer so that two answers about one man can be told
//! apart by the file they came from. `source` on a person overrides the file's.
//!
//! # What it will not do
//!
//! - **Give one man's life to another.** The join is the register's own key
//!   (`girsa_hebrew::normalize`, as [`crate::commentator::key_of`] uses it), so
//!   any spelling the register takes finds the same entry and nothing nearer
//!   than that is tried. Two entries under one key are two lives claimed for one
//!   name; choosing between them would be this module deciding who he was, so
//!   the file is refused and both spellings are named.
//! - **Answer without provenance.** An entry with no source of its own in a
//!   file that states none, or a file with no version, is refused whole. A
//!   biography whose origin was dropped on the way in reads exactly like one
//!   that never had an origin.
//! - **Make an absence look like a life.** *There is no file*, *the file was
//!   refused* and *the file says nothing of this name* are three answers
//!   ([`Answer`]), and none of them is an empty text.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

/// The file's name under the corpus root.
pub const FILE: &str = "biographies.json";

/// One person's entry, with the provenance every answer carries.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Biography {
    /// The name as the file writes it, which need not be the register's
    /// spelling: the two are joined by key and neither is rewritten.
    pub name: String,
    /// The words, as written.
    pub text: String,
    /// Where the words came from: the entry's own source, else the file's.
    pub source: String,
    /// The edition of the file they were read out of.
    pub version: String,
}

/// Why a biographies file was not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("{FILE} could not be read: {0}")]
    Unreadable(String),
    #[error("{FILE} is not the shape this reads: {0}")]
    Shape(String),
    #[error("{FILE} states no version, so an answer could not say which edition it came from")]
    NoVersion,
    #[error("{FILE} entry {at} has no name")]
    Nameless {
        /// The entry's place in `people`, counted from one.
        at: usize,
    },
    #[error("{FILE} has a name and no words under it: {name}")]
    Wordless { name: String },
    #[error("{FILE} does not say where the words under {name} came from")]
    NoSource { name: String },
    #[error(
        "{FILE} has two entries for one name, {first} and {second}, and nothing here \
         chooses between two lives"
    )]
    Twice { first: String, second: String },
}

#[derive(serde::Deserialize)]
struct OnDisk {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    source: Option<String>,
    people: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    name: String,
    text: String,
    #[serde(default)]
    source: Option<String>,
}

/// A field that is there and says something.
fn stated(field: Option<String>) -> Option<String> {
    field
        .map(|said| said.trim().to_string())
        .filter(|said| !said.is_empty())
}

/// A biographies file that was read, keyed the way the register is.
#[derive(Debug, Clone, Default)]
pub struct Biographies {
    version: String,
    by_key: BTreeMap<String, Biography>,
}

impl Biographies {
    /// Read the file's text.
    ///
    /// # Errors
    ///
    /// [`Refused`], for the whole file, when any entry could not be answered
    /// from honestly: one bad entry is not skipped, because a reader told
    /// *nothing is written of him* cannot see that something was and was dropped.
    pub fn read(json: &str) -> Result<Self, Refused> {
        let on_disk: OnDisk =
            serde_json::from_str(json).map_err(|e| Refused::Shape(e.to_string()))?;
        let version = stated(on_disk.version).ok_or(Refused::NoVersion)?;
        let file_source = stated(on_disk.source);
        let mut by_key: BTreeMap<String, Biography> = BTreeMap::new();
        for (at, entry) in on_disk.people.into_iter().enumerate() {
            let name = entry.name.trim().to_string();
            let key = girsa_hebrew::normalize(&name);
            if key.is_empty() {
                return Err(Refused::Nameless { at: at + 1 });
            }
            let text = entry.text.trim().to_string();
            if text.is_empty() {
                return Err(Refused::Wordless { name });
            }
            let Some(source) = stated(entry.source).or_else(|| file_source.clone()) else {
                return Err(Refused::NoSource { name });
            };
            if let Some(already) = by_key.get(&key) {
                return Err(Refused::Twice {
                    first: already.name.clone(),
                    second: name,
                });
            }
            by_key.insert(
                key,
                Biography {
                    name,
                    text,
                    source,
                    version: version.clone(),
                },
            );
        }
        Ok(Self { version, by_key })
    }

    /// Open the file under a corpus root. `Ok(None)` is a shelf with no such
    /// file, which is the ordinary case and not a failure.
    ///
    /// # Errors
    ///
    /// [`Refused`] when there is a file and it could not be read as one.
    pub fn open(root: &Path) -> Result<Option<Self>, Refused> {
        match std::fs::read_to_string(root.join(FILE)) {
            Ok(json) => Self::read(&json).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Refused::Unreadable(e.to_string())),
        }
    }

    /// What the file says of this name, by any spelling the register takes.
    #[must_use]
    pub fn of(&self, name: &str) -> Option<&Biography> {
        self.by_key.get(&girsa_hebrew::normalize(name))
    }

    /// The edition of the file.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// How many people the file says something of.
    #[must_use]
    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    /// Whether the file names nobody.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }
}

/// What a shelf says when asked for one person's biography.
///
/// Four states, because there are four different things a reader could be
/// told, and only the last of them is about the person.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Answer {
    /// The shelf has no biographies file: nothing is told here of anybody.
    NoFile,
    /// There is a file and it was refused, so it was not answered from.
    Unread { why: String },
    /// The file was read and has nothing under this name. `people` is how many
    /// it does speak of, so the silence can be weighed.
    Silent { version: String, people: usize },
    /// What the file says, and where it says it got it.
    Told(Biography),
}

/// What the file's metadata says about the bytes last parsed for a root.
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

/// A parsed file or refusal, tied to the stamp of the file it came from.
struct Cached {
    stamp: Stamp,
    value: Result<Biographies, Refused>,
}

/// Process-wide cache of `biographies.json` by its path (#52).
///
/// The file is small, but a window asking about many people in a row should
/// not parse it every time. The cache is invalidated by the file's metadata
/// (modification time, length and, on Unix, inode), so replacing or rewriting
/// the file is seen on the next call; the value is shared as a clone.
fn cache() -> &'static Mutex<BTreeMap<PathBuf, Cached>> {
    static CACHE: OnceLock<Mutex<BTreeMap<PathBuf, Cached>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Read the file, reusing the last parse when its metadata is unchanged.
fn read_cached(root: &Path) -> Result<Option<Biographies>, Refused> {
    let path = root.join(FILE);
    let Some(stamp) = Stamp::of(&path) else {
        // Missing or unreadable metadata: fall through to the ordinary open so
        // the error is the same one `Biographies::open` would give.
        return Biographies::open(root);
    };
    if let Ok(guard) = cache().lock() {
        if let Some(hit) = guard.get(&path) {
            if hit.stamp == stamp {
                return hit.value.clone().map(Some);
            }
        }
    }
    let value = Biographies::open(root);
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

/// Ask the shelf at `root` about `name`.
///
/// The parsed file is cached per root and revalidated against the file's
/// metadata on every call, so a replaced edition is read afresh while repeated
/// questions about one unchanged file do not re-parse it.
#[must_use]
pub fn answer(root: &Path, name: &str) -> Answer {
    match read_cached(root) {
        Ok(None) => Answer::NoFile,
        Err(refused) => Answer::Unread {
            why: refused.to_string(),
        },
        Ok(Some(file)) => file.of(name).cloned().map_or_else(
            || Answer::Silent {
                version: file.version().to_string(),
                people: file.len(),
            },
            Answer::Told,
        ),
    }
}
