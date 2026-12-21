//! What is on the shelf, and how a sefer is opened.
//!
//! The catalogue is 7,189 lines of JSON and loads in one read; the text of a
//! work is loaded only when a pane opens it. Five million segments do not fit
//! in a window and are not wanted in one — a reader has two or three seforim
//! open, not the library.
//!
//! # Two catalogues, one shelf
//!
//! The corpus's, at `corpus/works/index.jsonl`, which `girsa-import` rewrites
//! in full every run; and yours, at `personal/works/index.jsonl`, which nothing
//! but you ever writes. They are kept in **separate files for one reason**: the
//! importer truncates the file it owns, so a sefer of yours filed in it would
//! be gone at the next corpus update and nothing would say so.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use girsa_corpus::import::{self, Segment};
use girsa_corpus::index::{SegmentIndex, WorkSegments};
use girsa_corpus::sections::Sections;
use girsa_corpus::segment::SegmentId;
use girsa_corpus::standing::{Moves, Standing};
use girsa_corpus::work::{Source, Work};
use girsa_fix::Showing;
use girsa_ref::{Address, Ref};

use crate::arrangement::{Arrangement, Refused};
use crate::book::BookNotes;
use crate::taxonomy::{self, Branch};
use crate::trouble::{refuse, Code};

/// Why the shelf, or a sefer on it, would not open.
#[derive(Debug, thiserror::Error)]
pub enum ShelfError {
    #[error("no shelf at {0} — has the import run?")]
    NoShelf(String),
    #[error("reading {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    // The code goes in the `Display`, so every path that stringifies this
    // carries it — and it is `Code::NoSefer.as_str()` rather than a literal, so
    // the name is spelled once. `trouble.ts` used to match `/no sefer here
    // called/i` against the prose.
    #[error("{code}: no sefer here called {0}", code = crate::trouble::Code::NoSefer.as_str())]
    NoSuchWork(String),
    #[error("{code}: {0} is on the shelf and will not open: {1}", code = crate::trouble::Code::WillNotOpen.as_str())]
    Unreadable(String, String),
    #[error("{0}")]
    Refused(String),
}

/// The catalogue, in memory.
#[derive(Debug)]
pub struct Shelf {
    root: PathBuf,
    /// Where your own layer lives: the arrangement, and your own seforim.
    personal: PathBuf,
    /// How you have arranged the shelf. Empty until you move something.
    arrangement: Arrangement,
    /// Your corrections (W20), and how much of them is being applied. They live
    /// in the personal layer beside the arrangement, for the same reason: the
    /// importer owns the corpus and truncates what it owns.
    fixes: girsa_fix::Layer,
    showing: Showing,
    /// What you have said about the link graph (W23). Beside the corrections,
    /// under the same rule: the importer owns the shards and replaces them.
    repairs: girsa_link::repair::Repairs,
    /// Which page of your scans is which daf (W25). In your layer for a third
    /// reason on top of the other two: it is about a file only you have.
    scans: girsa_scan::Scans,
    /// What you wrote (W27). Notes are seforim of yours, so they are in
    /// `works` as well — this is the writing side of the same thing, and it is
    /// what makes a note editable rather than only readable.
    notes: girsa_note::Notes,
    /// What you marked, what you kept asking, and what you keep together.
    marks: girsa_note::Marks,
    queries: girsa_note::Queries,
    collections: girsa_note::Collections,
    /// What the reader wrote about a sefer (A4). Beside the rest of the
    /// personal layer: the catalogue stays read-only while the note is yours.
    book_notes: BookNotes,
    /// Something wrong with the personal layer that the reader should be told
    /// about — an arrangement file that would not read, so far.
    trouble: Option<String>,
    works: Vec<Work>,
    /// Each work's title in the forms the search box compares against, in
    /// `works` order: the Hebrew through `girsa_hebrew::normalize`, the same
    /// Hebrew through [`without_matres`], and the English lowercased.
    ///
    /// Built on the first search and dropped whenever the shelf changes.
    /// `Shelf::search` normalized **all 7,189 of them on every keystroke** —
    /// and recomputed `query.to_lowercase()` inside the loop, so once per work
    /// as well — in the most-typed-into box in the application.
    titles: std::sync::OnceLock<Vec<(String, String, String)>>,
    /// Where the corpus files each sefer, worked out once for the whole
    /// catalogue rather than per work per question — see
    /// [`crate::taxonomy::Shipped`]. Rebuilt by [`Shelf::catalogue_changed`],
    /// beside the titles and for the same reason.
    shipped: taxonomy::Shipped,
    by_slug: HashMap<String, usize>,
    /// Base work slug → the works that declare themselves commentaries on it.
    commentaries: HashMap<String, Vec<usize>>,
    /// Work slug → the works it shares edges with, and how many. Absent until
    /// `girsa-companions` has been run; the shelf works without it, with a
    /// shorter list of seforim to open beside what you are reading.
    linked: HashMap<String, Companions>,
    /// Slug → what that work's schema calls the parts of its address, read the
    /// first time anybody asks and kept.
    ///
    /// # Why it is lazy and not built with the catalogue
    ///
    /// Every address a reader sees goes through `sending::printed_address_in`,
    /// and the ones outside a pane — a links row, a chain hop, a search result —
    /// have no open sefer to carry the answer. They have the shelf. Reading all
    /// 1,101 branch schemas when the catalogue loads would pay for 7,189 works
    /// so that the forty in front of the reader can be named; reading one when
    /// it is asked for pays for the forty.
    ///
    /// A lock and not a `RefCell` because this is a cache and asking a question
    /// should not need a mutable shelf — **and because a `RefCell` anywhere in
    /// this struct makes the whole `Shelf` `!Sync`**, which is what kept it
    /// inside the window's one global `Mutex` and every reader of it behind
    /// every other. Nothing here is contended: the guard is held for a map
    /// lookup and dropped before the read that fills it.
    ///
    /// `Arc` so the answer can be handed out without copying a map per row —
    /// the links panel asks 280 times for one line.
    sections: std::sync::Mutex<HashMap<String, std::sync::Arc<Sections>>>,
    /// Where the stored names of a work's places lead now, by slug, beside
    /// what its text file looked like when that was read. See [`Shelf::moves`].
    moves: std::sync::Mutex<HashMap<String, (Stamp, std::sync::Arc<Moves>)>>,
}

/// What a file looked like when it was read: when it was written, and how long
/// it is. A re-import changes one or both.
type Stamp = (std::time::SystemTime, u64);

/// Read a file of yours into your own layer, **without a shelf**.
///
/// The expensive half of [`Shelf::add_mine`], split out so that it can run with
/// no lock held. Everything here is disk — a file copied in, parsed, and
/// written back out as segments with permanent ids — and none of it needs the
/// catalogue: [`girsa_corpus::import::mine::add`] was already taking a path and
/// not a shelf. The only reason it ever ran under a `&mut Shelf` is that its
/// one caller held one.
///
/// Pair it with [`Shelf::took_mine`], which is the cheap half and is the only
/// part that needs the shelf at all. [`Shelf::add_mine`] is the two together,
/// for callers with nothing to gain by splitting them.
///
/// # Errors
///
/// If the file is of a kind nothing here reads, has nothing in it, or the
/// personal layer will not take it. See [`girsa_corpus::import::mine::add`].
pub fn read_mine(
    personal: &Path,
    file: &Path,
    title: Option<&str>,
) -> Result<import::ImportedWork, ShelfError> {
    import::mine::add(personal, file, title).map_err(|e| ShelfError::Refused(e.to_string()))
}

/// What `girsa-companions` recorded about one sefer's joins.
#[derive(Debug, Clone, Default)]
struct Companions {
    /// How many works are joined to it altogether. **Not `with.len()`** — the
    /// cache keeps the 200 thickest joins and this is what there were, so a
    /// truncated list can say so rather than reading as all of them.
    joined: usize,
    with: Vec<Joined>,
}

/// One entry of a work's companion list: who, how much, and whether the two
/// keep the same order.
#[derive(Debug, Clone, Default)]
struct Joined {
    slug: String,
    /// How many edges join the two.
    edges: usize,
    /// How many of this work's simanim the other's addresses agree with —
    /// `girsa_corpus::taxonomy::Keeping`, counted once by `girsa-companions`
    /// rather than by re-walking four million edges when a menu opens.
    ///
    /// Zero in a cache written before the field existed, which reads as *the
    /// corpus does not say these run alongside each other*. That is the honest
    /// answer for a stale cache and not a silent one: the parallel seforim
    /// simply do not appear until the tool is run again, where before a stale
    /// cache produced a shelf's worth of wrong ones.
    keeping: girsa_corpus::taxonomy::Keeping,
}

/// A sefer offered for the column beside the one you are reading.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Companion {
    pub slug: String,
    pub he_title: String,
    pub en_title: String,
    /// Whether the corpus relates the two, or only records edges between them.
    /// Shown, because a reader should be able to tell a stated relationship
    /// from a counted one.
    ///
    /// **`girsa_corpus::taxonomy::settled`**, which is the same question
    /// `mefarshim::Marks::of` asks — and this used to ask a narrower one, the
    /// `commentary_on` field in either direction. So the Beit Yosef, which
    /// declares no base and is a mefaresh on the Tur by its shelf, was a
    /// mefaresh in the tick-list and an undeclared link in the picker; the
    /// window filters this field to count the button, so it read *5* over a
    /// list of forty.
    /// How many edges join the two, where that is what relates them.
    pub links: usize,
    /// How this sefer stands to the one you are reading, where the corpus can
    /// say: a mefaresh on it, the sefer it is a mefaresh **on**, or its own
    /// sefer following the same order.
    ///
    /// `None` where only the edge count relates them.
    pub stands: Option<Related>,
}

impl Companion {
    /// Whether the corpus **states** a relationship, as against counting edges.
    ///
    /// This was a `declared: bool` field beside `stands`, set to
    /// `stands.is_some()` — one bool over three different claims, and the reader
    /// found the seam in five minutes: *"bereishis is counted as a peirush on
    /// onkelos."* Onkelos declares Bereshis as its base text, so Bereshis was in
    /// the list with `declared: true`, and `declared` is what the window prints
    /// `פירוש` from. Derived rather than stored, so there is nothing to set
    /// wrongly.
    #[must_use]
    pub const fn related(&self) -> bool {
        self.stands.is_some()
    }
}

/// How the corpus places one sefer against another, for a row that says so.
///
/// `girsa_corpus::taxonomy::Stands` without the two answers a row cannot draw —
/// *apart*, which is not offered at all, and *ask the edges*, which is a
/// question rather than an answer and is settled before it gets here — plus the
/// one it has no opinion about, which is direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Related {
    /// A mefaresh: written **about** this sefer, keyed to its words.
    On,
    /// The other way round: **this** sefer is the one you are reading a
    /// commentary on. Onkelos declares Bereshis; open Onkelos and Bereshis is
    /// the sefer to put beside it, and it is not a peirush on it.
    ///
    /// Worth offering and worth naming, and the two are not the same thing:
    /// `Stands` answers *is this a commentary on that*, so both directions came
    /// back `On`-ish through a bool and the window printed `פירוש` over the
    /// Chumash.
    Base,
    /// Its own sefer, following this one's order — the Shulchan Arukh on the
    /// Tur, the Arukh HaShulchan on the Shulchan Arukh.
    Alongside,
}

girsa_corpus::spelled!(Related {
    On => "on",
    Base => "base",
    Alongside => "alongside",
});

impl Related {
    // `said()` and `why()` were here, returning the row's Hebrew label and an
    // English hover sentence. The argument for them — that *what the relation
    // is* belongs beside the enum rather than being invented in TypeScript —
    // was right, and `spelled!` above already carries it: the name crosses the
    // wire, and `say.ts` holds `relatedOn`, `relatedBase` and `relatedAlongside`
    // in both languages. What was here was a Hebrew word an English window drew
    // and an English sentence a Hebrew window put behind its hover.
}

impl Shelf {
    /// Read the corpus catalogue, your own catalogue, your arrangement, and
    /// the companions cache if it is there.
    ///
    /// # Errors
    ///
    /// If there is no corpus work index — which means the import has not run.
    /// A missing personal layer is not an error; it is a reader who has not
    /// added anything yet.
    pub fn open(root: &Path, personal: &Path) -> Result<Self, ShelfError> {
        let index = root.join("works/index.jsonl");
        let body = std::fs::read_to_string(&index)
            .map_err(|_| ShelfError::NoShelf(root.display().to_string()))?;

        let (mut works, mut bad_lines) = catalogue(&index, &body);
        // Yours, after the corpus's, and never in the same file — see the
        // module note.
        let mine_index = personal.join("works/index.jsonl");
        if let Ok(mine) = std::fs::read_to_string(&mine_index) {
            let (mine_works, mine_trouble) = catalogue(&mine_index, &mine);
            works.extend(mine_works);
            bad_lines.extend(mine_trouble);
        }

        let (arrangement, mut trouble) = Arrangement::load(&personal.join("shelf.json"));
        // A correction that will not read is one correction, and it is said out
        // loud — not a library that refuses to open. The catalogue above is
        // held to the same rule, and first: it is the file that decides which
        // seforim exist at all.
        let (fixes, fix_trouble) = girsa_fix::Layer::open(personal);
        bad_lines.extend(fix_trouble);
        let (repairs, bad_repairs) = girsa_link::repair::Repairs::open(personal);
        bad_lines.extend(bad_repairs);
        let (scans, bad_scans) = girsa_scan::Scans::open(personal);
        bad_lines.extend(bad_scans);
        let (notes, bad_notes) = girsa_note::Notes::open(personal);
        bad_lines.extend(bad_notes);
        let (marks, bad_marks) = girsa_note::Marks::open(personal);
        bad_lines.extend(bad_marks);
        let (queries, bad_queries) = girsa_note::Queries::open(personal);
        bad_lines.extend(bad_queries);
        let (collections, bad_folders) = girsa_note::Collections::open(personal);
        bad_lines.extend(bad_folders);
        let (book_notes, bad_book_notes) = BookNotes::load(personal);
        bad_lines.extend(bad_book_notes);
        for line in bad_lines {
            trouble = Some(match trouble {
                Some(said) => format!("{said} · {line}"),
                None => line,
            });
        }

        let by_slug = works
            .iter()
            .enumerate()
            .map(|(i, w)| (w.slug.clone(), i))
            .collect();
        let mut commentaries: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, work) in works.iter().enumerate() {
            for base in &work.commentary_on {
                commentaries.entry(base.slug.clone()).or_default().push(i);
            }
        }

        Ok(Self {
            titles: std::sync::OnceLock::new(),
            shipped: taxonomy::Shipped::of(&works),
            linked: read_companions(root),
            sections: std::sync::Mutex::new(HashMap::new()),
            moves: std::sync::Mutex::new(HashMap::new()),
            root: root.to_path_buf(),
            personal: personal.to_path_buf(),
            arrangement,
            fixes,
            showing: Showing::default(),
            repairs,
            scans,
            notes,
            marks,
            queries,
            collections,
            book_notes,
            trouble,
            works,
            by_slug,
            commentaries,
        })
    }

    #[must_use]
    pub fn works(&self) -> &[Work] {
        &self.works
    }

    #[must_use]
    pub fn work(&self, slug: &str) -> Option<&Work> {
        self.by_slug.get(slug).and_then(|i| self.works.get(*i))
    }

    /// Open a sefer: its metadata, its segments, and an index over its
    /// addresses.
    ///
    /// # Errors
    ///
    /// If the sefer is not on the shelf, or its files will not read.
    pub fn read(&self, slug: &str) -> Result<Open, ShelfError> {
        let mut work = self
            .work(slug)
            .ok_or_else(|| ShelfError::NoSuchWork(slug.to_string()))?
            .clone();
        // Yours were written under the personal root and the corpus's under
        // the corpus root — one line, and it is the whole of what the rest of
        // the app has to know about the difference.
        let root = self.root_of(&work);
        let read = import::read_back(root, slug)
            .map_err(|e| ShelfError::Unreadable(slug.to_string(), e.to_string()))?;
        // The catalogue is a derived file; `work.json` sits beside the text and
        // is what the import actually wrote. The printed edition is read out of
        // the text and only that side ever learns it, so when the index has no
        // version, take the one next to the words (spec.md §13). `read_back`
        // has already parsed it — this is a field, not a second read.
        //
        // Belt and braces on top of the importer writing it: a corpus imported
        // by an older build is still on disk, and a quote whose provenance was
        // dropped cannot be un-dropped.
        if work.version.is_none() {
            work.version = read.work.version.clone();
        }
        // Redirects **before** corrections, and that order is the fix rather
        // than a tidy-up: a correction is stored under the name the place had
        // when it was made, and `Open::standing` cannot answer *what was this
        // called before* until it has been told the redirect table.
        // The schema, resolved against **the root this work's files are under**
        // — a sefer of the reader's own lives in the personal layer and a
        // Sefaria one in the corpus, and `root_of` is the one place that knows
        // which.
        let root = self.root_of(&work).to_path_buf();
        let open = Open::new(work, read.segments)
            .with_sections_from(&root)
            .redirected_by(&read.redirects)
            .corrected_by(&self.fixes, self.showing);
        // A scan the reader has paged is addressed by what is printed on its
        // pages (W25). One place decides that, and this is it.
        Ok(match self.scans.of(slug) {
            Some(paging) if paging.is_declared() && crate::scanning::is_scan(&open.work) => {
                open.paged_by(paging.clone())
            }
            _ => open,
        })
    }

    /// Your corrections (W20).
    #[must_use]
    pub fn fixes(&self) -> &girsa_fix::Layer {
        &self.fixes
    }

    /// What you have said about the link graph (W23).
    #[must_use]
    pub fn repairs(&self) -> &girsa_link::repair::Repairs {
        &self.repairs
    }

    /// The same, to say something new. Every edit writes into the personal
    /// layer, and nothing here may write into `corpus/links/`.
    pub fn repairs_mut(&mut self) -> &mut girsa_link::repair::Repairs {
        &mut self.repairs
    }

    /// Which page of your scans is which daf (W25).
    #[must_use]
    pub fn scans(&self) -> &girsa_scan::Scans {
        &self.scans
    }

    /// What you wrote (W27).
    #[must_use]
    pub fn notes(&self) -> &girsa_note::Notes {
        &self.notes
    }

    /// What you marked (W27).
    #[must_use]
    pub fn marks(&self) -> &girsa_note::Marks {
        &self.marks
    }

    pub fn marks_mut(&mut self) -> &mut girsa_note::Marks {
        &mut self.marks
    }

    /// The questions you kept (W27).
    #[must_use]
    pub fn queries(&self) -> &girsa_note::Queries {
        &self.queries
    }

    pub fn queries_mut(&mut self) -> &mut girsa_note::Queries {
        &mut self.queries
    }

    /// Your chaburah folders (W27).
    #[must_use]
    pub fn collections(&self) -> &girsa_note::Collections {
        &self.collections
    }

    pub fn collections_mut(&mut self) -> &mut girsa_note::Collections {
        &mut self.collections
    }

    /// What the reader wrote about a sefer (A4), or the empty note.
    #[must_use]
    pub fn book_note(&self, slug: &str) -> &str {
        self.book_notes.note(slug)
    }

    /// Write the reader's own note about a sefer down.
    ///
    /// The note lives in the personal layer, never in the catalogue. It is
    /// saved before memory moves: an edit that will not save is not held in
    /// memory either, like the shelf's arrangement.
    ///
    /// # Errors
    ///
    /// If there is no such sefer, or the personal layer cannot be written.
    pub fn set_book_note(&mut self, slug: &str, note: &str) -> Result<(), ShelfError> {
        if self.work(slug).is_none() {
            return Err(ShelfError::NoSuchWork(slug.to_string()));
        }
        let mut next = self.book_notes.clone();
        next.set(slug, note);
        next.save(&self.personal)
            .map_err(|e| ShelfError::Refused(refuse(Code::ReadOnly, e)))?;
        self.book_notes = next;
        Ok(())
    }

    /// The four stores of your own layer, borrowed together (W27).
    ///
    /// Everything that is about *your layer* rather than about one store takes
    /// this. The four accessors above stay, because a caller that wants the
    /// marks wants the marks; what does not stay is four of them being passed
    /// in a row — `girsa_note::Tags::of` and `girsa_note::export` each took the
    /// full set positionally, from two call sites apiece, and a fifth store
    /// meant editing all six.
    #[must_use]
    pub fn layer(&self) -> girsa_note::Layer<'_> {
        girsa_note::Layer {
            notes: &self.notes,
            marks: &self.marks,
            queries: &self.queries,
            collections: &self.collections,
        }
    }

    /// The same four, to be written to — what taking somebody else's layer
    /// needs (`girsa_note::merge`).
    ///
    /// The four stores borrowed mutably at once, which is why this is one
    /// method and not four `_mut` accessors called in a row: those are four
    /// separate borrows of `self` and the merge wants all four alive together.
    pub fn layer_mut(&mut self) -> girsa_note::LayerMut<'_> {
        girsa_note::LayerMut {
            notes: &mut self.notes,
            marks: &mut self.marks,
            queries: &mut self.queries,
            collections: &mut self.collections,
        }
    }

    /// Write a note down, and put it on the shelf as a sefer.
    ///
    /// The catalogue entry goes into `works` here as well as onto the disk, so
    /// the note is openable, citable and namable in the link panel **in this
    /// session** rather than after a restart. The same thing
    /// [`Shelf::add_mine`] does for a file you dropped, and for the same
    /// reason: a sefer that exists on disk and not in the window is a sefer the
    /// reader was told about and cannot open.
    ///
    /// # Errors
    ///
    /// If the note says nothing, or your layer will not take it.
    pub fn write_note(&mut self, note: girsa_note::Note) -> Result<girsa_note::Note, ShelfError> {
        let work = note.work(&self.personal);
        let written = self
            .notes
            .write(note)
            .cloned()
            .map_err(|e| ShelfError::Refused(e.to_string()))?;
        match self.by_slug.get(&work.slug) {
            Some(i) => {
                if let Some(held) = self.works.get_mut(*i) {
                    *held = work;
                }
            }
            None => {
                self.by_slug.insert(work.slug.clone(), self.works.len());
                self.works.push(work);
            }
        }
        self.catalogue_changed();
        Ok(written)
    }

    /// Throw a note away: the file, the sefer, the catalogue line, and its
    /// seat in any folder that held it.
    ///
    /// Returns `None` when there is no such note; `Some(folders)` names the
    /// folders that had a member for this work taken out of them, so a caller
    /// with somewhere to say it can. The reconciliation used to not happen:
    /// deleting a note left every folder holding it as a bare slug for a work
    /// that no longer existed (the audit's F6).
    ///
    /// The link repairs and drawn edges naming this work are **deliberately
    /// not** touched — they are statements you made, and `Repairs::orphans`
    /// reports what they now name nothing.
    ///
    /// # Errors
    ///
    /// If your layer will not write.
    pub fn forget_note(&mut self, name: &str) -> Result<Option<Vec<String>>, ShelfError> {
        let Some(slug) = self.notes.get(name).map(|note| note.slug.clone()) else {
            return Ok(None);
        };
        let gone = self
            .notes
            .remove(name)
            .map_err(|e| ShelfError::Refused(e.to_string()))?;
        if gone {
            // The catalogue in memory is a `Vec` with an index over it, so a
            // work is taken out by rebuilding the index rather than by leaving
            // a hole every later slug would point past.
            self.works.retain(|work| work.slug != slug);
            self.catalogue_changed();
            self.by_slug = self
                .works
                .iter()
                .enumerate()
                .map(|(i, w)| (w.slug.clone(), i))
                .collect();
            self.commentaries = HashMap::new();
            for (i, work) in self.works.iter().enumerate() {
                for base in &work.commentary_on {
                    self.commentaries
                        .entry(base.slug.clone())
                        .or_default()
                        .push(i);
                }
            }
        }
        // After the catalogue work, so a folder prune that fails does not leave
        // the shelf half-said about whether the note is gone.
        let tidied = self
            .collections_mut()
            .without_work(&slug)
            .map_err(|e| ShelfError::Refused(e.to_string()))?;
        Ok(Some(if gone { tidied } else { Vec::new() }))
    }

    /// Forget one saved query, and its seat in any folder that held it.
    ///
    /// Same shape as [`Shelf::forget_note`]: `None` when there is no such
    /// query, otherwise the folders a dangling member was taken out of.
    ///
    /// # Errors
    ///
    /// If your layer will not write.
    pub fn forget_query(&mut self, name: &str) -> Result<Option<Vec<String>>, ShelfError> {
        if self.queries().get(name).is_none() {
            return Ok(None);
        }
        let gone = self
            .queries_mut()
            .remove(name)
            .map_err(|e| ShelfError::Refused(e.to_string()))?;
        let tidied = self
            .collections_mut()
            .without_query(name)
            .map_err(|e| ShelfError::Refused(e.to_string()))?;
        Ok(Some(if gone { tidied } else { Vec::new() }))
    }

    /// Say what a scan's pages are, and write it down.
    ///
    /// # Errors
    ///
    /// If the personal layer will not take it. The mapping was checked when it
    /// was declared — a `Paging` that exists is one that has been checked.
    pub fn declare_paging(
        &mut self,
        slug: &str,
        paging: girsa_scan::Paging,
    ) -> Result<(), ShelfError> {
        self.scans
            .declare(slug, paging)
            .map_err(|e| ShelfError::Refused(e.to_string()))
    }

    /// Take a mapping back — better no mareh makom than a wrong one.
    ///
    /// # Errors
    ///
    /// If the personal layer will not write.
    pub fn forget_paging(&mut self, slug: &str) -> Result<bool, ShelfError> {
        self.scans
            .forget(slug)
            .map_err(|e| ShelfError::Refused(e.to_string()))
    }

    /// How much of them is being applied to what you read.
    #[must_use]
    pub fn showing(&self) -> Showing {
        self.showing
    }

    /// *Show as printed / show corrected* (spec.md §7.1). Costs a re-read of
    /// whatever is open, which is the caller's to do: this holds no text.
    pub fn set_showing(&mut self, showing: Showing) {
        self.showing = showing;
    }

    /// Take a correction and write it into your layer.
    ///
    /// # Errors
    ///
    /// If it changes nothing, claims letters another correction already claims,
    /// or the personal layer will not take it.
    pub fn fix(&mut self, patch: girsa_fix::Patch) -> Result<girsa_fix::Patch, ShelfError> {
        self.fixes
            .add(patch)
            .cloned()
            .map_err(|e| ShelfError::Refused(e.to_string()))
    }

    /// Take one back.
    ///
    /// # Errors
    ///
    /// If the personal layer will not write.
    pub fn unfix(&mut self, id: &girsa_fix::PatchId) -> Result<bool, ShelfError> {
        self.fixes
            .remove(id)
            .map_err(|e| ShelfError::Refused(e.to_string()))
    }

    /// Take somebody else's corrections (spec.md §7.1).
    ///
    /// # Errors
    ///
    /// If the file will not read, or ours will not write.
    pub fn take_fixes(&mut self, file: &Path) -> Result<girsa_fix::Merged, ShelfError> {
        self.fixes
            .merge(file)
            .map_err(|e| ShelfError::Refused(e.to_string()))
    }

    /// Which root a work's files are under.
    #[must_use]
    pub fn root_of(&self, work: &Work) -> &Path {
        match work.source {
            Source::Mine => &self.personal,
            Source::Sefaria | Source::Otzaria => &self.root,
        }
    }

    /// Put a file of yours on the shelf: a sefer, with permanent ids, in your
    /// own layer.
    ///
    /// # Errors
    ///
    /// If the file is of a kind nothing here reads, has nothing in it, or the
    /// personal layer will not take it. See [`import::mine::add`].
    pub fn add_mine(&mut self, file: &Path, title: Option<&str>) -> Result<String, ShelfError> {
        let added = read_mine(&self.personal, file, title)?;
        Ok(self.took_mine(added))
    }

    /// Record a work [`read_mine`] has already written into your layer.
    ///
    /// The cheap half of [`add_mine`](Shelf::add_mine): three in-memory writes
    /// and a rebuild of the two derived tables. Nothing here touches the disk,
    /// which is the point — see [`read_mine`] for the argument.
    pub fn took_mine(&mut self, added: import::ImportedWork) -> String {
        let slug = added.work.slug.clone();
        self.by_slug.insert(slug.clone(), self.works.len());
        self.works.push(added.work);
        self.catalogue_changed();
        slug
    }

    /// An existing sefer with the same normalised title as an incoming one
    /// (G10/A8). A warning only: two catalogue entries are kept and the reader
    /// decides; this answers *would a reader read these as one sefer*.
    #[must_use]
    pub fn looks_like_duplicate(&self, incoming: &Work) -> Option<&Work> {
        let key = |text: &str| -> String {
            girsa_hebrew::normalize(text)
                .to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric())
                .collect()
        };
        let he = key(&incoming.he_title);
        let en = key(&incoming.en_title);
        if he.is_empty() && en.is_empty() {
            return None;
        }
        self.works.iter().find(|work| {
            (!he.is_empty() && key(&work.he_title) == he)
                || (!en.is_empty() && key(&work.en_title) == en)
        })
    }

    /// The seforim worth opening in the column beside this one, best first.
    ///
    /// Two sources, and they are different kinds of claim. A **declaration** is
    /// the corpus saying *this is a commentary on that* — Sefaria states it on
    /// the schema of all 5,436 of them. An **edge count** is only "these two
    /// are joined 815 times", which is worth offering and is not the same
    /// thing, so the two are marked apart rather than merged into one ranking a
    /// reader cannot see into.
    #[must_use]
    pub fn companions(&self, slug: &str) -> Vec<Companion> {
        let mut out: Vec<Companion> = Vec::new();
        let mut seen: HashMap<&str, usize> = HashMap::new();

        // The works that declare **this** one as their base: mefarshim on what
        // you are reading.
        let mut declared: Vec<(&Work, Option<Related>)> = self
            .commentaries
            .get(slug)
            .into_iter()
            .flatten()
            .filter_map(|i| self.works.get(*i))
            .map(|work| (work, self.related(&work.slug, slug, 0)))
            .collect();
        // And the other direction: what you are reading may itself be the
        // commentary, in which case the sefer to put beside it is its base.
        //
        // **Its base, and named as such.** Both directions used to arrive as
        // `declared: true` and the window prints `פירוש` from that field, so
        // opening Onkelos offered Bereshis as a commentary on it. It is the
        // opposite claim, it is still the right sefer to offer, and
        // `Related::Base` is the difference.
        if let Some(work) = self.work(slug) {
            declared.extend(
                work.commentary_on
                    .iter()
                    .filter_map(|b| self.work(&b.slug))
                    .map(|base| (base, Some(Related::Base))),
            );
        }
        for (work, stands) in declared {
            if seen.insert(work.slug.as_str(), out.len()).is_some() {
                continue;
            }
            out.push(Companion {
                slug: work.slug.clone(),
                he_title: work.he_title.clone(),
                en_title: work.en_title.clone(),
                links: 0,
                stands,
            });
        }

        for joined in self.linked.get(slug).into_iter().flat_map(|c| &c.with) {
            let (other, count) = (&joined.slug, &joined.edges);
            if let Some(at) = seen.get(other.as_str()) {
                if let Some(existing) = out.get_mut(*at) {
                    existing.links = *count;
                }
                continue;
            }
            let Some(work) = self.work(other) else {
                continue;
            };
            seen.insert(work.slug.as_str(), out.len());
            // The question `mefarshim::Marks::of` asks, asked here too. This
            // used to be `declared: false` flat, so a mefaresh the corpus places
            // by its shelf rather than by a `commentary_on` field — the Beit
            // Yosef on the Tur, and most of Otzaria's — was a counted link in
            // the picker and a full mefaresh in the tick-list behind it.
            let stands = self.related(&work.slug, slug, *count);
            out.push(Companion {
                slug: work.slug.clone(),
                he_title: work.he_title.clone(),
                en_title: work.en_title.clone(),
                links: *count,
                stands,
            });
        }

        // Stated relationships first, then by how much joins them — and within
        // that, **in the order the seforim are printed in**. Rashi on Bereshis
        // before Rashi on Shemos, because a rishon's five volumes are a sequence
        // and `a.slug.cmp(&b.slug)` made them an alphabet.
        //
        // Decorated rather than looked up inside the comparator: `sort_by` calls
        // it O(n log n) times and each lookup is a hash and a clone.
        let mut decorated: Vec<(&[i32], Companion)> = out
            .into_iter()
            .map(|row| {
                let order: &[i32] = self.work(&row.slug).map_or(&[], |w| w.order.as_slice());
                (order, row)
            })
            .collect();
        decorated.sort_by(|(a_order, a), (b_order, b)| {
            b.related()
                .cmp(&a.related())
                .then(b.links.cmp(&a.links))
                .then_with(|| match (a_order.is_empty(), b_order.is_empty()) {
                    (false, true) => std::cmp::Ordering::Less,
                    (true, false) => std::cmp::Ordering::Greater,
                    _ => a_order.cmp(b_order),
                })
                .then_with(|| a.he_title.cmp(&b.he_title))
                .then_with(|| a.slug.cmp(&b.slug))
        });
        decorated.into_iter().map(|(_, row)| row).collect()
    }

    /// How many seforim are joined to this one, and how many of those the
    /// companions cache kept.
    ///
    /// `(kept, joined)`. They differ where `girsa-companions` cut the list at
    /// its `PER_WORK` — Berakhot is joined to about 1,600 works and the cache
    /// keeps 200 — and until the cut was recorded in the file, **nothing could
    /// tell a truncated list from a complete one**. The run printed the total
    /// to stdout and a reader who never ran it saw a list that stopped.
    ///
    /// `(0, 0)` where there is no cache at all, which is a third answer and not
    /// the same as *joined to nothing*: see `girsa_link::inbound::built`.
    #[must_use]
    pub fn joins(&self, slug: &str) -> (usize, usize) {
        self.linked
            .get(slug)
            .map_or((0, 0), |c| (c.with.len(), c.joined))
    }

    /// What a work's schema calls the parts of its address (see
    /// [`girsa_corpus::sections`]).
    ///
    /// Read once per work and kept. Empty for a work with no schema and for one
    /// whose schema says nothing, both of which leave every address printed
    /// exactly as it is printed now.
    #[must_use]
    pub fn sections(&self, slug: &str) -> std::sync::Arc<Sections> {
        // Two short holds with the file read between them, rather than one
        // hold across it. Two callers racing on the same work both read it and
        // the second overwrites the first with an identical answer, which
        // costs one wasted read and never blocks.
        if let Some(found) = self
            .sections
            .lock()
            .ok()
            .and_then(|held| held.get(slug).map(std::sync::Arc::clone))
        {
            return found;
        }
        // **A name this shelf does not have is not held.** This shelf grows:
        // `add_mine` and `write_note` put a sefer on it in the middle of a
        // session, which is the whole point of them. An empty answer cached for
        // the slug before the file arrived would keep the margin of that sefer
        // unnamed until a restart, and it is the sefer the reader just added
        // and is looking at (issue #58).
        let Some(work) = self.work(slug).cloned() else {
            return std::sync::Arc::new(Sections::default());
        };
        let read = std::sync::Arc::new(
            Open::new(work.clone(), Vec::new())
                .with_sections_from(self.root_of(&work))
                .sections,
        );
        if let Ok(mut held) = self.sections.lock() {
            held.insert(slug.to_string(), std::sync::Arc::clone(&read));
        }
        read
    }

    /// Where the stored names of a work's places lead now, without opening it.
    ///
    /// For the far end of a link (#45): the row names a place in a sefer that
    /// is usually not open, under the name it had when the row was written.
    /// The answer is the work's `redirects.jsonl` and the ids of its segments,
    /// and neither needs its text parsed.
    ///
    /// The ids are in `segments.jsonl`, which is the text, so the file is read
    /// whole. That is paid once for a work and kept, and asked again only when
    /// the file has been written since: one `stat` for each far work of a
    /// panel, where reading would be megabytes for each on every line.
    ///
    /// Empty, and not kept, for a work that is not on the shelf or whose file
    /// will not read. Every name then stays as it was stored.
    #[must_use]
    pub fn moves(&self, slug: &str) -> std::sync::Arc<Moves> {
        let Some(work) = self.work(slug) else {
            return std::sync::Arc::default();
        };
        let root = self.root_of(work);
        let file = import::work_dir(root, slug).join("segments.jsonl");
        let Some(stamp) = std::fs::metadata(&file)
            .ok()
            .and_then(|meta| Some((meta.modified().ok()?, meta.len())))
        else {
            return std::sync::Arc::default();
        };
        if let Some(found) = self.moves.lock().ok().and_then(|held| {
            held.get(slug)
                .filter(|(read_at, _)| *read_at == stamp)
                .map(|(_, moves)| std::sync::Arc::clone(moves))
        }) {
            return found;
        }
        let (Ok(redirects), Ok(live)) = (
            import::redirects_of(root, slug),
            import::ordered_ids(root, slug),
        ) else {
            return std::sync::Arc::default();
        };
        let read = std::sync::Arc::new(Moves::read(&redirects).over(live));
        if let Ok(mut held) = self.moves.lock() {
            held.insert(slug.to_string(), (stamp, std::sync::Arc::clone(&read)));
        }
        read
    }

    /// How much of `other`'s order `slug` keeps, as `girsa-companions` counted
    /// it.
    ///
    /// `Keeping::unknown()` where there is no cache, where the pair fell outside
    /// it, or where the cache predates the field — all three of which mean *the
    /// corpus does not say*, which is what that value is.
    #[must_use]
    pub fn keeping(&self, slug: &str, other: &str) -> girsa_corpus::taxonomy::Keeping {
        self.linked
            .get(slug)
            .and_then(|c| c.with.iter().find(|j| j.slug == other))
            .map_or_else(girsa_corpus::taxonomy::Keeping::unknown, |j| j.keeping)
    }

    /// How `commentary` stands to `base`, where the corpus can say.
    ///
    /// The one predicate. `girsa_corpus::taxonomy::stands` says so in its own
    /// doc comment — *"this is the question W43's tick-list, and anything else
    /// that says these are the mefarshim on this sefer, has to ask"* — and two
    /// of the three things that say it were not asking.
    ///
    /// The alignment comes from this work's own row in the companion cache —
    /// how many of **its** simanim the other sefer's addresses agree with. Read
    /// from `commentary`'s row and not from `base`'s, because the two rows hold
    /// the same pair counted from opposite ends and `settled` is asking about
    /// the first of its two arguments.
    #[must_use]
    pub fn related(&self, commentary: &str, base: &str, edges: usize) -> Option<Related> {
        let keeping = self.keeping(commentary, base);
        let (Some(commentary), Some(base)) = (self.work(commentary), self.work(base)) else {
            return None;
        };
        match girsa_corpus::taxonomy::settled(commentary, base, edges, keeping) {
            girsa_corpus::taxonomy::Stands::On => Some(Related::On),
            girsa_corpus::taxonomy::Stands::Alongside => Some(Related::Alongside),
            _ => None,
        }
    }

    /// Seforim whose title matches what has been typed, best first.
    ///
    /// Matched through [`girsa_hebrew::normalize`], so `שועה` finds
    /// `שולחן ערוך, אורח חיים` and a gershayim never has to be typed the way
    /// the corpus happens to spell it (W2's sibling rule: nothing here compares
    /// two Hebrew strings with `==`).
    #[must_use]
    pub fn search(&self, query: &str, limit: usize) -> Vec<&Work> {
        let needle = girsa_hebrew::normalize(query);
        if needle.is_empty() {
            return Vec::new();
        }
        // Once per keystroke, not once per work. Both of these used to be
        // inside the loop below — `query.to_lowercase()` 7,189 times for one
        // keypress, and `normalize` over every title in the catalogue.
        let lower = query.to_lowercase();
        let bare_needle = without_matres(&needle);
        let titles = self.titles();
        let mut hits: Vec<(u8, usize, &Work)> = Vec::new();
        for (at, work) in self.works.iter().enumerate() {
            let Some((he, bare, en)) = titles.get(at) else {
                continue;
            };
            let (he, bare, en) = (he.as_str(), bare.as_str(), en.as_str());
            // Rank by where the match is, not by how long the title is: a
            // reader typing `ברכות` wants Berakhot, not the forty seforim with
            // it somewhere in the middle of their name.
            //
            // Then the same three again over the **skeleton**, so a reader who
            // spells it chaser still finds it — see [`without_matres`]. Below
            // the literal three and never above them: somebody who typed the
            // spelling the sefer uses should not be shown a near-miss first.
            let rank = if he == needle || en == lower {
                0
            } else if he.starts_with(&needle) || en.starts_with(&lower) {
                1
            } else if he.contains(&needle) || en.contains(&lower) {
                2
            } else if bare == bare_needle {
                3
            } else if bare.starts_with(&bare_needle) {
                4
            } else if bare.contains(&bare_needle) {
                5
            } else {
                continue;
            };
            hits.push((rank, work.he_title.chars().count(), work));
        }
        hits.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then(a.1.cmp(&b.1))
                .then(a.2.slug.cmp(&b.2.slug))
        });
        hits.into_iter().take(limit).map(|(_, _, w)| w).collect()
    }

    /// The catalogue's titles in the form [`Shelf::search`] compares against,
    /// normalized once.
    fn titles(&self) -> &[(String, String, String)] {
        self.titles.get_or_init(|| {
            self.works
                .iter()
                .map(|work| {
                    let he = girsa_hebrew::normalize(&work.he_title);
                    let bare = without_matres(&he);
                    (he, bare, work.en_title.to_lowercase())
                })
                .collect()
        })
    }

    /// The catalogue changed, so everything derived from it has to be.
    ///
    /// Called wherever `works` is, which is the same four places `by_slug` is
    /// maintained — they have to move together or the search box ranks a sefer
    /// by another sefer's name, and the bookcase draws a sefer on a shelf it is
    /// no longer on.
    fn catalogue_changed(&mut self) {
        self.titles = std::sync::OnceLock::new();
        self.shipped = taxonomy::Shipped::of(&self.works);
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    #[must_use]
    pub fn personal(&self) -> &Path {
        &self.personal
    }

    /// Anything wrong with the personal layer the reader should be told.
    #[must_use]
    pub fn trouble(&self) -> Option<&str> {
        self.trouble.as_deref()
    }

    /// The shelf as it is browsed: the shipped taxonomy with your edits on top.
    #[must_use]
    pub fn tree(&self) -> Vec<Branch> {
        taxonomy::tree(&self.works, &self.arrangement, &self.shipped)
    }

    /// The seforim standing on one shelf — not the ones on the shelves under
    /// it, which is what makes browsing a walk rather than a dump.
    ///
    /// **In the order they are printed in**, not in the order their names sort.
    /// This was `a.he_title.cmp(&b.he_title)`, and it is the reader's first
    /// complaint: *"it sorts sefarim in categories by name, not by true
    /// order."* A shelf of the Chumash came back
    /// *במדבר · בראשית · דברים · ויקרא · שמות*. What the corpus says comes first
    /// ([`Work::by_order`]); what the reader has dragged into place comes before
    /// even that, because they said so.
    #[must_use]
    pub fn works_on(&self, key: &str) -> Vec<&Work> {
        let mut on: Vec<&Work> = self
            .works
            .iter()
            .filter(|w| taxonomy::shelf_key_of(w, &self.arrangement, &self.shipped) == key)
            .collect();
        self.in_printed_order(key, &mut on);
        on
    }

    /// Put the seforim standing on one shelf in the order that shelf shows them.
    fn in_printed_order(&self, key: &str, on: &mut [&Work]) {
        let placed = |slug: &str| {
            self.arrangement
                .order
                .get(key)
                .and_then(|order| order.iter().position(|k| k == slug))
                .unwrap_or(usize::MAX)
        };
        on.sort_by(|a, b| {
            placed(&a.slug)
                .cmp(&placed(&b.slug))
                .then_with(|| Work::by_order(a, b))
        });
    }

    /// Every sefer with the shelves it stands under, outermost first, named as
    /// [`Self::tree`] names them.
    ///
    /// **In the order the bookcase is read**: down the tree, and on each shelf
    /// its own seforim, in the order [`Self::works_on`] gives them, before the
    /// shelves under it. The catalogue's order is the order of a file; this is
    /// the order a reader walks.
    ///
    /// Read off the tree and not worked out beside it, so a shelf in a
    /// hand-edited loop is at the top here because it is at the top there. A
    /// sefer whose shelf the tree does not hold comes last, with no shelves,
    /// rather than not at all.
    #[must_use]
    pub fn standing(&self) -> Vec<(&Work, Vec<String>)> {
        let mut on: BTreeMap<String, Vec<&Work>> = BTreeMap::new();
        for work in &self.works {
            on.entry(taxonomy::shelf_key_of(
                work,
                &self.arrangement,
                &self.shipped,
            ))
            .or_default()
            .push(work);
        }
        let mut out = Vec::with_capacity(self.works.len());
        for root in &self.tree() {
            self.stand(root, &[], &mut on, &mut out);
        }
        out.extend(on.into_values().flatten().map(|work| (work, Vec::new())));
        out
    }

    /// One shelf of [`Self::standing`]: its seforim, then the shelves under it.
    ///
    /// The gathered-seforim child is not a level. Its key is its parent's, and
    /// the seforim in it stand on the parent, which has already listed them.
    fn stand<'a>(
        &'a self,
        branch: &Branch,
        above: &[String],
        on: &mut BTreeMap<String, Vec<&'a Work>>,
        out: &mut Vec<(&'a Work, Vec<String>)>,
    ) {
        if branch.loose {
            return;
        }
        let mut path = above.to_vec();
        path.push(branch.title.clone());
        if let Some(mut here) = on.remove(&branch.key) {
            self.in_printed_order(&branch.key, &mut here);
            out.extend(here.into_iter().map(|work| (work, path.clone())));
        }
        for child in &branch.children {
            self.stand(child, &path, on, out);
        }
    }

    #[must_use]
    pub fn arrangement(&self) -> &Arrangement {
        &self.arrangement
    }

    /// Where the corpus files each sefer — the shipped half of the shelf,
    /// worked out once for the whole catalogue.
    #[must_use]
    pub fn shipped(&self) -> &taxonomy::Shipped {
        &self.shipped
    }

    /// Where the arrangement is kept.
    #[must_use]
    pub fn arrangement_path(&self) -> PathBuf {
        self.personal.join("shelf.json")
    }

    /// Change the arrangement and write it down.
    ///
    /// Every edit goes through here so that **one** function knows the file is
    /// under `personal/` — nothing in this module is allowed to write into the
    /// corpus, and a second place that saved would be the place that one day
    /// did.
    ///
    /// # Errors
    ///
    /// If the edit is refused (a shelf inside itself), or the personal layer
    /// cannot be written. An edit that will not save is **not** applied in
    /// memory either: a shelf that rearranges itself back at the next restart
    /// is worse than one that says it could not.
    pub fn edit(
        &mut self,
        change: impl FnOnce(&mut Arrangement) -> Result<(), Refused>,
    ) -> Result<(), ShelfError> {
        let mut next = self.arrangement.clone();
        change(&mut next).map_err(|e| ShelfError::Refused(e.to_string()))?;
        next.save(&self.arrangement_path())
            .map_err(|source| ShelfError::Io {
                path: self.arrangement_path().display().to_string(),
                source,
            })?;
        self.arrangement = next;
        Ok(())
    }
}

/// One catalogue file, as works, and the lines that would not read.
///
/// A record that will not parse is skipped rather than fatal: one unreadable
/// line should cost one sefer, not the library. But it is never skipped
/// *quietly*. This file decides which seforim exist at all, so a torn write or
/// a half-finished import removing one has to be as loud as a correction that
/// will not read — the bar every other loader in [`Shelf::open`] already meets.
///
/// spec.md §5 is the promise being kept here: *"Nothing is ever missing, and
/// 'is it in there?' stops being a question you have to think about."* A
/// silently dropped line makes that question worth thinking about again.
fn catalogue(path: &Path, body: &str) -> (Vec<Work>, Vec<String>) {
    let mut works = Vec::new();
    let mut trouble = Vec::new();
    for (n, line) in body.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<Work>(line) {
            Ok(work) => works.push(work),
            Err(e) => trouble.push(format!(
                "{}: line {} is not a work: {e}",
                path.display(),
                n + 1
            )),
        }
    }
    (works, trouble)
}

/// A sefer with its text, ready to be read and to be lined up against another.
///
/// **The text here is corrected text** (W20). Your patches are applied when the
/// sefer is opened, so everything downstream of a pane — the words on the page,
/// a quote copied to Ksav, a citation regenerated from a ref — is the sefer as
/// you have it rather than as it was scanned. What was printed is kept beside
/// it for the segments that have a correction, because *show as printed* is
/// half of what the overlay is for.
#[derive(Debug, Clone)]
pub struct Open {
    pub work: Work,
    pub segments: Vec<Segment>,
    /// Segment → what it says on disk, for the segments a correction touched.
    /// Empty for a sefer you have never corrected, which is nearly all of them.
    printed: HashMap<SegmentId, String>,
    /// Segment → what was done to it, for marking the page.
    corrections: HashMap<SegmentId, girsa_fix::Corrected>,
    /// This work alone, addressed. Reused from the link importer rather than
    /// written again: a second implementation of "which segments does this
    /// address name" would drift from the one the graph was built with, and
    /// the panes would disagree with the links.
    index: SegmentIndex,
    /// Segment → where it sits in reading order.
    ///
    /// A `BTreeMap` and deliberately not a `HashMap`. [`SegmentId`]'s `Ord` is
    /// work then **ordinal** and its `Hash` also takes in the section path, so a
    /// hashed lookup answers *is there a segment at this address with this
    /// name*, which is one question too many: the path is descriptive and the
    /// ordinal is the durable name (see [`SegmentId::path`]). An anchor written
    /// down before upstream re-sectioned a work carries the old address, and a
    /// hashed map says that place is not here.
    ///
    /// It was also, until [`Standing`], quietly deciding what counts as *live* —
    /// so the parent of a se'if upstream had inserted looked absent, and the
    /// new se'if inherited every link, note and highlight on the line above it.
    position: BTreeMap<SegmentId, usize>,
    /// Names this work no longer has live, and where the importer said the
    /// words went — `redirects.jsonl`, read back (spec.md §3).
    ///
    /// Empty for a work nothing has ever re-segmented or cut, which is most of
    /// them. It is here rather than looked up per lookup because the failure it
    /// guards against is a link, a correction or a citation in somebody's Ksav
    /// document quietly resolving to nothing after a corpus update.
    redirects: BTreeMap<SegmentId, Vec<SegmentId>>,
    /// The same table read backwards: a live name, and the dead ones that lead
    /// to it.
    ///
    /// `redirects` answers *where did these words go*, which is what the reading
    /// pane asks when a stale id has to find text. Standing on a line and asking
    /// *what was this called before* is the other direction, and it is the one
    /// every anchored thing needs — a link, a note, a highlight and a folder are
    /// all stored under the name the place had when they were written. Derived
    /// once here rather than by scanning the table per question, because the
    /// links panel asks it against every edge in a shard.
    redirected_from: BTreeMap<SegmentId, Vec<SegmentId>>,
    /// For a scan, what the reader has said its pages are called (W25).
    ///
    /// # Why an address of a scan is read through this and not through `index`
    ///
    /// A scan's segments are addressed by the **file's** page: page 47 of the
    /// PDF is `47`. What is printed on that page is a different number — the
    /// sefer's own, once the front matter is off — and for a scan numbered by
    /// page the two are both plain numbers. So `girsa:user/x/41` means
    /// *printed page 41* to the viewer and *file page 41* to the index, and on
    /// a real scan those are seven pages apart with nothing anywhere saying
    /// which was meant. Two answers for one ref is the silent wrongness this
    /// project is arranged against, and it was found by running the tool
    /// against a real PDF rather than by a test.
    ///
    /// So once a reader declares what the pages are called, **that is what an
    /// address of this sefer means**, here and everywhere. A page the mapping
    /// does not cover is then not reachable by ref, which is the honest
    /// answer — the reader has said the sefer starts on page 7, and the shaar
    /// blatt is not a place in it. It is still reachable, still noteable and
    /// still linkable by its **permanent id**, which no mapping ever moves.
    paging: Option<girsa_scan::Paging>,
    /// What this work's schema calls the parts of its address, for the works
    /// whose `he_sections` is empty because their schema branches.
    ///
    /// Read once, here, because the margin of every drawn line asks for it and
    /// re-reading a JSON file four hundred times to draw a screen is not a
    /// margin, it is a defect. Empty for the flat works, which is most of them,
    /// and for everything Otzaria imported, which has no schema at all — and
    /// empty changes nothing, so this is invisible until it is needed. See
    /// `girsa_corpus::sections` and `sending::printed_address_in`.
    sections: Sections,
}

impl Open {
    #[must_use]
    pub fn new(work: Work, segments: Vec<Segment>) -> Self {
        Self::built(work, segments)
    }

    /// The same, with your corrections applied.
    ///
    /// **Prefer [`Open::corrected_by`]**, which runs after
    /// [`Open::redirected_by`] and so can find a correction written under a
    /// name upstream has since moved. This constructor is what a caller with no
    /// redirect table has, and it is the shape every test and `girsa-read` want.
    #[must_use]
    pub fn corrected(
        work: Work,
        segments: Vec<Segment>,
        fixes: &girsa_fix::Layer,
        showing: Showing,
    ) -> Self {
        Self::new(work, segments).corrected_by(fixes, showing)
    }

    /// Apply your corrections to a sefer that already knows its own redirects.
    ///
    /// # Why this is a step and not a constructor argument
    ///
    /// It used to be one, and that was the bug. `Open::corrected` ran **before**
    /// `redirected_by`, so the layer was applied against a work that did not yet
    /// know which of its names were dead — and `girsa_fix::Layer::apply` looked
    /// its patches up by **exact id** anyway, which is the only one of this
    /// codebase's four re-anchoring predicates that is not `Standing`.
    ///
    /// Both halves had to move: a correction written against `#32` before B12
    /// cut it into `#32.1` and `#32.2` is stored under a name that is no longer
    /// a segment, and `by_segment.get(&id)` was never going to find it. Worse
    /// than a wrong answer — a *silent* one, because `apply` reports a patch
    /// whose letters it cannot find, and this one was never looked up.
    #[must_use]
    pub fn corrected_by(mut self, fixes: &girsa_fix::Layer, showing: Showing) -> Self {
        if !fixes.touches(&self.work.slug) {
            return self;
        }
        // Whether anything under these corrections has moved at all.
        //
        // `Standing::derived` allocates a set and walks the ancestry for every
        // segment it is asked about, and `corrected_by` asks about all of
        // them: 18,120 of them on Mishnah Berurah, twice per correction, to
        // discover 18,120 times that a place answers to its own name. Measured
        // at 16,000 corrections it was 3.6 seconds of the three-second budget
        // in spec.md §7.5 — the guardrail failing over the machinery that
        // exists to keep it honest.
        //
        // Two cheap questions answer it for the whole work at once: is every
        // corrected name still a segment, and was anything redirected here.
        // When both are no — which is every work on a shelf nothing has
        // re-segmented — `Standing::derived` would return `{id}` every time
        // and `apply_at` is `apply`. Nothing is skipped: the day either
        // becomes yes, the walk comes back for the whole work.
        let moved = fixes
            .names_in(&self.work.slug)
            .any(|name| !self.position.contains_key(name))
            || self
                .redirected_from
                .keys()
                .any(|name| name.work() == self.work.slug);
        // The ids first: `standing` reads `self.position`, so the walk has to
        // see the whole work before it can tell a cut from an insertion.
        let ids: Vec<SegmentId> = self.segments.iter().map(|s| s.id.clone()).collect();
        for (at, id) in ids.iter().enumerate() {
            let standing = moved.then(|| self.standing(id));
            let Some(segment) = self.segments.get_mut(at) else {
                continue;
            };
            let corrected = match &standing {
                Some(standing) => fixes.apply_at(standing, &segment.text, showing),
                None => fixes.apply(id, &segment.text, showing),
            };
            if corrected.is_untouched() {
                continue;
            }
            self.printed.insert(
                id.clone(),
                std::mem::replace(&mut segment.text, corrected.text.clone()),
            );
            self.corrections.insert(id.clone(), corrected);
        }
        self
    }

    #[must_use]
    fn built(work: Work, segments: Vec<Segment>) -> Self {
        let printed = HashMap::new();
        let corrections = HashMap::new();
        let mut index = SegmentIndex::default();
        index.insert(
            work.slug.clone(),
            WorkSegments::from_segments(segments.iter().map(|s| (s.id.path(), s.id.ordinal()))),
        );
        let position = segments
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id.clone(), i))
            .collect();
        Self {
            work,
            segments,
            printed,
            corrections,
            index,
            position,
            redirects: BTreeMap::new(),
            redirected_from: BTreeMap::new(),
            paging: None,
            sections: Sections::default(),
        }
    }

    /// Read this work's schema for what it calls the parts of its address.
    ///
    /// The finding and the two tries the path needs are both in
    /// [`Sections::beside`], which is where the citation bar reads the same
    /// schema from — one reader of a relative path, not two.
    #[must_use]
    pub fn with_sections_from(mut self, root: &Path) -> Self {
        self.sections = Sections::beside(root, self.work.schema.as_deref());
        self
    }

    /// What this work's schema calls the parts of its address.
    #[must_use]
    pub const fn sections(&self) -> &Sections {
        &self.sections
    }

    /// The same, told where the names this work no longer has live went.
    ///
    /// Set by [`Shelf::read`] from what `read_back` found beside the segments,
    /// and by nothing else — what an id of a sefer resolves to may be decided in
    /// one place.
    #[must_use]
    pub fn redirected_by(mut self, redirects: &[girsa_corpus::import::Redirect]) -> Self {
        self.redirects = redirects
            .iter()
            .filter(|row| !row.to.is_empty())
            .map(|row| (row.from.clone(), row.to.clone()))
            .collect();
        // And the same rows the other way up. A `Why::Gone` row has nowhere to
        // point and so appears in neither map — an anchor on it names no words
        // here, which is the honest answer and not the same as an id nobody
        // minted.
        // Keyed the same way, and for the same reason: a redirect row names
        // the place by the address it had *then*, and the ordinal is what makes
        // the two records one place.
        //
        // The inversion itself is `girsa_corpus`'s, beside the `Standing` it is
        // half the evidence for. It was written here and nowhere else until the
        // indexer needed the same table to apply your corrections at build time
        // (W20), and two copies of *which dead names lead here* is exactly the
        // kind of pair that drifts silently.
        self.redirected_from = girsa_corpus::standing::redirected_here(redirects);
        self
    }

    /// The place at `id`, under every name those words have carried.
    ///
    /// The one derivation of [`Standing`], because this is the one place that
    /// holds both halves of the evidence: which names are still segments on disk
    /// (so a dotted name can be told from a cut apart from an insertion), and
    /// `redirects.jsonl` (so a name upstream moved can be followed back). Every
    /// consumer that used to ask [`SegmentId::covers`] asks this instead.
    #[must_use]
    pub fn standing(&self, id: &SegmentId) -> Standing {
        Standing::derived(
            id,
            |name| self.position.contains_key(name),
            |name| self.redirected_from.get(name).cloned().unwrap_or_default(),
        )
    }

    /// Whether `at` is something `ancestor` was carved into, rather than
    /// something merely inserted below it.
    ///
    /// A cut deletes its parent, so a name still on the shelf between the two
    /// means these words were never the ancestor's — see [`Standing`]. Walked
    /// rather than prefix-tested for exactly that reason.
    fn carved_from(&self, ancestor: &SegmentId, at: &SegmentId) -> bool {
        let mut rung = at.parent();
        while let Some(up) = rung {
            if up == *ancestor {
                return true;
            }
            if self.position.contains_key(&up) {
                return false;
            }
            rung = up.parent();
        }
        false
    }

    /// The same, knowing what the reader has said this scan's pages are called.
    ///
    /// Set by [`Shelf::read`] for a scan with a mapping, and by nothing else:
    /// what an address of a sefer means may be decided in one place.
    #[must_use]
    pub fn paged_by(mut self, paging: girsa_scan::Paging) -> Self {
        self.paging = Some(paging);
        self
    }

    #[must_use]
    pub fn slug(&self) -> &str {
        &self.work.slug
    }

    /// What a segment says on disk — which is what it says on the page, unless
    /// a correction changed it.
    #[must_use]
    pub fn as_printed(&self, id: &SegmentId) -> &str {
        if let Some(printed) = self.printed.get(id) {
            return printed;
        }
        self.position_of(id)
            .and_then(|at| self.segments.get(at))
            .map_or("", |s| s.text.as_str())
    }

    /// What was done to a segment, for the window to mark.
    #[must_use]
    pub fn correction(&self, id: &SegmentId) -> Option<&girsa_fix::Corrected> {
        self.corrections.get(id)
    }

    /// How many segments of this sefer a correction touched.
    #[must_use]
    pub fn corrections(&self) -> usize {
        self.corrections.len()
    }

    /// Where a segment sits in reading order.
    ///
    /// An id that was **split** since it was written down resolves to the first of
    /// its children. spec.md §3's promise is that *"editing text cannot move an
    /// anchor"* and that *"splitting a segment mints a child ID rather than shifting
    /// seventeen thousand others"* — and `Ordinal::covers` is how that promise is
    /// kept, so anything looking a segment up has to ask it. Without this, cutting
    /// a 1.2 MB segment into places (B12) would silently orphan every citation,
    /// link, mark and correction that named the parent.
    ///
    /// Exact first, because that is every lookup in a corpus nothing has split.
    #[must_use]
    pub fn position_of(&self, id: &SegmentId) -> Option<usize> {
        if let Some(at) = self.position.get(id).copied() {
            return Some(at);
        }
        self.covered_by(id).first().copied()
    }

    /// Where every segment an id covers sits, in reading order.
    ///
    /// Itself, if it is live. The pieces it was cut into, if it was cut. Where
    /// the importer said the words went, if upstream re-segmented the work under
    /// it. Empty if it names nothing here — never the nearest thing.
    ///
    /// The three are tried in that order and it is the order of how much is
    /// known. An id that is live is a fact; being cut out of something is a fact
    /// about the shelf; a redirect is a judgement the importer recorded and can
    /// be read back and argued with. What is never done is picking the closest
    /// surviving segment, which would resolve cleanly to somebody else's words.
    ///
    /// Note the middle one is *cut out of*, not *descended from*. `#7.1` is what
    /// a cut of `#7` mints and also what upstream inserting a se'if after `#7`
    /// is named, and only the first is `#7`'s words — see
    /// [`girsa_corpus::standing`].
    #[must_use]
    pub fn covered_by(&self, id: &SegmentId) -> Vec<usize> {
        if let Some(at) = self.position.get(id).copied() {
            return vec![at];
        }
        let mut out: Vec<usize> = self
            .position
            .iter()
            .filter(|(live, _)| self.carved_from(id, live))
            .map(|(_, at)| *at)
            .collect();
        if out.is_empty() {
            out = self.redirected(id, 0);
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Follow `redirects.jsonl` for a name this work no longer has live.
    ///
    /// Chained, because two corpus updates can move the same words twice, and
    /// depth-capped for the same reason [`girsa_corpus::store::SegmentStore`]
    /// caps its own: a hand-edited overlay that built a cycle should cost the
    /// reader an empty answer, not a frozen window.
    fn redirected(&self, id: &SegmentId, depth: usize) -> Vec<usize> {
        // The fourth copy of `32`, and the one whose doc comment above already
        // pointed at `girsa_corpus::store::SegmentStore` for the reason. One
        // number now, in `girsa-ref`, which owns redirects.
        if depth > girsa_ref::MAX_REDIRECT_DEPTH {
            return Vec::new();
        }
        let Some(row) = self.redirects.get(id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for to in row {
            if let Some(at) = self.position.get(to).copied() {
                out.push(at);
                continue;
            }
            let covered: Vec<usize> = self
                .position
                .iter()
                .filter(|(live, _)| self.carved_from(to, live))
                .map(|(_, at)| *at)
                .collect();
            if covered.is_empty() {
                out.extend(self.redirected(to, depth + 1));
            } else {
                out.extend(covered);
            }
        }
        out
    }

    /// The segments an address names in this work, in reading order.
    ///
    /// Empty when the address names nothing here — never the nearest thing.
    #[must_use]
    pub fn at(&self, address: &Address) -> Vec<SegmentId> {
        // A scan whose pages the reader has named is addressed by those names
        // and not by the file's page numbers — see the field's note. What the
        // mapping does is turn one into the other; the lookup below is then the
        // same lookup every other sefer gets.
        let address = &match self.paging.as_ref() {
            Some(paging) => match paging.page_of(address, self.segments.len()) {
                Some(page) => Address::parse(&page.to_string()).unwrap_or_default(),
                None => return Vec::new(),
            },
            None => address.clone(),
        };
        // A chelek a person named in Hebrew is the slug the segments carry.
        // The resolver hands back `אורח חיים:1` and this sefer's ids say
        // `orach_chayim:1:1`, so without this every branch work on the shelf —
        // the Tur, the Arukh HaShulchan, the Shulchan Arukh HaRav — is
        // unreachable by typing its name. A work whose schema names no
        // sections is handed straight back, which is nearly all of them.
        let address = &self.sections.slugged(address);
        let path: Vec<String> = self.work.slug.split('/').map(str::to_string).collect();
        let Some(run) = self.index.resolve(&Ref::point(path, address.clone())) else {
            return Vec::new();
        };
        // The *first* of what the start covers and the *last* of what the end
        // covers, so an address naming a segment that has since been split names
        // all of its children rather than only the first one.
        let (Some(&from), to) = (
            self.covered_by(&run.first).first(),
            run.last
                .as_ref()
                .and_then(|l| self.covered_by(l).last().copied()),
        ) else {
            return Vec::new();
        };
        let to = to.unwrap_or_else(|| self.covered_by(&run.first).last().copied().unwrap_or(from));
        self.segments
            .get(from..=to)
            .map(|run| run.iter().map(|s| s.id.clone()).collect())
            .unwrap_or_default()
    }
}

/// The address of a segment, as an [`Address`].
///
/// A segment id's path is already canonical — the importer wrote it, and
/// [`SegmentId::is_well_formed`] holds — so this cannot fail on anything that
/// came off the shelf.
/// A name with its optional vowel-letters taken out, for matching.
///
/// # The sefer a reader could not find by typing its name
///
/// > *"The sefer search does not match שלחן ערוך to שולחן ערוך."*
///
/// One sefer, two spellings, and the difference is a `ו` that is a *mater
/// lectionis* — a consonant standing in for a vowel nobody wrote. Which of the
/// two an edition prints is an editorial habit; the catalogue has
/// `שולחן ערוך`, the reader typed the other, and a `contains` over the
/// normalized title matched nothing at all. It is the first thing anybody types
/// into that box.
///
/// `girsa_hebrew::ktiv` answers the same question for the search *index*, by
/// generating candidate spellings — right there, because the index has to match
/// exact terms. Here there are 7,189 short strings and one needle, so the
/// cheaper direction works: collapse both sides to the skeleton and compare
/// once.
///
/// # What counts as optional
///
/// A `ו` or `י` that is neither the first nor the last letter **of its word**,
/// which is `girsa_hebrew::ktiv::spellings`' own boundary rule and is stated
/// there: a leading `ו` is the conjunction, and a trailing `ו` or `י` is
/// usually a suffix that means something — `רבו` is *his teacher*, not a
/// misspelling of `רב`.
///
/// It is deliberately blunt. `דוד` and `דד` collapse together, and so will a
/// handful of other short pairs; that is why [`Shelf::search`] ranks every
/// skeleton match **below** every literal one. A reader who spelled it the way
/// the sefer does still sees the sefer first.
#[must_use]
pub fn without_matres(name: &str) -> String {
    // Interior is asked of the **neighbours**, not of an index into a word.
    // Splitting on non-letters and taking `len - 1` as the last position makes
    // the letter before a trailing space interior, so `רבו שלנו` lost the `ו`
    // this function's own header says it never touches.
    let letters: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(name.len());
    for (at, c) in letters.iter().enumerate() {
        let held = |n: Option<&char>| n.copied().is_some_and(girsa_hebrew::is_hebrew_letter);
        let interior = at > 0 && held(letters.get(at - 1)) && held(letters.get(at + 1));
        if interior && (*c == 'ו' || *c == 'י') {
            continue;
        }
        out.push(*c);
    }
    out
}

#[must_use]
pub fn address_of(id: &SegmentId) -> Address {
    Address::parse(&id.address()).unwrap_or_default()
}

/// `corpus/links/companions.jsonl`, if `girsa-companions` has written it.
fn read_companions(root: &Path) -> HashMap<String, Companions> {
    #[derive(serde::Deserialize)]
    struct Row {
        work: String,
        /// How many works were joined to this one before `PER_WORK` cut the
        /// list. Absent in a file written before the field existed, in which
        /// case the list is taken at face value — which is what every reader of
        /// this file did unconditionally, over a cut nothing recorded.
        #[serde(default)]
        joined: Option<usize>,
        with: Vec<Pair>,
    }
    #[derive(serde::Deserialize)]
    struct Pair {
        slug: String,
        n: usize,
        /// How many of this work's simanim are joined to the other at all, and
        /// how many of those to a siman of the same number. Absent in a file
        /// written before the fields existed — see `Joined::keeping`.
        #[serde(default)]
        simanim: usize,
        #[serde(default)]
        same: usize,
    }

    let Ok(body) = std::fs::read_to_string(root.join("links/companions.jsonl")) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    for line in body
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        if let Ok(row) = serde_json::from_str::<Row>(line) {
            let with: Vec<Joined> = row
                .with
                .into_iter()
                .map(|p| Joined {
                    slug: p.slug,
                    edges: p.n,
                    keeping: girsa_corpus::taxonomy::Keeping {
                        joined: p.simanim,
                        same: p.same,
                    },
                })
                .collect();
            out.insert(
                row.work,
                Companions {
                    joined: row.joined.unwrap_or(with.len()),
                    with,
                },
            );
        }
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use girsa_corpus::import::SegmentKind;
    use girsa_corpus::segment::Ordinal;
    use girsa_corpus::work::{BaseText, Mapping, Source};

    pub(crate) fn work(slug: &str) -> Work {
        Work {
            slug: slug.to_string(),
            he_title: slug.to_string(),
            en_title: slug.to_string(),
            categories: Vec::new(),
            order: Vec::new(),
            source: Source::Sefaria,
            origin: PathBuf::new(),
            schema: None,
            author: None,
            era: None,
            comp_date: None,
            version: None,
            he_sections: Vec::new(),
            commentary_on: Vec::new(),
        }
    }

    /// A shelf of these works, with a personal layer at `personal` — pass a
    /// scratch directory to test an edit, or nothing to test what is on it.
    pub(crate) fn shelf_of(works: Vec<Work>, personal: &Path) -> Shelf {
        let mut commentaries: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, work) in works.iter().enumerate() {
            for base in &work.commentary_on {
                commentaries.entry(base.slug.clone()).or_default().push(i);
            }
        }
        let (arrangement, trouble) = Arrangement::load(&personal.join("shelf.json"));
        let (fixes, _) = girsa_fix::Layer::open(personal);
        let (repairs, _) = girsa_link::repair::Repairs::open(personal);
        let (scans, _) = girsa_scan::Scans::open(personal);
        let (notes, _) = girsa_note::Notes::open(personal);
        let (marks, _) = girsa_note::Marks::open(personal);
        let (queries, _) = girsa_note::Queries::open(personal);
        let (collections, _) = girsa_note::Collections::open(personal);
        let (book_notes, _) = BookNotes::load(personal);
        Shelf {
            shipped: taxonomy::Shipped::of(&works),
            titles: std::sync::OnceLock::new(),
            root: PathBuf::new(),
            personal: personal.to_path_buf(),
            arrangement,
            fixes,
            showing: Showing::default(),
            repairs,
            scans,
            notes,
            marks,
            queries,
            collections,
            book_notes,
            trouble,
            by_slug: works
                .iter()
                .enumerate()
                .map(|(i, w)| (w.slug.clone(), i))
                .collect(),
            works,
            commentaries,
            linked: HashMap::new(),
            sections: std::sync::Mutex::new(HashMap::new()),
            moves: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /// A scratch personal layer, emptied first.
    pub(crate) fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    pub(crate) fn open(slug: &str, addresses: &[&[&str]]) -> Open {
        let segments = addresses
            .iter()
            .enumerate()
            .map(|(i, path)| {
                #[allow(clippy::cast_possible_truncation)]
                let ordinal = Ordinal::root(i as u32 + 1);
                Segment {
                    id: SegmentId::new(
                        slug,
                        path.iter().map(|p| (*p).to_string()).collect(),
                        ordinal,
                    ),
                    kind: SegmentKind::Text,
                    text: format!("{slug} {}", path.join(":")),
                    anchors: Vec::new(),
                }
            })
            .collect();
        Open::new(work(slug), segments)
    }

    #[test]
    fn an_address_names_the_segments_under_it_and_nothing_near_them() {
        let sefer = open("s", &[&["1", "1"], &["1", "2"], &["2", "1"], &["10", "1"]]);
        let at = |a: &str| {
            sefer
                .at(&Address::parse(a).expect("an address"))
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(at("1:1"), ["girsa:s/1:1#1"]);
        assert_eq!(at("1"), ["girsa:s/1:1#1", "girsa:s/1:2#2"]);
        // Siman 1 does not swallow siman 10, and an address nobody has is not
        // rounded to the nearest one.
        assert_eq!(at("9"), Vec::<String>::new());
        assert_eq!(at("10"), ["girsa:s/10:1#4"]);
    }

    #[test]
    fn a_chelek_named_the_way_a_person_writes_it_finds_the_siman() {
        // The finding behind this: **every branch work on the shelf was
        // unreachable by typing its name.** `טור אורח חיים סימן א'`,
        // `טור יורה דעה סימן א'`, `ערוך השולחן יורה דעה א'` and
        // `שולחן ערוך הרב אורח חיים א'` all resolved — the resolver is fine —
        // and then landed nowhere, because what it hands back is
        // `אורח חיים:1` and what the segments say is `orach_chayim:1:1`.
        //
        // Four of the most-cited codes after the Shulchan Arukh, and the same
        // root cause as the margins that read `orach_chayim א' א'`: the pairing
        // between a schema's `heTitle` and the slug the importer wrote was
        // never carried out of the schema.
        let mut sefer = open(
            "tur",
            &[
                &["orach_chayim", "introduction", "4"],
                &["orach_chayim", "1", "1"],
                &["yoreh_deah", "1", "1"],
            ],
        );
        sefer.sections = girsa_corpus::sections::Sections::of(
            &serde_json::json!({"schema": {
                "title": "Tur", "heTitle": "טור",
                "nodes": [
                    {"key": "Orach Chaim", "title": "Orach Chayim", "heTitle": "אורח חיים",
                     "nodes": [
                        {"title": "Introduction", "heTitle": "הקדמה", "heSectionNames": ["פסקה"]},
                        {"title": "default", "heTitle": "", "heSectionNames": ["סימן", "סעיף"]},
                     ]},
                    {"key": "Yoreh Deah", "title": "Yoreh De'ah", "heTitle": "יורה דעה",
                     "nodes": [{"title": "default", "heTitle": "", "heSectionNames": ["סימן", "סעיף"]}]},
                ],
            }})
            .to_string(),
        )
        .expect("the schema reads");

        let at = |a: &str| {
            sefer
                .at(&Address::parse(a).expect("an address"))
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(at("אורח חיים:1:1"), ["girsa:tur/orach_chayim:1:1#2"]);
        assert_eq!(at("או\"ח:1:1"), ["girsa:tur/orach_chayim:1:1#2"]);
        assert_eq!(at("יורה דעה:1:1"), ["girsa:tur/yoreh_deah:1:1#3"]);
        // Two section names glued into one level by the resolver, because
        // nothing said where the chelek ended.
        assert_eq!(
            at("אורח חיים הקדמה:4"),
            ["girsa:tur/orach_chayim:introduction:4#1"]
        );
        // And what already worked still works: the address the corpus writes.
        assert_eq!(at("orach_chayim:1:1"), ["girsa:tur/orach_chayim:1:1#2"]);
        // A chelek this sefer does not have is not rounded to one it does.
        assert_eq!(at("חושן משפט:1:1"), Vec::<String>::new());
    }

    #[test]
    fn searching_finds_a_sefer_without_its_gershayim_typed_the_corpus_way() {
        let mut works = vec![work("shulchan-arukh/orach-chayim"), work("bavli/berakhot")];
        works[0].he_title = "שולחן ערוך, אורח חיים".into();
        works[0].en_title = "Shulchan Arukh, Orach Chayim".into();
        works[1].he_title = "ברכות".into();
        works[1].en_title = "Berakhot".into();

        let shelf = shelf_of(works, &scratch("girsa-shelf-search"));

        let found = |q: &str| {
            shelf
                .search(q, 5)
                .first()
                .map(|w| w.slug.clone())
                .unwrap_or_default()
        };
        assert_eq!(found("ברכות"), "bavli/berakhot");
        assert_eq!(found("Berakhot"), "bavli/berakhot");
        // The comma in the corpus's title is not something a reader types.
        assert_eq!(found("שולחן ערוך אורח"), "shulchan-arukh/orach-chayim");
        // Nor is the corpus's choice of spelling. *"The sefer search does not
        // match שלחן ערוך to שולחן ערוך."* One sefer, one `ו`, no results.
        assert_eq!(found("שלחן ערוך"), "shulchan-arukh/orach-chayim");
        assert_eq!(found("שלחן"), "shulchan-arukh/orach-chayim");
        // And the other direction, for a catalogue that spells it chaser.
        let mut chaser = vec![work("shulchan-arukh/yoreh-deah")];
        chaser[0].he_title = "שלחן ערוך, יורה דעה".into();
        let other = shelf_of(chaser, &scratch("girsa-shelf-chaser"));
        assert_eq!(
            other
                .search("שולחן ערוך", 5)
                .first()
                .map(|w| w.slug.clone()),
            Some("shulchan-arukh/yoreh-deah".to_string())
        );
    }

    #[test]
    fn a_spelling_the_sefer_uses_outranks_one_it_does_not() {
        // The skeleton match is deliberately blunt — `דוד` and `דד` collapse
        // together — so it is only allowed to rank **below** every literal
        // match. A reader who typed the catalogue's own spelling must not be
        // shown a near-miss first.
        let mut works = vec![work("a"), work("b")];
        works[0].he_title = "דוד".into();
        works[1].he_title = "דד".into();
        let shelf = shelf_of(works, &scratch("girsa-shelf-blunt"));
        let found: Vec<String> = shelf
            .search("דוד", 5)
            .iter()
            .map(|w| w.slug.clone())
            .collect();
        assert_eq!(
            found,
            ["a", "b"],
            "the exact spelling first, the other after"
        );
    }

    #[test]
    fn a_vav_at_either_end_of_a_word_is_left_alone() {
        // `רבו` is *his teacher*, not a misspelling of `רב`, and a leading `ו`
        // is the conjunction. Both are the boundary rule `girsa_hebrew::ktiv`
        // states, and this used to break the trailing one: splitting on
        // non-letters made the letter before a space interior.
        assert_eq!(without_matres("רבו שלנו"), "רבו שלנו");
        assert_eq!(without_matres("ושמואל"), "ושמאל");
        assert_eq!(without_matres("שולחן ערוך"), "שלחן ערך");
        assert_eq!(without_matres("שלחן ערך"), "שלחן ערך");
    }

    #[test]
    fn a_declared_commentary_is_offered_beside_its_base_and_the_base_beside_it() {
        let mut rashi = work("bavli/rashi-on-berakhot");
        rashi.commentary_on = vec![BaseText {
            slug: "bavli/berakhot".into(),
            mapping: Mapping::ManyToOne,
        }];
        let shelf = shelf_of(
            vec![work("bavli/berakhot"), rashi],
            &scratch("girsa-shelf-companions"),
        );

        let beside_gemara = shelf.companions("bavli/berakhot");
        assert_eq!(beside_gemara.len(), 1);
        assert_eq!(beside_gemara[0].slug, "bavli/rashi-on-berakhot");
        assert!(beside_gemara[0].related());

        // And from the commentary, the sefer it is on.
        let beside_rashi = shelf.companions("bavli/rashi-on-berakhot");
        assert_eq!(beside_rashi.len(), 1);
        assert_eq!(beside_rashi[0].slug, "bavli/berakhot");
    }

    #[test]
    fn adding_a_sefer_changes_what_the_search_box_can_find() {
        // The normalized titles are cached, so the four places that change
        // `works` have to drop them — `by_slug` is maintained at exactly those
        // four and the two must move together, or the box ranks one sefer by
        // another's name.
        let dir = std::env::temp_dir().join("girsa-shelf-titles");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a personal root");
        let mut shelf = shelf_of(Vec::new(), &dir);
        assert!(
            shelf.search("חבורה", 5).is_empty(),
            "nothing on the shelf yet"
        );

        let file = dir.join("חבורה.txt");
        std::fs::write(
            &file,
            "ראשית חכמה
",
        )
        .expect("a sefer of mine");
        shelf.add_mine(&file, None).expect("it is added");

        let found = shelf.search("חבורה", 5);
        assert_eq!(
            found.len(),
            1,
            "the search box is still answering out of the catalogue it cached"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod duplicate_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn a_title_with_pointing_and_punctuation_still_looks_like_its_twin() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-duplicate-{}-{}",
            std::process::id(),
            "title"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let mut incoming = tests::work("mine/twin");
        incoming.he_title = "  בְּרָכוֹת! ".to_string();
        incoming.en_title = "Berakhot".to_string();
        assert_eq!(
            shelf
                .looks_like_duplicate(&incoming)
                .map(|w| w.slug.as_str()),
            Some("bavli/berakhot")
        );
        let mut distinct = tests::work("mine/other");
        distinct.he_title = "ספר אחר לגמרי".to_string();
        distinct.en_title = "Something Else".to_string();
        assert!(shelf.looks_like_duplicate(&distinct).is_none());
    }
}
