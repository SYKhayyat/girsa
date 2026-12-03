//! The library, answering a program instead of a person.
//!
//! BUILDER.md W28 and `spec.md` §15's **M8**: *MCP on both ends.* (The citation
//! here read `spec.md §12` until 9 November 2026 and §12 is **Architecture**,
//! which does not mention MCP once — a true sentence with a false address,
//! which is what this repository is about. `a_citation_names_something_that_is_there.rs`
//! holds the address now.) This is Girsa's end — a
//! Model Context Protocol server over stdio, so an agent can search the corpus,
//! read a segment, resolve a citation, follow the link graph and trace a
//! transmission chain.
//!
//! # It is the same engine, refusals included
//!
//! The tools here call [`girsa_search::bar::Bar`], [`girsa_link::chain`] and
//! [`girsa_app::Shelf`] — the ones the window calls. That is the point. A
//! second, looser query path built for a program would be the first place the
//! guarantees in spec.md §9 stopped holding, and it would stop holding where
//! nobody is watching:
//!
//! - **Torat Emet is the default here too.** `search` runs literally unless the
//!   caller passes `mode`, and the answer says which mode ran. A program cannot
//!   get a widened result by accident any more than a person can.
//! - **A zero result offers the ladder, priced, and applies nothing** (§9.6).
//!   The rungs come back with their counts and the caller has to ask for one.
//! - **A citation with more than one plausible target comes back as a
//!   choice** (rule 6). `resolve` never picks; a caller that wants one picked
//!   has to pick it.
//! - **Every answer carries what was left out** — the chain's [`Refused`], the
//!   caps a walk hit, the works whose incoming links could not be read.
//!
//! [`Refused`]: girsa_link::chain::Refused
//!
//! # The third surface, and the only one nothing in this tree calls
//!
//! Girsa has three. The window is what a person reads in; the desk is what the
//! pen talks to; this is what a *program* talks to — an agent, a script,
//! somebody's editor. Nothing in this repository depends on this crate, no job
//! runs its binary end to end, and the tests are its only caller. That is a real
//! cost, stated here rather than discovered later: a regression in this crate is
//! found by a person reading, not by a program refusing. It is worth it for the
//! reason above — a program handed a *second* engine eventually reports a second
//! answer, and that is the failure the whole design is about.
//!
//! **The write surface stays**, and that is a decision recorded rather than an
//! omission. An audit proposed moving it behind a cargo feature that CI never
//! enables (#26); doing so would put ten tools and their tests behind a flag
//! nobody turns on, which is the vacuous gate this repository names elsewhere —
//! a suite that exists and is never run. The writes are W28's *MCP on both
//! ends*: refused by name at the door when `--writable` is absent, absent from
//! the catalogue rather than listed-and-refused, and exercised end to end.
//!
//! # What this crate does not cost
//!
//! It is a leaf, and the bill is smaller than it looks. Its two heavy
//! dependencies — `girsa-search` (tantivy) and `girsa-lane` (candle) — belong to
//! crates that are `default-members` in their own right, so `cargo test` at the
//! root builds both whether or not this crate exists; `cargo tree -i
//! girsa-search` names one dependent in the whole graph and it is this crate.
//! What this crate adds to the build is its own lines.
//!
//! # Offline, and local
//!
//! stdio only. No socket, no port, nothing bound and nothing dialled: spec.md
//! §14 makes offline the product, and W16's loopback transport for Ksav is
//! token-gated because it is a *socket*. This is a child process reading a pipe,
//! so there is nothing to gate — the program that can talk to it is the program
//! that started it.

pub mod protocol;
pub mod tools;

use girsa_app::Shelf;
use girsa_corpus::era::Timeline;
use girsa_search::bar::Bar;
use girsa_search::facets::Catalogue;
use girsa_search::index::SearchIndex;
use std::path::{Path, PathBuf};

use protocol::{Request, Response};

/// What went wrong before any request could be served.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("cannot open the shelf: {0}")]
    Shelf(String),
    #[error("cannot read {0}: {1}")]
    Catalogue(PathBuf, String),
    #[error("cannot open the search index at {0}: {1}")]
    Index(PathBuf, String),
}

/// One row of the title index `seforim` searches.
pub struct TitleEntry {
    /// The Hebrew title, through the shared normalizer (W2).
    pub he: String,
    /// The English title, lowercased, for the same reason in its own case.
    pub en: String,
    /// The work slug — what the reply names and the caller filters by.
    pub slug: String,
    pub he_title: String,
    pub en_title: String,
    pub categories: Vec<String>,
    pub author: Option<String>,
}

/// The server: a shelf, a search bar, the graph and the time axis.
///
/// Built once at start-up. The index and the catalogue are the expensive part
/// and are held open for the life of the process, the way the window holds
/// them.
pub struct Server {
    root: PathBuf,
    shelf: Shelf,
    bar: Bar,
    timeline: Timeline,
    /// The semantic lane (spec.md §9.9, W30) — off unless the reader turned it
    /// on, and never merged into `search`. It is a **separate tool** here for
    /// exactly the reason it is a separate column in the window: a program that
    /// could get adjacent-by-meaning results out of `search` would have no way
    /// to tell its own caller which kind of answer it had.
    lane: girsa_nearby::Adjacency,
    /// The index root, kept so the honesty sentence can be computed **now**.
    ///
    /// It used to be a snapshot taken once at open, like the catalogue — and
    /// this server can write (`write_note`, `correct`), so the snapshot went
    /// stale on its very first write and every `did_not_search` after it
    /// described a layer the server itself had already changed. A mtime
    /// comparison is cheap; a sentence that lies is not.
    index: PathBuf,
    /// Your own layer's root, for the same reason.
    personal: PathBuf,
    /// Every title, normalized once, beside what a `seforim` row says.
    ///
    /// `seforim` used to normalize all ~7,200 of them per call to look one
    /// thing up; the open is the obvious place for that work, and it happens
    /// once.
    titles: Vec<TitleEntry>,
    /// Set once the client has sent `initialize`. A tool call before that is
    /// refused rather than served, because a client that has not handshaken has
    /// not agreed a protocol version and cannot be assumed to read the answer.
    ready: bool,
    /// Whether a program may write into your own layer (spec.md §11).
    ///
    /// **Off unless asked for**, and the tools are not in the catalogue when it
    /// is off rather than being listed and refused. A tool list is what a
    /// program plans against, and one that advertises a door it cannot open
    /// gets an agent halfway through a plan before the refusal arrives.
    ///
    /// Opt-in rather than opt-out, and the argument is spec.md §4.1's: the
    /// corpus is replaceable and your layer is not. Nothing in it can be
    /// recovered from a download, so the case where somebody has not thought
    /// about whether an agent should be writing there is the case that has to
    /// be safe. What the flag buys the reader who does want it is real —
    /// **every write goes into `personal/`, and nothing here can touch the
    /// corpus at all**, which is the same wall the window and the tools are
    /// behind.
    writable: bool,
    /// What graph walks have already read off the disk.
    ///
    /// `trace`, `path` and `fork` each walk the link graph, and each used to
    /// build a fresh [`girsa_link::chain::Graph`] — so an agent exploring a
    /// chain paid for the same shards again on every hop's tool call.
    /// [`girsa_link::chain::Graph::resuming`] exists to carry them; this is
    /// where they are carried between calls.
    walked: girsa_link::chain::Cache,
    /// Seforim already parsed, so a program reading N segments pays for one.
    ///
    /// `read` called `Shelf::read` on **every call**, and `Shelf::read` parses
    /// the work's whole `segments.jsonl` — tens of megabytes for a masechta —
    /// to serve at most forty-one segments. An agent reading a daf a segment at
    /// a time re-parsed the sefer a segment at a time (issue #53), which is the
    /// same defect the window fixed by holding `Arc<Open>`; this is the window's
    /// answer, [girsa_app::held::Held], reached through the shelf's own read
    /// rather than a second copy of it.
    ///
    /// A `Mutex` and not `&mut self` because every tool that reads is `&Server`
    /// and only the four that write take `&mut`. A poisoned lock is treated as
    /// an empty cache — the cost of that is one parse, and refusing a reader
    /// their sefer over a lock is not an answer this end is allowed to give.
    open: std::sync::Mutex<girsa_app::held::Held<std::sync::Arc<girsa_app::shelf::Open>>>,
    /// The lexicon running text is read with, once something asks for it.
    ///
    /// `links` reads the mekoros a line names in its own words (#45). The
    /// search bar reads its own copy lazily because the rows are megabytes
    /// worth not holding, and this is held back for the same reason: a server
    /// nobody asks `links` of never reads it. `None` inside is a corpus with
    /// no `lexicon.tsv`, which is said in the answer and not retried.
    running_text: std::sync::OnceLock<Option<girsa_ref::Lexicon>>,
}

impl Server {
    /// Open the corpus, your layer and the index over both.
    ///
    /// # Errors
    ///
    /// If the shelf, the catalogue or the index cannot be opened. A server that
    /// came up without one of them would answer every search with nothing,
    /// which reads to a caller like an empty library.
    pub fn open(root: &Path, personal: &Path, index: &Path) -> Result<Self, OpenError> {
        let shelf = Shelf::open(root, personal).map_err(|e| OpenError::Shelf(e.to_string()))?;
        // Both roots, so a work of yours is dated to a caller the same way it
        // is to a reader. This read the corpus alone, like the other three.
        let timeline = Timeline::across(root, personal)
            .map_err(|e| OpenError::Catalogue(root.join("works/index.jsonl"), e.to_string()))?;
        let search = SearchIndex::open(index)
            .map_err(|e| OpenError::Index(index.to_path_buf(), e.to_string()))?;
        // With your own tags on it, so `search`'s facets carry a tag column and
        // `narrow_by: "tag"` has somewhere to narrow to (B18).
        let (notes, _) = girsa_note::note::Notes::open(personal);
        let catalogue = Catalogue::of(shelf.works()).tagged(&notes);
        // Titles normalized here, once, rather than per `seforim` call.
        let titles: Vec<TitleEntry> = shelf
            .works()
            .iter()
            .map(|work| TitleEntry {
                he: girsa_hebrew::normalize(&work.he_title),
                en: work.en_title.to_lowercase(),
                slug: work.slug.clone(),
                he_title: work.he_title.clone(),
                en_title: work.en_title.clone(),
                categories: work.categories.clone(),
                author: work.author.clone(),
            })
            .collect();
        // Loads a side-loaded model when the lane is on, which is why it is done
        // once here and not per call. With the lane off — the default — this
        // costs nothing at all.
        let (lane, trouble) = girsa_nearby::Adjacency::open(root, personal, &shelf);
        for line in trouble {
            eprintln!("{line}");
        }
        Ok(Self {
            root: root.to_path_buf(),
            bar: Bar::new(search, catalogue, root, Some(personal)),
            shelf,
            timeline,
            lane,
            index: index.to_path_buf(),
            personal: personal.to_path_buf(),
            titles,
            ready: false,
            writable: false,
            walked: girsa_link::chain::Cache::default(),
            open: std::sync::Mutex::new(girsa_app::held::Held::default()),
            running_text: std::sync::OnceLock::new(),
        })
    }

    /// The lexicon a commentary's own words are read with, or `None` where
    /// the corpus has none.
    ///
    /// The corpus's titles and not the reader's as well: nobody typed these
    /// words, and a sefer of the reader's that shares a name with one of the
    /// corpus's would turn a mekor that reads into one that names two.
    #[must_use]
    pub fn running_text(&self) -> Option<&girsa_ref::Lexicon> {
        self.running_text
            .get_or_init(|| {
                girsa_corpus::lexicon::Titles::of(&self.root)
                    .ok()
                    .map(|titles| titles.lexicon())
            })
            .as_ref()
    }

    /// One sefer, parsed once.
    ///
    /// The first call for a slug pays `Shelf::read`; every later one gets the
    /// same `Arc`, which is what makes an agent reading a daf forty times cost
    /// one parse rather than forty (issue #53).
    ///
    /// Not `open`, which is already the name of the constructor — and the
    /// compiler is right about that: one of the two builds a server and the
    /// other fetches a sefer.
    ///
    /// # Errors
    ///
    /// Whatever the shelf says: no such sefer, or its files will not read.
    /// The error is the shelf's own and is not swallowed into a *not found*.
    pub fn sefer(
        &self,
        slug: &str,
    ) -> Result<std::sync::Arc<girsa_app::shelf::Open>, girsa_app::shelf::ShelfError> {
        if let Some(here) = self.held(slug) {
            return Ok(here);
        }
        let fresh = std::sync::Arc::new(self.shelf.read(slug)?);
        if let Ok(mut held) = self.open.lock() {
            held.put(slug, std::sync::Arc::clone(&fresh));
        }
        Ok(fresh)
    }

    /// The sefer here, if it is here — **without** counting as a use.
    fn held(&self, slug: &str) -> Option<std::sync::Arc<girsa_app::shelf::Open>> {
        let held = self.open.lock().ok()?;
        held.peek(slug).map(std::sync::Arc::clone)
    }

    /// Forget what was read through this sefer, because a write moved it.
    ///
    /// Called by every tool that writes into the personal layer. A correction
    /// applied to a cached `Open` is a `read` that hands back the words the
    /// reader has just corrected out of the text — the window's own bug, one
    /// layer over: the window re-reads after a fix, and this end has to as well.
    pub fn forgot(&self, slug: &str) {
        if let Ok(mut held) = self.open.lock() {
            held.forget(slug);
        }
    }

    /// Forget all of them. A `showing` toggle, or anything else that changes
    /// what a read of *every* sefer would say.
    pub fn forgot_everything(&self) {
        if let Ok(mut held) = self.open.lock() {
            held.clear();
        }
    }

    /// Let a program write into your own layer.
    ///
    /// The binary's `--writable`, and nothing else sets it. See the field.
    #[must_use]
    pub fn writable(mut self) -> Self {
        self.writable = true;
        self
    }

    /// Whether writes are on.
    #[must_use]
    pub fn is_writable(&self) -> bool {
        self.writable
    }

    /// What your own layer holds that the index has not seen (B7, B24).
    ///
    /// Computed on every ask, not cached: this server can write into the very
    /// layer the sentence describes, so a snapshot went stale on its first
    /// write. A program asking `search` is entitled to the same sentence the
    /// window's results header shows, and a caller that cannot complain is
    /// exactly who needs it most — a `total` of zero over an index that has
    /// never seen your notes reads to an agent as *this is not in the library*.
    #[must_use]
    pub fn unindexed(&self) -> girsa_note::since::Unindexed {
        girsa_note::since::Unindexed::of(Some(&self.index), &self.personal)
    }

    /// What it takes to name a place: the shelf, the dates, and a language.
    ///
    /// Hebrew, because a program is not a window and has no language setting —
    /// and it says so here, once, rather than by three call sites each reaching
    /// for `he_title`. The `en_title` reaches a caller as its own field on the
    /// `seforim` answer, which is the right shape for a surface that can read
    /// both.
    #[must_use]
    pub fn names(&self) -> girsa_app::Names<'_> {
        girsa_app::Names::new(
            &self.shelf,
            Some(&self.timeline),
            girsa_app::session::Language::Hebrew,
            girsa_app::CiteStyle::HebrewFull,
        )
    }

    /// The semantic lane, as the `adjacent` tool sees it.
    #[must_use]
    pub fn lane(&self) -> &girsa_nearby::Adjacency {
        &self.lane
    }

    #[must_use]
    pub fn shelf_mut(&mut self) -> &mut Shelf {
        &mut self.shelf
    }

    #[must_use]
    pub fn shelf(&self) -> &Shelf {
        &self.shelf
    }

    #[must_use]
    pub fn bar(&self) -> &Bar {
        &self.bar
    }

    #[must_use]
    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Serve one line of JSON-RPC.
    ///
    /// `None` for a notification, which by the protocol gets no reply — and a
    /// server that replied to one would break a client that is not waiting for
    /// an answer and would read the reply as the answer to its next request.
    #[must_use]
    pub fn serve(&mut self, line: &str) -> Option<String> {
        let request = match Request::parse(line) {
            Ok(request) => request,
            Err(response) => return Some(response.write()),
        };
        let id = request.id.clone();
        let response = self.dispatch(&request);
        // A notification has no id and gets no reply, whatever it asked for.
        let id = id?;
        Some(response.with_id(id).write())
    }

    fn dispatch(&mut self, request: &Request) -> Response {
        match request.method.as_str() {
            "initialize" => {
                self.ready = true;
                Response::ok(protocol::initialize(request.params.get("protocolVersion")))
            }
            "notifications/initialized" | "notifications/cancelled" | "ping" => {
                Response::ok(serde_json::json!({}))
            }
            "tools/list" => {
                Response::ok(serde_json::json!({ "tools": tools::catalogue(self.writable) }))
            }
            "tools/call" => {
                if !self.ready {
                    return Response::error(
                        protocol::INVALID_REQUEST,
                        "no `initialize` yet — the protocol version has not been agreed",
                    );
                }
                tools::call(self, &request.params)
            }
            other => Response::error(
                protocol::METHOD_NOT_FOUND,
                &format!("this server does not do `{other}`"),
            ),
        }
    }
}
