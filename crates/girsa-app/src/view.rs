//! What the window is sent, in the crate that knows the facts.
//!
//! # The wire format was described four times
//!
//! 1. `girsa-app`'s own model types — Rust, checked, and sent untranslated for
//!    fourteen of them ([`crate::taxonomy::Branch`], [`crate::Companion`],
//!    [`crate::beside::Place`], `Relation`, `Session`, …).
//! 2. `app/src-tauri/src/lib.rs` — fifty-two more structs, in the shell.
//! 3. `app/src/api.ts` — fifty-nine TypeScript interfaces, hand-mirrored, and
//!    **nothing verified that they agreed**.
//! 4. `crates/girsa-app/examples/dev-fixtures.rs` — the one tool whose entire
//!    job is to emit that same JSON for the browser build, and which **could
//!    not import (2)**, because `girsa-app` cannot depend on the shell. So it
//!    rebuilt the shapes with `serde_json::json!` by hand.
//!
//! # The fourth copy had already drifted, three times
//!
//! Not hypothetically. On 6 August 2026, before this module existed:
//!
//! - `state.json` carried nine keys where the command sends fifteen. The
//!   example's own comment listed five of the six that were missing, so **the
//!   comment documenting the drift had itself drifted**.
//! - `card()` was missing `scan`, under a doc comment reading *"the same fields
//!   the shell's command sends"*.
//! - and `text-*.json` built a **second** inline copy of the same card, missing
//!   `source` and `scan`, and emitting `"era": work.era` — the raw code — where
//!   `card()` seventy lines below emitted `display::era_said(code)`. Two
//!   hand-written copies of one shape inside one 202-line file, disagreeing
//!   with each other about the value under a key they both spell the same way.
//!
//! The two shapes the example got right for free were `Branch` and `Companion`
//! — the only two commands in the shell whose return type was a `girsa-app`
//! type rather than a shell struct. The example's own behaviour is the argument
//! for this module.
//!
//! # What stays in the shell
//!
//! Not everything can move, and the ones that cannot are now the visible
//! exceptions rather than the invisible rule:
//!
//! - `FoundPage` carries `girsa_search::facets::Facets` and
//!   `girsa_search::chips::Chip`, and `girsa-app` does not depend on
//!   `girsa-search` — `reading::gap_over` takes a slice of slugs rather than a
//!   `Scope` specifically so that it need not.
//! - `Copied` carries a `clipboard_rs` handle.
//! - [`HitRow`] moves and **its constructor does not**: it reads a
//!   `girsa_search::index::Hit`. The struct is the shape; filling it from a hit
//!   is the shell's, because the hit is.
//!
//! # Not a second model
//!
//! These are the *rows a surface draws*, and where a row is a model type
//! already it stays one — `Move` carries a [`crate::beside::Place`] and a
//! `Relation` verbatim. A row exists here only where the window wants a
//! flattened, `Serialize`-shaped view of something the library holds in a
//! richer form.

use serde::{Deserialize, Serialize};

use crate::beside::Place;
use crate::book_looks::BookLook;
use crate::display;
use crate::taxonomy::Branch;
use crate::workspace::PaneId;

/// One of your notes, as a row.
#[derive(Serialize)]
pub struct NoteRow {
    pub slug: String,
    pub name: String,
    pub title: String,
    pub opening: String,
    pub tags: Vec<String>,
    pub paragraphs: usize,
    pub edited: u64,
    /// What it is about, as segment ids.
    pub on: Vec<String>,
}

impl NoteRow {
    /// Most recently touched first, and alphabetical among notes touched in the
    /// same second.
    ///
    /// The tiebreak is the point. Two notes written in the same second — which
    /// is what happens when one errand writes both — came back in whatever
    /// order the shelf's map iterated, so the list reordered itself between
    /// two openings of the same panel with nothing having changed.
    pub fn newest_first(rows: &mut [Self]) {
        rows.sort_by(|a, b| b.edited.cmp(&a.edited).then_with(|| a.title.cmp(&b.title)));
    }

    pub fn of(note: &girsa_note::Note) -> Self {
        let opening = note
            .paras()
            .iter()
            .map(|p| p.text.as_str())
            .find(|text| !text.trim().is_empty())
            .unwrap_or_default();
        Self {
            slug: note.slug.clone(),
            name: note.name().to_string(),
            title: note.title.clone(),
            opening: opening.chars().take(120).collect(),
            tags: note.tags.clone(),
            paragraphs: note.paras().len(),
            edited: note.edited,
            on: note.on.iter().map(ToString::to_string).collect(),
        }
    }
}

/// One paragraph of a note, for editing it.
#[derive(Serialize)]
pub struct ParaRow {
    pub id: String,
    pub text: String,
}

/// One mark, and where it lands in the line as it is drawn now.
#[derive(Serialize)]
pub struct MarkRow {
    pub id: String,
    pub kind: &'static str,
    pub at: String,
    pub label: Option<String>,
    pub colour: Option<String>,
    pub was: String,
    pub tags: Vec<String>,
    /// The characters it is on, in the text the pane drew — `None` for a
    /// bookmark, and `None` with `stale` set when its words have gone.
    pub span: Option<(usize, usize)>,
    /// The words had to be looked for. Shown, because a highlight that moved
    /// is a thing a reader is entitled to know about.
    pub moved: bool,
    /// Its words are gone, or are now there twice. **Not drawn and not
    /// deleted** — reported, so it can be put right.
    pub stale: bool,
}

impl MarkRow {
    pub fn of(marked: &crate::Marked) -> Self {
        use girsa_note::mark::Placed;
        let (span, moved, stale) = match &marked.placed {
            Placed::Whole => (None, false, false),
            Placed::At { span, moved } => (Some((span.start, span.end)), *moved, false),
            Placed::Stale => (None, false, true),
        };
        Self {
            id: marked.mark.id.as_str().to_string(),
            kind: marked.mark.kind.as_str(),
            at: marked.mark.at.to_string(),
            label: marked.mark.label.clone(),
            colour: marked.mark.colour.clone(),
            was: marked.mark.was.clone(),
            tags: marked.mark.tags.clone(),
            span,
            moved,
            stale,
        }
    }
}

/// Everything of yours on one line, less the notes — those are links.
#[derive(Serialize)]
pub struct Yours {
    pub notes: Vec<NoteRow>,
    pub marks: Vec<MarkRow>,
    pub folders: Vec<String>,
}

/// One saved query, as a row.
#[derive(Serialize)]
pub struct QueryRow {
    pub name: String,
    pub typed: String,
    pub said: String,
    pub tags: Vec<String>,
}

/// One chaburah folder, as a row.
#[derive(Serialize)]
pub struct FolderRow {
    pub name: String,
    pub title: String,
    /// Its members, in the order you put them in — which is the order a shiur
    /// goes in, so it is never sorted.
    pub members: Vec<FolderMember>,
    pub tags: Vec<String>,
}

#[derive(Serialize)]
pub struct FolderMember {
    /// The member as it is written down: a segment id, `work:…` or `query:…`.
    pub key: String,
    /// What to put on the row.
    pub said: String,
    /// Where clicking it goes, for the two kinds that are places.
    pub work: Option<String>,
    pub at: Option<String>,
}

/// One tag, and how many things carry it.
#[derive(Serialize)]
pub struct TagRow {
    pub tag: String,
    pub total: usize,
    /// What carries it, by kind — **only the kinds that do**.
    ///
    /// Four named columns before, and the window turned them into a sentence
    /// with four Hebrew plurals typed into `yoursview.ts`. A fifth taggable
    /// noun was a Rust edit, a wire edit and a TypeScript edit, in a file whose
    /// whole design is that it is told what things are called.
    pub carried: Vec<CarriedRow>,
}

/// One kind of thing carrying one tag, and how many.
#[derive(Serialize)]
pub struct CarriedRow {
    /// `note`, `mark`, `query`, `collection`.
    pub kind: girsa_note::Taggable,
    pub count: usize,
    /// What that kind is called, in Hebrew, in the plural.
    pub said: String,
}

impl TagRow {
    /// One tag's row.
    #[must_use]
    pub fn of(tag: &str, tally: &girsa_note::Tally) -> Self {
        Self {
            tag: tag.to_string(),
            total: tally.total(),
            carried: tally
                .iter()
                .filter(|(_, count)| *count > 0)
                .map(|(kind, count)| CarriedRow {
                    kind,
                    count,
                    said: kind.said().to_string(),
                })
                .collect(),
        }
    }
}

/// A sefer, as the shelf lists it.
#[derive(Serialize)]
pub struct Card {
    pub slug: String,
    pub he_title: String,
    pub en_title: String,
    pub categories: Vec<String>,
    pub author: Option<String>,
    pub era: Option<String>,
    /// `sefaria`, `otzaria` or `mine`. Shown on the row: a sefer of yours
    /// should be recognisable as yours without being second-class.
    pub source: &'static str,
    /// Whether this sefer is a scan (W25). Carried on the card because the
    /// window has to know **before** it opens a pane which of the two reading
    /// modes it is opening — and because a shelf row for a scan should say so.
    pub scan: bool,
}

impl Card {
    pub fn of(work: &girsa_corpus::work::Work) -> Self {
        Self {
            slug: work.slug.clone(),
            he_title: work.he_title.clone(),
            en_title: work.en_title.clone(),
            categories: work.categories.clone(),
            author: work.author.clone(),
            era: work
                .era
                .as_deref()
                .map(|code| display::era_said(code).to_string()),
            source: work.source.as_str(),
            scan: crate::is_scan(work),
        }
    }
}

/// What came of dropping files on the window.
///
/// Both halves are reported. A file that was not read has to say so by name —
/// a drop that half-worked and said nothing is the reader believing a sefer is
/// on the shelf when it is not.
#[derive(Serialize)]
pub struct Dropped {
    pub added: Vec<Card>,
    pub refused: Vec<Refusal>,
    /// Files that were added and look like an existing sefer by title (G10/A8).
    /// A warning, not a refusal: the reader keeps both and decides.
    pub duplicates: Vec<Duplicate>,
}

/// One added file that looks like a sefer already on the shelf.
#[derive(Serialize)]
pub struct Duplicate {
    pub file: String,
    pub existing: Card,
}

#[derive(Serialize)]
pub struct Refusal {
    pub file: String,
    pub why: String,
}

/// Say each containing address once, on the first line it contains.
///
/// [`Line::of`] fills [`Line::above`] on **every** line, because it is handed
/// one segment and cannot know what came before it. This is the pass that can:
/// run it over a stretch of lines and every repeat is emptied, so `פרק ד'` is
/// said at the head of the perek and the five mishnayos under it carry only
/// their own numbers.
///
/// Run over whatever stretch is being sent, which means the **first** line of a
/// stretch always keeps its heading. That is deliberate: a reader who scrolls
/// into a loaded window halfway through a perek should be told which perek they
/// are in, and a heading at the top of the visible text is not a repeat of one
/// they cannot see. `pane.ts` drops it at a seam, where they can.
pub fn only_when_it_changes(lines: &mut [Line]) {
    // Keep the index of the last line that said something, rather than a
    // clone of its string. A stretch of six hundred lines repeats the same
    // `פרק ד'` on nearly every line, and cloning it on every first occurrence
    // was one allocation per chapter boundary per window; comparing against
    // the row already holding the answer is free.
    let mut said: Option<usize> = None;
    for i in 0..lines.len() {
        if lines[i].above.is_empty() {
            continue;
        }
        let same = said.is_some_and(|at| lines[at].above == lines[i].above);
        if same {
            lines[i].above.clear();
        } else {
            said = Some(i);
        }
    }
}

/// A stretch of lines, built with one prepared addresser for the whole slice.
///
/// The one door the shell's reading commands use for a window — `open_sefer`,
/// `sefer_lines`, `mefarshim_at`, a printed sheet. It keeps the per-line builder
/// and the address preparation in one place so a command cannot forget one of
/// the two and become a second answer to what a line says.
#[must_use]
pub fn lines_in(
    sefer: &crate::Open,
    from: usize,
    to: usize,
    pointing: crate::session::Pointing,
    shemos: crate::shemos::Shemos,
    style: girsa_cite::CiteStyle,
    lexicon: Option<&girsa_ref::Lexicon>,
) -> Vec<Line> {
    let from = from.min(sefer.segments.len());
    let to = to.min(sefer.segments.len());
    let addresser = crate::sending::Addresser::new(&sefer.work, Some(sefer.sections()));
    sefer.segments[from..to]
        .iter()
        .map(|s| Line::of_with(sefer, s, pointing, shemos, style, lexicon, &addresser))
        .collect()
}

/// The same, with repeated containing addresses emptied for the page.
///
/// The window the reading pane receives: [`lines_in`] followed by
/// [`only_when_it_changes`], which is the pair every reading command wants.
#[must_use]
pub fn window_in(
    sefer: &crate::Open,
    from: usize,
    to: usize,
    pointing: crate::session::Pointing,
    shemos: crate::shemos::Shemos,
    style: girsa_cite::CiteStyle,
    lexicon: Option<&girsa_ref::Lexicon>,
) -> Vec<Line> {
    let mut lines = lines_in(sefer, from, to, pointing, shemos, style, lexicon);
    only_when_it_changes(&mut lines);
    lines
}

/// One line of a sefer, ready to be put on the page.
#[derive(Serialize)]
pub struct Line {
    pub id: String,
    /// `משנה א'` — the deepest level of the address, printed the way a citation
    /// prints it. See [`crate::sending::printed_address`], which is the one
    /// formatter, and [`crate::sending::printed_address_split_in`] for why this
    /// is the leaf and not the whole thing.
    pub address: String,
    /// `פרק ד'` — what contains this line, said **once**, on the first line it
    /// contains.
    ///
    /// Empty on every other line, and left off the wire there. See
    /// [`only_when_it_changes`], which is what empties it: `Line::of` can see
    /// one segment and the question *has this changed* needs two.
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub above: String,
    /// **Absent for an ordinary line of prose**, which nearly every line is —
    /// the same measurement `display::Run::style` records. `pane.ts` reads a
    /// missing kind as `text`.
    #[serde(skip_serializing_if = "is_text")]
    pub kind: &'static str,
    /// The words, split by how they are set. Not a string of HTML: see
    /// [`display::runs`].
    pub runs: Vec<display::Run>,
    /// How many of those runs are the **siman's own title** rather than the
    /// first words of the se'if — see [`display::opens_a_siman`], which is
    /// where the whole argument is.
    ///
    /// Zero on every line but the first of a siman, and left off the wire
    /// there. The runs are all still in `runs`, in order, with nothing removed:
    /// the window draws these ones as a heading above the rest instead of
    /// inline, and every offset a mark or a link was written against still
    /// lands where it was meant to.
    #[serde(skip_serializing_if = "is_none", default)]
    pub opens: usize,
    /// The corrections on this line (W20). Empty on all but a handful of lines
    /// in a library, so it costs nothing to send.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fixed: Vec<FixMark>,
    /// What the line says on disk, where a correction changed it. The reader
    /// can see what was printed without turning the whole sefer back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub printed: Option<String>,
}

/// Whether a line is ordinary prose, and so does not need to say what it is.
fn is_text(kind: &&'static str) -> bool {
    **kind == *"text"
}

/// Nothing to say, for a count that is zero on nearly every line there is.
const fn is_none(n: &usize) -> bool {
    *n == 0
}

/// One correction, as the page shows it.
#[derive(Serialize)]
pub struct FixMark {
    pub id: String,
    /// `ocr` or `girsa` — a repair or a claim (spec.md §7.2).
    pub kind: &'static str,
    pub was: String,
    pub now: String,
    pub who: String,
    /// Whether it is in the words on the page, or only noted beside them.
    pub applied: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl FixMark {
    pub fn of(applied: &girsa_fix::Applied, is_applied: bool) -> Self {
        Self {
            id: applied.id.to_string(),
            kind: applied.kind.as_str(),
            was: applied.was.clone(),
            now: applied.now.clone(),
            who: applied.who.clone(),
            applied: is_applied,
            source: applied.source.clone(),
            note: applied.note.clone(),
        }
    }
}

/// How many segments a pane is handed at a time.
///
/// `pane.ts` draws a window of 400 and grows it by 300 at an edge; this is that
/// window, plus a little either side so the first scroll does not immediately
/// ask for more. It lives beside [`Text`] rather than in the shell because it
/// is what the **wire** carries — see `examples/measure-opening.rs` for what
/// carrying the whole sefer instead was costing.
pub const WINDOW: usize = 600;

/// A sefer opened into a pane — **a window of it**, and how big the sefer is.
///
/// # Why this is not the whole sefer any more
///
/// It was, and the cost was measured (`examples/measure-opening.rs`): opening
/// Mishnah Berurah handed the webview **7.7 MB of JSON** for 17,418 segments, of
/// which the pane draws four hundred. Every byte of the rest was serialized in
/// Rust, pushed across the IPC boundary, parsed by the webview and held in its
/// heap so that a reader could look at one daf.
///
/// A pane already draws a window and grows it at the edges (`pane.ts`'s `WINDOW`
/// and `STEP`); it simply had the whole sefer in hand to slice from. Now it asks
/// — `sefer_lines` for a stretch, `sefer_index_of` for a segment it has not
/// loaded — which is the same shape as everything else in this window: the
/// corpus answers questions about the corpus.
///
/// [`Text::from`] and [`Text::total`] are what make that possible without the
/// window counting anything: it knows how long the sefer is and where in it the
/// lines it has begin, and the scrollbar tells the same small lie about length
/// that a book does.
#[derive(Serialize)]
pub struct Text {
    pub work: Card,
    /// A stretch of the sefer, beginning at [`Text::from`].
    pub lines: Vec<Line>,
    /// Where that stretch begins, counted in segments from the start.
    pub from: usize,
    /// The segment to put the reader on — where they were last time, or the
    /// sefer's first line.
    ///
    /// # Why this is sent rather than inferred
    ///
    /// > *"When I search and open a sefer, it should start in the beginning
    /// > (optionally a remembered part). It seems to start at a totally random
    /// > spot in the middle."*
    ///
    /// [`Text::from`] is where the **fetch** begins, and it is deliberately half
    /// a window earlier than the remembered place so that scrolling up has
    /// something to scroll into. The window had nothing else to go on, so it
    /// drew from `from` and stopped — landing the reader three hundred segments
    /// before where they had been, which is not the beginning and is not where
    /// they were. There was no spot in the middle it could not be.
    ///
    /// A number is not enough either: a pane files lines by index and looks
    /// them up by id, and the id is the thing that survives the sefer being
    /// re-imported.
    pub at: String,
    /// How many segments the sefer has altogether.
    pub total: usize,
    /// Whether this sefer has any nikud at all, so the window can grey out a
    /// toggle that would do nothing.
    pub has_nikud: bool,
}

/// A follower pane and where it has to go.
#[derive(Serialize)]
pub struct Move {
    pub pane: PaneId,
    pub place: Place,
    /// What relates the two seforim, so the pane can say *why* it moved — or
    /// why it did not.
    pub relation: crate::Relation,
    /// For a pane holding a **scan**, the page to turn to (W25). A scan has no
    /// lines to scroll to, so the place it goes is a page — and it is counted
    /// here rather than worked out in the window from a segment id, which
    /// would be the window deriving an address from an ordinal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<usize>,
}

/// Which place a row is about — the four fields every row of results carries,
/// plus the two only some of them used to.
///
/// [`crate::Naming`] on the wire. Flattened into `HitRow` and `NearRow`, so
/// the shapes stay exactly what `api.ts` already declared and the search column
/// and the lane column beside it can no longer disagree about what a place is
/// called, where it sits, or when it was written.
#[derive(Serialize)]
pub struct AtRow {
    pub id: String,
    pub work: String,
    /// What to call the sefer, in the language the window is in (W41). One
    /// title and not two, because a row carries a name to print rather than a
    /// sefer — and which of the two names that is was decided in Rust.
    pub title: String,
    /// `58:1`. Not a citation — a mekor is `girsa_cite::cite`, which knows this
    /// work's section words, and everything that leaves the window as one goes
    /// through [`crate::sending`].
    pub address: String,
    /// `1565`, or `1488–1575`. `null` where the corpus cannot date the work.
    pub written: Option<String>,
    /// The era, in Hebrew, where the years are not known.
    pub era: Option<String>,
}

impl AtRow {
    pub fn of(at: &crate::Naming) -> Self {
        Self {
            id: at.id.to_string(),
            work: at.work.clone(),
            title: at.title.clone(),
            address: at.address.clone(),
            written: at.written.clone(),
            era: at.era.clone(),
        }
    }
}

/// One mefaresh, as the tick-list shows it.
#[derive(Serialize)]
pub struct Mefaresh {
    pub slug: String,
    pub he_title: String,
    pub en_title: String,
    /// Whether the reader has ticked it on this sefer.
    pub chosen: bool,
    /// The folder it is drawn in (W44), or absent for one drawn loose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shelf: Option<String>,
}

/// The tick-list, and which lines to mark given what is ticked.
#[derive(Serialize)]
pub struct Mefarshim {
    pub works: Vec<Mefaresh>,
    /// Seforim that keep this one's order without commenting on it: the Shulchan
    /// Arukh under the Tur, the Arukh HaShulchan under the Shulchan Arukh, the
    /// Rambam's hilchos beside the chelek of Yoreh De'ah on the same subject.
    ///
    /// Its own list because it is its own claim. These were thrown away before —
    /// not by a decision, but because the rule that found mefarshim answered a
    /// bool, and *not a commentary* and *nothing to do with this sefer* had to
    /// share the one `false`.
    ///
    /// Drawn flat, and no folders: there are two of these on Orach Chayim and
    /// four on the Tur, and a tree over four rows is what W44 already calls
    /// worse than the rows.
    pub alongside: Vec<Mefaresh>,
    /// The folders they stand in — rishonim, acharonim, and the authors with
    /// more than one sefer among them (W44). Empty when there is nothing worth
    /// grouping, and then the list is drawn flat.
    pub folders: Vec<Branch>,
    /// The segments a **ticked** mefaresh speaks on, and how many of them speak
    /// there.
    ///
    /// Only these get a marker: 2,749 of Berakhot's segments carry commentary
    /// from somebody, and a mark on nearly every line is not a mark. It was a
    /// list of segments — a bool per line — until a reader ticked a targum and
    /// got a diamond on 1,533 of Bereishis' 1,533 lines, which is the same
    /// defect one level in: taking the chosen set does not help when the sets
    /// people choose first are the ones that speak everywhere. The count is what
    /// varies where the bool cannot, and `marking` in `mefarshim.ts` decides
    /// whether even that is worth drawing.
    pub marked: std::collections::BTreeMap<String, usize>,
    /// How many segments carry commentary from anybody. For the sentence under
    /// the list, so *you have ticked nobody* does not read as *nobody wrote*.
    pub touched: usize,
    /// The list behind the door, in reading order — headings and seforim, woven
    /// once (W44).
    ///
    /// **The four arrays above are what it was woven from**, and they are kept
    /// because the picker and the tick-list each want a different one of them.
    /// What moved into Rust is the *weave*: four sections, three Hebrew
    /// headings, an ordering rule and a no-sefer-twice rule, which were 277
    /// lines of TypeScript beside a module carrying twenty-five Rust tests
    /// about this same list.
    pub listed: Vec<crate::mefarshim::Listed>,
    /// The mefarshim printed **on the page** with this sefer — Rashi and Tosfos
    /// on a daf, Onkelos beside a Chumash, the Bartenura under a Mishnah.
    ///
    /// Offered as one gesture, because they are the ones nobody has ever had to
    /// look up. See [`crate::mefarshim::the_usual`], which is also where the
    /// argument for *not* reordering the list itself is.
    ///
    /// Empty on a sefer that has none of them, and then the window offers
    /// nothing rather than a button that does nothing.
    pub usual: Vec<Mefaresh>,
    /// Why the list is empty when it is empty for a reason.
    ///
    /// `mefarshim::Marks::of` reads `inbound.jsonl`, and a sefer with no such
    /// file has nothing commenting on it — which is true, and is **not the same
    /// statement** as *`girsa-link-types` has never run here*. `Marks::of`'s own
    /// doc says as much and leaves it to the caller; the caller did not make it,
    /// so a corpus with no inbound cache answered *nobody comments on this
    /// sefer* about all 7,189 of them.
    pub unbuilt: Option<String>,
    /// How many stored links touch each segment of this sefer (E2), or an empty
    /// map when the reader has not turned the margin count on.
    pub link_counts: std::collections::BTreeMap<String, usize>,
}

impl Mefarshim {
    /// Weave the whole tick-list for one sefer.
    ///
    /// # Why this is here and not in the shell
    ///
    /// It was thirty lines of the `mefarshim` command: read the marks, ask for
    /// the folders, name both lists the same way, work out `unbuilt`, call
    /// `mefarshim::listed`. All of it is a decision about what the door shows,
    /// none of it needs a window, and the shell was the only thing that could
    /// run it — so `dev-fixtures` could not, and the browser build answered every
    /// `mefarshim` call with an **empty list** while the door beside it said
    /// `מפרשים · 34` off the companions fixture.
    ///
    /// A button that promises thirty-four over an empty list is the exact defect
    /// this pass has been pulling out of the shell all day, sitting in the build
    /// whose whole purpose is looking at the window. One composer, two callers.
    #[must_use]
    pub fn of(
        shelf: &crate::shelf::Shelf,
        marks: &crate::mefarshim::Marks,
        slug: &str,
        chosen: &[String],
        // The list is ordered by name in the language it is read in — see
        // `mefarshim::listed`. It arrives here rather than being looked up
        // because this type has no session to ask.
        language: crate::session::Language,
        // …and the pairs the **reader** made, for the same reason: this type has
        // no session. `Session::alongside_of`, which reads them both ways round
        // because parallel is symmetric.
        mine: &[String],
        // E2's optional link count. Computed only when the reader asked for it,
        // because the map is not small and most readers keep the margin quiet.
        count_links: bool,
    ) -> Self {
        let commentators = marks.commentators();
        // The corpus's answer and the reader's, in one list. His comes second
        // and `listed` deduplicates, so pairing a sefer the corpus already knew
        // about changes nothing rather than drawing it twice.
        let mut alongside = marks.alongside();
        for slug in mine {
            if !alongside.iter().any(|w| w == slug) {
                alongside.push(slug.clone());
            }
        }
        let works: Vec<girsa_corpus::work::Work> = commentators
            .iter()
            .filter_map(|slug| shelf.work(slug).cloned())
            .collect();
        // The folders they stand in, over the same works the list offers —
        // through `taxonomy`'s idea of a shelf, so a sefer is in one place here
        // and on the bookcase. Only the mefarshim: the seforim running alongside
        // are drawn flat, so grouping them would be a tree nobody asked for.
        let folders = crate::mefarshim::folders(&works, shelf.arrangement(), shelf.shipped());
        // One naming, both lists. Two copies would drift the day one of them
        // learns to say something the other does not.
        let named = |work: String| Mefaresh {
            he_title: shelf
                .work(&work)
                .map_or_else(|| work.clone(), |w| w.he_title.clone()),
            en_title: shelf
                .work(&work)
                .map_or_else(|| work.clone(), |w| w.en_title.clone()),
            chosen: chosen.contains(&work),
            shelf: folders.of.get(&work).cloned(),
            slug: work,
        };
        let listed = crate::mefarshim::listed(
            &shelf.companions(slug),
            &commentators,
            &alongside,
            &folders,
            chosen,
            shelf,
            language,
        );
        let usual = crate::mefarshim::the_usual(&commentators);
        let link_counts = if count_links {
            let mut counts = marks.link_counts();
            for (at, n) in crate::links::outgoing_counts(shelf, slug) {
                *counts.entry(at).or_default() += n;
            }
            counts
        } else {
            std::collections::BTreeMap::new()
        };
        Self {
            marked: marks.marked(chosen),
            link_counts,
            touched: marks.segments_touched(),
            usual: usual.into_iter().map(&named).collect(),
            works: commentators.into_iter().map(&named).collect(),
            alongside: alongside.into_iter().map(&named).collect(),
            folders: folders.tree,
            listed,
            // The third answer. Nothing here and no cache are not the same.
            unbuilt: (!girsa_link::inbound::built(shelf.root())).then(|| {
                "the link graph has not been walked yet — run girsa-link-types".to_string()
            }),
        }
    }
}

/// One mefaresh's words on one line.
#[derive(Serialize)]
pub struct Said {
    pub work: String,
    pub he_title: String,
    pub en_title: String,
    /// Where this is, in the commentary — what a citation would name.
    pub address: String,
    pub lines: Vec<Line>,
}

/// What the ticked mefarshim say about one line, and whether anybody else did.
#[derive(Serialize)]
pub struct Comments {
    pub said: Vec<Said>,
    /// True when something comments here that the reader has **not** ticked.
    /// *Nobody wrote about this line* and *none of the six you follow wrote
    /// about this line* are different sentences, and the window says which.
    pub others: bool,
}

/// A scan opened into a pane.
///
/// The window is given the **file** and the mapping, and draws the page itself
/// — the scan is the daf and there is nothing to typeset. What it is not given
/// is any way to work out which daf a page is: that is arithmetic on a
/// declaration, it lives in `girsa-scan`, and it is asked one page at a time.
#[derive(Serialize)]
pub struct ScanView {
    pub work: Card,
    pub pages: usize,
    /// The page to open on: where this scan was left last time (spec.md §6.1's
    /// position memory), or its first page.
    pub at: usize,
    /// The PDF itself, as a path the window turns into an `asset:` URL.
    pub file: String,
    /// Whether the once-per-sefer chore has been done. *No mapping yet* and
    /// *nothing printed on this page* are different sentences.
    pub paged: bool,
    /// The sefer this is a scan of, where the reader has said.
    pub of: Option<String>,
    pub scheme: &'static str,
    pub anchors: Vec<AnchorRow>,
    /// Why nothing here can be cited, where that is so — a scan whose sefer is
    /// not on this shelf, so far. Said rather than fallen back from.
    pub trouble: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct AnchorRow {
    pub page: usize,
    /// Absent where the anchor says *these are not pages of the sefer*.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
}

/// What one page of a scan is, for the header and for Ctrl+C.
#[derive(Serialize)]
pub struct PageSaid {
    pub page: usize,
    /// The whole mareh makom — `ברכות כג.`. Absent for a page the mapping does
    /// not cover, where the window says *page 3 of the file* instead of
    /// inventing a daf.
    pub display: Option<String>,
    pub reference: Option<String>,
    /// The permanent id of the page, which is what a note anchors to and what
    /// no mapping ever moves.
    pub id: Option<String>,
}

/// One glyph the window read off a page, in pixels of the page at scale 1.
#[derive(Deserialize)]
pub struct DrawnRow {
    pub text: String,
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

/// Where a scan has got to, and what it is being read by.
#[derive(Serialize)]
pub struct ReadingRow {
    pub slug: String,
    pub pages: usize,
    pub read: usize,
    /// The next page to read, or `null` when there is none left.
    pub next: Option<usize>,
    /// The engines that have been over it. More than one is normal: a PDF can
    /// carry its own text for the pages that were typeset and none for the
    /// plates.
    pub by: Vec<String>,
    /// Whether an OCR engine is installed at all. The window offers *read the
    /// pictures* only when there is something to read them with — an offer that
    /// cannot be taken is worse than no offer (spec.md §6.3: OCR is optional).
    pub engine: Option<String>,
    /// Corrections whose ink the current reading has no word under.
    pub stranded: usize,
}

/// A sefer's own page (A4–A5, I5): identity, edition, provenance, licence,
/// OCR/proof status, counts, where it stands, where it came from, the reader's
/// note, and the credits generated from the catalogue record.
///
/// The corpus half is read-only here. Only `note` changes, and it lives in the
/// personal layer ([`crate::book::BookNotes`]).
#[derive(Serialize)]
pub struct BookView {
    pub work: Card,
    /// The file the words are read from.
    pub path: String,
    /// The shelves it stands under, outermost first.
    pub shelves: Vec<String>,
    pub comp_date: Option<String>,
    /// What the schema calls the levels of its address.
    pub sections: Vec<String>,
    pub edition: Option<String>,
    pub provenance: Option<String>,
    pub license: Option<String>,
    /// How many segments are in it.
    pub segments: usize,
    /// Pages of a scan; zero for a text work.
    pub pages: usize,
    /// Your corrections on this sefer.
    pub fixes: usize,
    /// Your marks on this sefer.
    pub marks: usize,
    /// Whether this scan's page mapping has been declared.
    pub paged: bool,
    /// The sefer this scan says it is a scan of.
    pub scan_of: Option<String>,
    /// OCR progress and status for a scan; absent for a text work.
    pub reading: Option<ReadingRow>,
    pub note: String,
    /// The Hebrew font chosen for this sefer (C3), if it has one of its own.
    pub font: Option<String>,
    /// The families the reader may choose from, sent so this page does not ask
    /// a second time.
    pub fonts: Vec<String>,
    /// The per-sefer paper/width override (K2), or nothing for the window's.
    pub look: Option<BookLook>,
    /// The proof aggregate for a scan, or nothing for a text work (I1).
    pub proof: Option<ProofBook>,
    /// Sources & credits, generated from the catalogue record.
    pub credits: Vec<CreditRow>,
}

/// How much of a scan's pages the reader has proofed (I1).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProofBook {
    pub pages: usize,
    /// Pages marked level 1 or higher.
    pub checked: usize,
    /// Pages marked level 2 — read against the image.
    pub read: usize,
    /// Pages with any proof at all; the same as `checked`, named for the
    /// percentage and the badge.
    pub proofed: usize,
    pub percent: u8,
}

/// One page's proof state and its book's aggregate.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProofPage {
    pub page: u32,
    /// 0 unchecked, 1 checked, 2 read against the image.
    pub level: u8,
    pub book: ProofBook,
}

/// One generated credit line on a book's page. The label key is the window's;
/// the value is the record's own words.
#[derive(Serialize)]
pub struct CreditRow {
    /// `source`, `edition`, `provenance`, `license`.
    pub of: &'static str,
    pub value: String,
}

/// One word on a page, and the rectangle of the page its ink is on.
#[derive(Serialize)]
pub struct WordRow {
    pub text: String,
    /// The word in the index's normal form — marks off, final letters folded —
    /// for comparing with what a search marked. Normalised here so the window
    /// has no second copy of the Hebrew rules.
    pub normalized: String,
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub confidence: f32,
}

impl WordRow {
    /// A bare rectangle, for a highlight's ink — which has no text of its own
    /// and no confidence, because nothing guessed at it: the reader drew it.
    #[must_use]
    pub fn box_of(at: girsa_scan::reading::Area) -> Self {
        Self {
            text: String::new(),
            normalized: String::new(),
            left: at.left,
            top: at.top,
            right: at.right,
            bottom: at.bottom,
            confidence: 1.0,
        }
    }

    pub fn of(word: &girsa_scan::Word) -> Self {
        Self {
            text: word.text.clone(),
            normalized: girsa_hebrew::normalize(&word.text),
            left: word.at.left,
            top: word.at.top,
            right: word.at.right,
            bottom: word.at.bottom,
            confidence: word.confidence,
        }
    }
}

/// What is on one page, for drawing over it.
#[derive(Serialize)]
pub struct PageWordsRow {
    pub page: usize,
    pub by: Option<String>,
    pub guessed: bool,
    pub words: Vec<WordRow>,
}

/// One highlight on a page of a scan, drawn from its ink (W24 meeting W26).
///
/// The rectangles as they were written down, and the words they cover in the
/// reading the page has **now** — which is the whole reason an ink anchor is
/// worth having. A page read again by a better engine has different words in
/// slightly different places, and this says what is under the mark today rather
/// than what was under it when it was made.
#[derive(Serialize)]
pub struct ScanMarkRow {
    pub id: String,
    /// Rectangles in fractions of the page, one per line of the highlight.
    pub ink: Vec<WordRow>,
    /// The words the mark was made on, as the engine read them then.
    pub was: String,
    /// The words under that ink now. Different from `was` after a re-read, and
    /// a reader is entitled to see that it changed.
    pub says: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    pub tags: Vec<String>,
}

/// *4 PDFs on this shelf aren't searchable yet*, and what it is about.
#[derive(Serialize)]
pub struct GapRow {
    pub said: String,
    pub pages: usize,
    pub scans: Vec<ScannedRow>,
    /// Notes written since the index was built, or `null` when there is no index
    /// at all — a different answer from zero, and the larger gap of the two.
    pub notes: Option<usize>,
    /// Corrections made since then, same convention.
    pub fixes: Option<usize>,
    /// Scans carrying word corrections the index has not seen — `Unindexed`'s
    /// third kind, which was counted in Rust and serialized nowhere, so the one
    /// gap a reader creates by *fixing* something reached no surface at all.
    pub corrected_scans: Option<usize>,
}

#[derive(Serialize)]
pub struct ScannedRow {
    pub slug: String,
    pub title: String,
    pub pages: usize,
    pub read: usize,
}

/// A correction, and the line it landed on.
#[derive(Serialize)]
pub struct Fixed {
    pub line: Line,
    /// The words that changed — `was → now` — or nothing when nothing did.
    ///
    /// **Data, not a sentence.** Two words and an arrow, which read the same in
    /// either language; the window puts `say("fixed")` in front of them. Taking
    /// a correction back has no such pair, and it used to fill this in with a
    /// Hebrew sentence written in the shell (`הוחזר כפי שנדפס`) — which an
    /// English window would have shown in Hebrew, and which is the class
    /// `the_shell_does_not_write_sentences_for_the_reader` exists to forbid.
    /// `None` now, and the window says what happened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said: Option<String>,
}

/// Your corrections — all of them, or one sefer's.
#[derive(Serialize)]
pub struct PatchRow {
    pub id: String,
    pub segment: String,
    pub work: String,
    /// The sefer, in the window's language (W41).
    pub title: String,
    pub address: String,
    pub kind: &'static str,
    pub was: String,
    pub now: String,
    pub who: String,
    pub when: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

impl PatchRow {
    /// Newest first: a correction queue is read from the top, and the tiebreak
    /// is the id so that two corrections stamped in the same second do not
    /// swap places between two openings of the panel.
    pub fn newest_first(rows: &mut [Self]) {
        rows.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| a.id.cmp(&b.id)));
    }
}

/// One link, as the panel shows it.
///
/// Everything §8.3 asks a repair UI to show its work with: which end, what the
/// corpus said, what it says now, how it was found, how much to believe it, and
/// which of those were you.
#[derive(Serialize)]
pub struct LinkRow {
    /// What names this edge in your layer — handed back to repair it.
    pub edge: String,
    /// `comments-on`, `quotes`, … as it stands now.
    pub kind: &'static str,
    /// What the corpus shipped, where your layer changed it.
    pub was: Option<&'static str>,
    pub outgoing: bool,
    pub at: String,
    pub work: String,
    /// What kind of book speaks at the other end, from the work's taxonomy
    /// (D2, E3): `mefarshim`, `targum`, `tanakh`, … `other`.
    pub class: &'static str,
    /// The sefer at the other end, in the window's language (W41).
    pub title: String,
    /// The first words at the other end (W37), so the row reads as a row of
    /// reading rather than a row of provenance.
    ///
    /// Absent unless that sefer is **already open**. `span_on` set this precedent
    /// and its reason holds here: the panel is not entitled to read forty seforim
    /// off the disk to decorate a list. The case where it matters most is the one
    /// where the commentary is in the column beside you anyway.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
    /// Empty when `gone`.
    pub address: String,
    pub said: String,
    /// The place at the other end is one upstream has deleted. The row names
    /// the sefer and no place in it, and `at` is the name the place had, which
    /// nothing answers to.
    pub gone: bool,
    /// You pinned this link on words of this line and they are not in it.
    pub lost: bool,
    /// `sefaria-seed`, `otzaria-seed`, `by-hand`.
    pub method: &'static str,
    pub confidence: f32,
    /// Whether the corpus said which way this points: `declared`,
    /// `undeclared`, or nothing. The audit's F1: this was computed at
    /// import, priced into `confidence` — the −0.15 dent — and shown to
    /// nobody, so a coin-flip arrow drew exactly like a declared one.
    pub direction: Option<&'static str>,
    /// The label the corpus used, verbatim — blank for 40% of them (T5).
    pub label: String,
    pub confirmed: bool,
    pub rejected: bool,
    pub mine: bool,
    /// Which words of the line this link is about, where anything says (§8.4).
    pub span: Option<(usize, usize)>,
    /// Where that came from: `pinned` (you said) or `dibur` (the commentary
    /// says). Absent when the link is on the whole segment.
    pub span_from: Option<&'static str>,
    /// Which of the four repairs have been applied to it.
    pub changed: Vec<&'static str>,
    pub who: Option<String>,
    /// Whether this may be shown as a statement about the texts, rather than
    /// as *these two are connected somehow*.
    pub curated: bool,
}

impl LinkRow {
    pub fn of(
        link: &crate::Link,
        language: crate::session::Language,
        preview: Option<String>,
        class: &'static str,
    ) -> Self {
        Self {
            edge: girsa_link::repair::name_of(
                link.repaired
                    .shipped
                    .as_ref()
                    .unwrap_or(&link.repaired.edge),
            ),
            kind: link.repaired.edge.edge_type.as_str(),
            was: link.repaired.shipped.as_ref().map(|e| e.edge_type.as_str()),
            outgoing: link.outgoing,
            at: link.other.from.to_string(),
            work: link.work.clone(),
            class,
            title: language
                .title_of(&link.he_title, &link.en_title)
                .to_string(),
            preview,
            address: link.address.clone(),
            said: link.said(),
            gone: link.gone,
            lost: link.lost,
            method: link.repaired.edge.method.as_str(),
            confidence: link.repaired.confidence(),
            direction: link.repaired.edge.direction.as_str(),
            label: link.repaired.edge.source_label.clone(),
            confirmed: link.repaired.confirmed,
            rejected: link.repaired.rejected,
            mine: link.repaired.mine,
            span: link.span.as_ref().map(|span| (span.start, span.end)),
            span_from: link.span.as_ref().map(|_| {
                if link.repaired.pinned.is_some() && !link.lost {
                    "pinned"
                } else {
                    "dibur"
                }
            }),
            changed: link.repaired.changed.clone(),
            who: link.repaired.who.clone(),
            curated: link.repaired.is_curated(),
        }
    }
}

/// What the links panel needs to draw itself.
#[derive(Serialize)]
pub struct Links {
    pub links: Vec<LinkRow>,
    /// No inbound cache, so the incoming half is missing. Said out loud: a
    /// sidebar quietly short of half its links reads as a sefer nobody comments
    /// on.
    pub incoming_unknown: bool,
    /// The inbound cache **exists and could not be used**, so every row was
    /// gated instead. The links are right; the panel is slow.
    ///
    /// **A different fact from the one above, and the whole of #56.** Both used
    /// to be one `Option`, so a shelf with a torn index row and a shelf nobody
    /// ever indexed read alike — and the repair is one command either way, which
    /// you cannot pick without knowing which you have.
    pub incoming_damaged: bool,
    /// The types a link may be retyped to, **labelled**, in the order they are
    /// offered. From `crate::links::kinds`, which is where the Hebrew for a
    /// kind of link lives — it used to be a lookup table in `linksview.ts` with
    /// a `?? kind` fallback, so a tenth edge type printed an English slug into a
    /// Hebrew interface and said nothing.
    pub types: Vec<crate::links::Named>,
    /// Your lenses (§8.5, W24): saved filters, not hardcoded lists.
    pub lenses: Vec<LensRow>,
    /// Which one is on, if any.
    pub lens: Option<String>,
    /// The commentary pinned first for this base sefer (D4), if any. It has
    /// already been moved to the front of `links`; the panel needs the name
    /// only to draw which star is lit.
    pub pinned: Option<String>,
}

/// One end of a link, quoted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WordsRow {
    pub at: String,
    /// The opening words, for the row as it stands.
    pub opening: String,
    /// The whole line, for the row opened out.
    pub said: String,
    /// Where it is, printed the reader's way.
    pub address: String,
}

#[derive(Serialize)]
pub struct LensRow {
    pub key: String,
    pub title: String,
    /// What it lets through, so the button can say so.
    ///
    /// > *"I also can't tell what the filters are."*
    ///
    /// The row used to be a key and a title, so the buttons read `הלכה`
    /// `לומדות` `פשט` `גרסה` `שלי` and a reader had no way to find out what any
    /// of them meant short of clicking each and comparing the lists. A lens is
    /// a saved filter — its whole definition is these four fields — and the
    /// window words them because the words for a kind of link are the window's
    /// (see `say.ts:linkKind`).
    ///
    /// Empty is *any*, in both lists, which is the same rule `Lens::takes`
    /// applies.
    pub types: Vec<String>,
    /// The eras of the sefer at the far end, as the catalogue codes them.
    pub eras: Vec<String>,
    /// How strong a claim it has to be, 0.0–1.0.
    pub at_least: f32,
    /// Only links you drew, confirmed, or otherwise touched.
    pub mine: bool,
}

/// What came out, and where it went.
#[derive(Serialize)]
pub struct Written {
    pub path: String,
    pub segments: usize,
    pub corrections: usize,
    pub stale: usize,
    pub noted: usize,
    /// The file's own name, so the window can say it without parsing `path`.
    pub file: String,
    /// Which text went out — `as-printed`, `fixed`, `fixed-with-variants`.
    ///
    /// A **name**, not a sentence. `said` used to be a whole Hebrew string
    /// composed in the shell, and the count in it was worked out by hand:
    /// `בלי תיקונים` / `תיקון אחד` / `{n} תיקונים`, three weeks after `93f4979`
    /// established that the window says a count as *label: number* precisely
    /// because agreement is `girsa_plain::said`'s job and nobody else's. It was
    /// the `1 arrangements` finding, in Rust, on the export toast — and an
    /// English window would have shown it in Hebrew.
    ///
    /// The numbers are already on this struct. What was missing was which text
    /// went out, so that is here as a name and the sentence is the window's.
    pub showing: &'static str,
}

/// One candidate, as the queue shows it.
#[derive(Serialize)]
pub struct SuspectRow {
    pub id: String,
    pub rare: String,
    pub common: String,
    pub rare_count: u64,
    pub common_count: u64,
    /// `ד/ר`, where the letters are a pair that look alike in print.
    pub confusion: Option<String>,
    /// What the scanner did — `letter`, `added`, `dropped`, `swapped`.
    pub how: &'static str,
    /// Where to go and look: the first place, with the sefer named.
    pub at: Option<String>,
    pub work: Option<String>,
    /// The sefer, in the window's language (W41). Absent only when the
    /// candidate names no place at all — a sefer the catalogue has not caught
    /// up with is named by its slug, because a row with no name on it is a row
    /// a reader cannot act on.
    pub title: Option<String>,
    pub address: Option<String>,
}

/// Where on the page a candidate's word is, and what to put in the box.
///
/// Two kinds of place, because there are two kinds of sefer. A sefer whose
/// words are in a file is corrected at a **character span** in a line, and
/// `from_char`/`to_char` are it. A photograph has no text to take an offset
/// into, so it is corrected at the **ink** — and then `page` and `word` are
/// filled in and the offsets are both zero. The window branches on `page`
/// being there, which is also how it knows which of the two doors to send the
/// correction through: `fix` for a line, `scan_fix` for a rectangle.
#[derive(Serialize)]
pub struct Standing {
    pub at: String,
    pub from_char: usize,
    pub to_char: usize,
    /// The word as printed, which is what the reader is about to change.
    pub printed: String,
    /// The common spelling, where it can be given without inventing text —
    /// see [`girsa_fix::suspect::Suspect::suggestion`]. `null` on a pointed
    /// word, and then the reader types.
    pub suggestion: Option<String>,
    /// Which page of the scan, counted through the pages of the file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<usize>,
    /// Which word of that page's reading — the index `scan_fix` takes, which
    /// is what makes the correction survive the page being read again by a
    /// better engine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<usize>,
}

/// What you are writing, and where it is kept.
#[derive(Serialize)]
pub struct Writing {
    pub name: String,
    pub text: String,
    /// The file it lives in — a `.ksav` document in your own layer, which is
    /// the whole of what "opens in real Ksav with zero conversion" means.
    pub path: String,
}

/// The whole settings surface, in one call (B13).
///
/// > *"There is no settings panel … This is a step backwards from what you are
/// > replacing."*
///
/// One command and one struct rather than a command per field: a panel that asks
/// eleven questions to draw itself is a panel that draws itself wrong once, and
/// the shortcut table has to come from `crate::keys` or the card and the keys
/// disagree.
#[derive(Serialize)]
pub struct SettingsView {
    pub pointing: crate::session::Pointing,
    /// How the shemos are written — see [`crate::shemos`].
    pub shemos: crate::shemos::Shemos,
    /// The hour the daf turns over — see [`crate::luach::at`] for why this is
    /// an hour a reader sets rather than a nightfall this application computes.
    pub day_turns_at: u8,
    pub text_size: u16,
    /// The mefarshim, sized on their own — see `Session::mefarshim_size`.
    pub mefarshim_size: u16,
    /// Which language the **seforim** are named in.
    pub language: crate::session::Language,
    /// And which language the **window** speaks. Two settings, because a reader
    /// asked for two: *"there should be 2 seperate commands."*
    pub interface: crate::session::Language,
    pub cite: girsa_cite::CiteStyle,
    pub showing: girsa_fix::Showing,
    pub theme: &'static str,
    /// The paper tint (C3), one of `theme`, `light`, `sepia`, `night`.
    pub paper: &'static str,
    pub hebrew_font: String,
    pub latin_font: String,
    pub line_height: u16,
    pub column_ch: u16,
    /// Whether the reading ruler is on (C8).
    pub ruler: bool,
    /// Whether the margin prints line addresses. Off by default.
    pub show_addresses: bool,
    /// Normal or high contrast (K1).
    pub contrast: &'static str,
    /// Stop animations and smooth scrolling (K1).
    pub still: bool,
    /// Optional link-count glyphs in the margin (E2).
    pub show_link_counts: bool,
    /// The narrowest and widest a pane may be, in tenths of a per cent.
    ///
    /// Sent because the window has to draw a drag inside them, **and it used to
    /// know them by heart**: `Math.min(85, Math.max(15, share))` in
    /// `layout.ts`, against `ratio.min(1000)` in `crate::workspace`. Two
    /// clamps, two answers, and the one that decided what a reader could
    /// actually do was the one in TypeScript.
    pub share_bounds: [u16; 2],
    /// Every shortcut, with what it is bound to now — the reader's binding where
    /// they set one, the shipped default where they did not.
    pub shortcuts: Vec<Shortcut>,
    /// The families the reader may pick from: what this machine has, as far as the
    /// window could tell us, plus what the stylesheet falls back to.
    pub fonts: Vec<String>,
}

#[derive(Serialize)]
pub struct Shortcut {
    pub id: &'static str,
    pub he: &'static str,
    pub en: &'static str,
    /// What it answers to now.
    pub bound: Option<String>,
    /// What it shipped bound to, so *reset* has something to reset to.
    pub shipped: &'static str,
}

/// Where the lane stands, as the settings panel and the search header show it.
#[derive(Serialize)]
pub struct LaneRow {
    /// `off`, `adrift` or `on`. Three states, drawn as three states.
    pub state: &'static str,
    /// The sentence for the header. `None` when the lane is off, which is not a
    /// line — there is no lane to be partial about.
    pub said: Option<String>,
    /// What the lane covers and what it does not. **Always present**, because a
    /// partial lane that reads as a complete one is what §9.9 exists to prevent.
    pub coverage: String,
    /// The model directory, as the reader set it.
    pub model: Option<String>,
    /// Whether Girsa may go and get one. False in a fresh install.
    pub may_fetch: bool,
    /// The whole library, rather than a list.
    pub everything: bool,
    /// The seforim chosen, with what is embedded of each.
    pub chosen: Vec<CoveredRow>,
    /// How many seforim on the shelf are not in the lane at all.
    pub outside: usize,
    /// Seforim whose vectors were made by another model and are not being read.
    pub other_model: Vec<String>,
    /// What `lane_bring` would fetch, with its licence — shown before the
    /// button does anything, because the terms are not Girsa's to grant.
    pub offer: ModelOffer,
}

#[derive(Serialize)]
pub struct CoveredRow {
    pub slug: String,
    pub title: String,
    pub wanted: usize,
    pub embedded: usize,
}

#[derive(Serialize)]
pub struct ModelOffer {
    pub name: &'static str,
    pub by: &'static str,
    pub licence: &'static str,
    pub about: &'static str,
    pub what: &'static str,
    pub bytes: u64,
}

/// One adjacent result.
#[derive(Serialize)]
pub struct NearRow {
    #[serde(flatten)]
    pub at: AtRow,
    pub text: String,
    pub nearness: f32,
}

/// What the lane answered. Six fields and all six are drawn.
#[derive(Serialize)]
pub struct LaneAnswer {
    /// The label these must be drawn under. From `girsa-lane`, worded once.
    pub label: &'static str,
    /// What the lane was measured to do, and at what size. From `girsa-lane`.
    pub measured: &'static str,
    pub near: Vec<NearRow>,
    pub coverage: String,
    /// Why there is nothing. Never an empty list with no reason attached.
    pub refused: Option<String>,
    /// Set when what was typed reads as a question, which is the one thing this
    /// lane is measured to be bad at — `girsa_lane::A_QUESTION`, worded once.
    ///
    /// `measured` says the same thing about every answer, which is where to
    /// start and not where to stop: a reader who has just typed a question is
    /// being handed a general caveat where the specific one applies, over ten
    /// plausible-looking rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asking: Option<&'static str>,
    /// Set when the ranking came off a signature shortlist rather than from
    /// reading every vector — `girsa_lane::SHORTLISTED`, worded once.
    pub shortlisted: Option<&'static str>,
    /// Set when some of the lane's hits named a place the shelf could not
    /// open and were dropped — the sentence composed where the count is
    /// known, so *showing six* can no longer pass for the whole answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unresolved: Option<String>,
}

/// How far a background job has got. One shape for both jobs.
#[derive(Serialize, Clone)]
pub struct LaneProgress {
    /// `bring`, `embed` or `done`.
    pub doing: &'static str,
    /// What it is working on — a file name, or a sefer's title.
    pub what: String,
    pub done: u64,
    pub of: u64,
    /// Set when the job stopped for a reason worth showing.
    pub trouble: Option<String>,
}

/// How far a drop has got (spec.md §5).
///
/// Its own type and not [`LaneProgress`]: the shapes happen to agree today and
/// the two jobs have nothing to do with each other, so one struct would be a
/// coincidence the next field added to either of them would end.
#[derive(Serialize, Clone)]
pub struct DropProgress {
    /// `read` while a file is being taken in, `done` when the drop is over.
    pub doing: &'static str,
    /// The file being read, by its name — the reader dropped it, so the name
    /// is what they will recognise.
    pub what: String,
    /// How many files are finished with, and how many were dropped.
    pub done: u64,
    pub of: u64,
}

/// One rung, with the count clicking it will give.
#[derive(Serialize)]
pub struct OfferRow {
    pub label: String,
    pub count: usize,
    /// What to send back to apply it.
    pub rung: String,
}

/// A rung of the ladder that could not be given a count, and why.
///
/// `girsa_search::ladder::Offers::refused` exists so that a missing chip is
/// not read as *there is nothing down that road*; the shell sent the offers
/// and dropped these, and so in the window that is what a refused rung was.
#[derive(Serialize)]
pub struct UnpricedRow {
    /// The rung's name, as an offer's is — or `mistyped`, for the mode that is
    /// priced beside the rungs.
    pub rung: String,
    /// The refusal, named: `too-many-forms: …`. Read by `trouble.ts`.
    pub why: String,
}

/// A mareh makom: where it lands, or what it could be.
///
/// **What happened, and no sentence.** This had a `said`, which for one place
/// was the place and for anything else was `Landing::describe` — *"… could be
/// 3 places"*, the engine's English, over a Hebrew list. The window has both
/// sentences and makes them from these.
#[derive(Serialize)]
pub struct LandingRow {
    /// What was typed.
    pub typed: String,
    /// How many places it could be: the ones here, and the ones the shelf
    /// could not rule out because the sefer is not on it.
    pub candidates: usize,
    /// One entry per candidate that is really there. **Never narrowed to one
    /// by this crate** — a choice is shown as a choice.
    pub places: Vec<PlaceRow>,
    pub near: Vec<NearMissRow>,
}

/// Something the reader may have meant, offered and never taken — by kind,
/// with the names in it, for the window to say.
#[derive(Serialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum NearMissRow {
    /// The sefer is on the shelf and has no such address.
    AddressNotThere { work: String, address: String },
    /// The sefer would answer it, and its text is not here.
    NotOnTheShelf { work: String },
    /// A title close to what was typed.
    OtherTitle { spelling: String },
}

#[derive(Serialize)]
pub struct PlaceRow {
    /// The place as a **person** says it — `שבת דף לא.`. Through
    /// [`crate::sending::cite_of`], the same formatter Ctrl+C uses, because the
    /// panel used to print `girsa:bavli/shabbat/31a` at a reader three times
    /// over while the copy of the same line said it properly.
    pub said: String,
    /// The ref, as the machine spells it. For the hover, and never the label.
    pub reference: String,
    pub id: String,
    pub work: String,
}

/// One place a word is said, as a row of a concordance (#48).
///
/// A place and the words around the word, and nothing else a search result
/// carries: no score, because every row matched the same form and none of them
/// matched it better; no badge, because the row is an entry in a count and not
/// a candidate to be weighed.
#[derive(Serialize)]
pub struct SaidRow {
    #[serde(flatten)]
    pub at: AtRow,
    /// The line around the word, cut by [`crate::enough::around`], with the
    /// word in a run of its own — the same shape a reading pane draws.
    pub runs: Vec<display::Run>,
}

/// A word, and every place the shelf says it (#48).
///
/// `girsa_search::concordance::Found`, as the window draws it. The counts are
/// the engine's and are carried rather than recounted here: `total` and
/// `seforim` are about **every** place, `places` is one stretch of them in
/// reading order, and a window that printed `places.len()` would be printing
/// the bound.
#[derive(Serialize)]
pub struct ConcordanceRow {
    /// The word as it was asked.
    pub form: String,
    /// The word the index was asked about — pointing off, the final folded.
    /// Said beside the count whenever it is not what was asked.
    pub indexed: String,
    /// Whether the two are the same word — the engine's own answer
    /// (`Found::as_typed`), so the window says *by the form …* exactly when a
    /// terminal would.
    pub as_typed: bool,
    pub total: usize,
    pub seforim: usize,
    /// How many places, in reading order, come before the first one here.
    pub from: usize,
    /// Where the stretch after this one starts — the engine's own answer
    /// (`Found::next`), absent at the end. The window asks for the rest with
    /// this number and never works one out.
    pub next: Option<usize>,
    pub places: Vec<SaidRow>,
}

/// One hit, as a row of results.
#[derive(Serialize)]
pub struct HitRow {
    #[serde(flatten)]
    pub at: AtRow,
    /// The text as printed, cut into runs — the same shape a reading pane
    /// draws, so a result reads like the page it came from and inline markup
    /// never reaches the window as markup.
    pub runs: Vec<display::Run>,
    /// Which page of a scan this is, where it is one. The row opens the viewer
    /// at it rather than a reading pane at a line that has no words in it.
    pub page: Option<usize>,
    /// Who read the words (spec.md §9.7's badge, W26). Absent for the corpus,
    /// which was not read off anything; `embedded` where the file said what its
    /// own words are; the engine's name and version where a machine guessed.
    ///
    /// **Badge them, don't demote them** — the row is where the score put it
    /// and this is printed beside it, because OCR text is dirtier and a reader
    /// is entitled to know which kind of result is in front of them.
    pub by: Option<String>,
    /// Whether that reader was an OCR engine, worked out here so the window
    /// does not parse the name.
    pub guessed: bool,
    /// The words of this hit that answered the query.
    ///
    /// Worked out by the search's own `Marker` — a literal search marks the
    /// words it asked for, a widened one marks the word that actually answered.
    /// Carried on the row because a page of a scan is highlighted with a
    /// **rectangle on the photograph** rather than a span of text, and the
    /// window cannot work out which words those are: searching the drawn text
    /// for what the reader typed finds nothing on a menukad page, which is most
    /// of them (spec.md §9.7 — *only the highlight differs*).
    pub marked: Vec<String>,
    /// The same words in the index's normal form — marks off, final letters
    /// folded — for comparing with a page's OCR words. Normalised here so the
    /// window has no second copy of the Hebrew rules.
    pub marked_normalized: Vec<String>,
}

/// One shelf above the sefer a gedolah is built round — somewhere its columns
/// could be kept for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GedolahShelf {
    pub key: String,
    /// What the bookcase calls it — [`crate::taxonomy::shelf_title`], the one
    /// rule for naming a shelf.
    pub title: String,
    /// Whether any classes are kept for it now.
    pub kept: bool,
}

/// One commentator on a gedolah, as the strip over the columns draws him.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GedolahClass {
    pub class: String,
    pub name: String,
    pub en_name: Option<String>,
    /// His seforim on this base. Empty where he has none.
    pub works: Vec<String>,
    /// `open`, `shut` or `absent` — [`crate::workspace::Standing`]. Worked out
    /// here because *is this column open* is a question about the layout, and
    /// the window was not going to be the second place that answers it.
    pub standing: crate::workspace::Standing,
    /// Whether he is one of the classes this gedolah was opened with. `false` is
    /// a column the reader opened since, or one on a tab nobody has kept.
    pub kept: bool,
}

/// The gedolah in front of the reader: a base text, the commentators beside it,
/// and where they could be kept (#44).
///
/// Sent with [`Opening`] and worked out for the tab being read, because the
/// strip it draws changes with every column opened or shut and the window
/// already asks for the state after each of those.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GedolahView {
    pub base: crate::PaneId,
    /// The shelf this tab was opened from, when it was opened as a gedolah.
    /// `None` is columns a reader built by hand and has not kept.
    pub kept: Option<GedolahShelf>,
    pub classes: Vec<GedolahClass>,
    /// Columns that are mefarshim on the base and name no author, by slug.
    /// They cannot be kept for a shelf — see [`crate::gedolah`] — and the strip
    /// says so rather than letting *keep* quietly leave them behind.
    pub unnamed: Vec<String>,
    /// The shelves the base stands on, nearest first.
    pub shelves: Vec<GedolahShelf>,
    /// How many commentators keeping would keep. Nought is *there is nothing
    /// here to keep* — and it is [`crate::gedolah::keeping`]'s count, so the
    /// button is offered exactly where the command behind it would not refuse.
    pub keeps: usize,
}

impl GedolahView {
    /// What there is to say about one tab, or `None` where there is nothing:
    /// a tab that is not a gedolah and has no mefaresh open beside its base.
    #[must_use]
    pub fn of(
        tab: &crate::Tab,
        shelf: &crate::shelf::Shelf,
        profiles: &crate::gedolah::Profiles,
    ) -> Option<Self> {
        let base = tab.base()?;
        let base_slug = tab.pane(base)?.slug.as_str();
        let row = |key: &str| GedolahShelf {
            key: key.to_string(),
            title: crate::taxonomy::shelf_title(key, shelf.arrangement(), shelf.shipped()),
            kept: profiles.of.contains_key(key),
        };
        let mut classes: Vec<GedolahClass> = tab
            .gedolah
            .iter()
            .flat_map(|gedolah| &gedolah.classes)
            .map(|class| GedolahClass {
                class: class.key.clone(),
                name: class.name.clone(),
                en_name: class.en_name.clone(),
                works: class.works.clone(),
                standing: tab.standing(class),
                kept: true,
            })
            .collect();
        let mut unnamed = Vec::new();
        for column in crate::gedolah::columns(tab, shelf) {
            let Some(key) = column.class else {
                unnamed.push(column.slug);
                continue;
            };
            if let Some(known) = classes.iter_mut().find(|class| class.class == key) {
                // A second sefer of a man already on the gedolah — opened since,
                // or one the shelf gained. It is his column, not a new class.
                if !known.works.contains(&column.slug) {
                    known.works.push(column.slug);
                    known.standing = crate::workspace::Standing::Open;
                }
                continue;
            }
            let Some((name, en_name)) = shelf.work(&column.slug).map(crate::gedolah::named) else {
                continue;
            };
            classes.push(GedolahClass {
                class: key,
                name,
                en_name,
                works: vec![column.slug],
                standing: crate::workspace::Standing::Open,
                kept: false,
            });
        }
        if tab.gedolah.is_none() && classes.is_empty() && unnamed.is_empty() {
            return None;
        }
        Some(Self {
            base,
            kept: tab.gedolah.as_ref().map(|gedolah| row(&gedolah.shelf)),
            classes,
            unnamed,
            shelves: crate::gedolah::shelves_above(shelf, base_slug)
                .iter()
                .map(|key| row(key))
                .collect(),
            keeps: crate::gedolah::keeping(tab, shelf).kept.len(),
        })
    }
}

/// A base sefer a commentator is printed on, with both names so the window
/// chooses the language (`names.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommentatorOn {
    pub slug: String,
    pub he_title: String,
    pub en_title: String,
}

/// One sefer whose attribution the catalogue qualifies, with the qualification
/// as written (#46).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommentatorDoubt {
    pub slug: String,
    pub he_title: String,
    pub en_title: String,
    /// The phrase the title carried, as written — `מיוחס ל`, `attributed to`.
    pub said: String,
    /// The name after the phrase, where it named one. `None` for `מיוחס לו`.
    pub to: Option<String>,
}

/// One commentator in the timeline (#46): who the corpus says he is, when, and
/// what he is on.
///
/// The register is grouped by normalized author name in `girsa_corpus::commentator`;
/// this is the row the window draws, in the order time puts people rather than
/// the order the catalogue files them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommentatorRow {
    pub key: String,
    pub name: String,
    pub also_called: Vec<String>,
    pub en_name: Option<String>,
    /// The era in the words a reader uses, where the years are not known.
    pub era: Option<String>,
    /// `1065–1115`, where `comp_date` gave years. `None` is undated, not zero.
    pub years: Option<String>,
    pub works: usize,
    pub on: Vec<CommentatorOn>,
    pub doubted: Vec<CommentatorDoubt>,
}

/// The register, in chronological order, as the timeline panel draws it (#46).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommentatorsView {
    pub people: Vec<CommentatorRow>,
    /// Commentaries the corpus carries with no author, counted rather than
    /// hidden in an empty row.
    pub anonymous: usize,
    /// Names on the shelf whose works declare no base sefer, so the register
    /// has no place to give them.
    pub unplaced: usize,
}

impl CommentatorsView {
    /// What the timeline's filter keeps, folded in Rust by `girsa_hebrew`.
    ///
    /// Matches a person's name, English name and the spellings also called by
    /// the corpus, preserving the register's order. Empty keeps everyone; an
    /// unmatched query keeps nobody rather than near-matching a different man.
    #[must_use]
    pub fn matching(&self, typed: &str) -> Self {
        let needle = crate::folding::for_filter(typed.trim());
        if needle.is_empty() {
            return self.clone();
        }
        let people = self
            .people
            .iter()
            .filter(|row| {
                std::iter::once(row.name.as_str())
                    .chain(row.en_name.as_deref())
                    .chain(row.also_called.iter().map(String::as_str))
                    .any(|name| crate::folding::for_filter(name).contains(&needle))
            })
            .cloned()
            .collect();
        Self {
            people,
            anonymous: self.anonymous,
            unplaced: self.unplaced,
        }
    }

    /// Build the timeline rows from the register of what is on the shelf.
    #[must_use]
    pub fn of(shelf: &crate::shelf::Shelf) -> Self {
        let register = girsa_corpus::commentator::Register::of(shelf.works());
        let named = |slug: &str, fallback_he: &str| {
            if let Some(work) = shelf.work(slug) {
                CommentatorOn {
                    slug: slug.to_string(),
                    he_title: work.he_title.to_string(),
                    en_title: work.en_title.to_string(),
                }
            } else {
                CommentatorOn {
                    slug: slug.to_string(),
                    he_title: fallback_he.to_string(),
                    en_title: String::new(),
                }
            }
        };
        let people = register
            .chronological()
            .into_iter()
            .map(|person| CommentatorRow {
                key: person.key.clone(),
                name: person.name.clone(),
                also_called: person.also_called.clone(),
                en_name: person.en_name.clone(),
                era: person.era_spoken().map(str::to_string),
                years: person.written(),
                works: person.works.len(),
                on: person.on.iter().map(|slug| named(slug, slug)).collect(),
                doubted: person
                    .works
                    .iter()
                    .filter_map(|work| match &work.attribution {
                        girsa_corpus::commentator::Attribution::Stated => None,
                        girsa_corpus::commentator::Attribution::Doubted { said, to } => {
                            let row = named(&work.slug, &work.he_title);
                            Some(CommentatorDoubt {
                                slug: row.slug,
                                he_title: row.he_title,
                                en_title: row.en_title,
                                said: said.clone(),
                                to: to.clone(),
                            })
                        }
                    })
                    .collect(),
            })
            .collect();
        Self {
            people,
            anonymous: register.anonymous(),
            unplaced: register.unplaced_count(),
        }
    }
}

/// What the window is holding when it opens, and after anything that changes
/// the shape of it.
///
/// The one row that was **not a struct at all** — fifteen keys built with
/// `serde_json::json!` in the shell, and a sixteenth hand-written copy of the
/// same shape in `dev-fixtures.rs` carrying nine of them. Six keys were missing
/// from the fixture and the fixture's own comment named five of the six, so the
/// comment documenting the drift had drifted.
#[derive(Serialize)]
pub struct Opening {
    pub workspace: crate::Workspace,
    pub pointing: crate::session::Pointing,
    /// How the shemos are written — see [`crate::shemos`]. Sent with the state
    /// because the pane redraws when it changes, exactly like the pointing.
    pub shemos: crate::shemos::Shemos,
    pub text_size: u16,
    /// The mefarshim, sized on their own — see `Session::mefarshim_size`.
    pub mefarshim_size: u16,
    /// How many seforim are on the shelf.
    pub works: usize,
    /// Something wrong the reader should be told about, or nothing.
    pub trouble: Option<String>,
    pub cite: girsa_cite::CiteStyle,
    /// Which language the seforim are named in, and which the window speaks.
    pub language: crate::session::Language,
    pub interface: crate::session::Language,
    /// The resolved shortcut table (B13), keyed by the one spelling of each
    /// combination. Sent with the state because a `keydown` handler has to
    /// decide synchronously whether to swallow the key, and cannot await.
    pub keys: std::collections::BTreeMap<String, String>,
    pub look: crate::session::Look,
    /// The per-sefer Hebrew fonts chosen by the reader (C3), slug → family.
    pub book_fonts: std::collections::BTreeMap<String, String>,
    /// Per-sefer paper/width overrides (K2), slug → what was chosen.
    pub book_looks: std::collections::BTreeMap<String, BookLook>,
    /// What a pane may be squeezed to, from [`crate::workspace`]. Sent because
    /// `layout.ts` has to draw a drag inside them and **used to know them by
    /// heart** — `Math.min(85, Math.max(15, share))` against `ratio.min(1000)`
    /// in Rust, which is two clamps with two answers.
    pub share_bounds: [u16; 2],
    /// Why the desk is not paired, or nothing.
    pub pairing: Option<String>,
    pub showing: girsa_fix::Showing,
    /// How many corrections your layer holds.
    pub fixes: usize,
    /// How many candidates are waiting in the OCR queue.
    pub suspects: usize,
    /// The base text and its mefarshim in the tab being read, where there
    /// are any to keep for a shelf (#44).
    pub gedolah: Option<GedolahView>,
}

/// The siman's title at the head of this segment, if it carries one.
///
/// Two halves, and both are needed. [`display::opens_a_siman`] reads the shape
/// — an opening run closed by a line break, which is `<b>…</b><br>` and is not a
/// dibur hamatchil. This adds the place: **the first se'if of a siman**, because
/// that is the only address a siman's title can be at, and it turns a rule that
/// is right 3,299 times out of 3,300 into one that cannot be wrong at all.
///
/// A heading segment already saying it is a heading does not need this, and is
/// left alone.
///
/// Counted over **the runs the line is about to carry**, not over a second
/// reading of the segment: taking the nikud out can empty a run, and a count
/// taken from a different list of runs than the one the window receives is a
/// heading that ends one run early on exactly the menukad seforim.
fn opens_a_siman(segment: &girsa_corpus::import::Segment, runs: &[display::Run]) -> usize {
    if segment.kind != girsa_corpus::import::SegmentKind::Text {
        return 0;
    }
    // `["1", "1"]` in the Shulchan Arukh, `["yoreh_deah", "1", "1"]` in the
    // Tur, which is one work holding four chalakim. Either way the se'if is the
    // last level, and a siman's title sits on its first.
    if segment.id.path().len() < 2 || segment.id.path().last().map(String::as_str) != Some("1") {
        return 0;
    }
    display::opens_a_siman(runs)
}

impl Line {
    /// One line, drawn — corrections and all.
    ///
    /// The one place a line is built, because a line built two ways is a line
    /// that is corrected in the pane and printed in the search result. It was a
    /// free function in the shell, which is a fine place for it right up to the
    /// moment `dev-fixtures.rs` has to draw a line too — and it did, and it
    /// hand-rolled four of this struct's six fields instead.
    /// # The lexicon, and why only your own writing gets one
    ///
    /// `lexicon` is what turns a citation typed into a note into somewhere to
    /// go (W19). It is used **only when the work is yours** —
    /// [`girsa_corpus::work::Source::Mine`], which covers both a note and a
    /// sefer you dropped in — and that is a rule and not a shortcut.
    ///
    /// A sefer from Sefaria already has a link layer: 1.4 million edges built
    /// from `links0.csv` by somebody who had the whole corpus in front of them,
    /// drawn in the links panel and repairable there. Linkify is three narrow
    /// rules over a string. Running it over Berakhot as well would lay a weaker
    /// set of edges beside a stronger one on the same words, and the reader
    /// would have no way to tell which was which. Your own writing has no link
    /// layer at all, and no prospect of one, which is the whole reason the
    /// words have to answer for themselves.
    ///
    /// Pass `None` where there is no lexicon — `girsa-import` may not have run
    /// — and nothing is linkified, which is the right failure: a citation that
    /// is plain text is a citation you can still read.
    #[must_use]
    pub fn of(
        sefer: &crate::Open,
        segment: &girsa_corpus::import::Segment,
        pointing: crate::session::Pointing,
        shemos: crate::shemos::Shemos,
        style: girsa_cite::CiteStyle,
        lexicon: Option<&girsa_ref::Lexicon>,
    ) -> Self {
        let addresser = crate::sending::Addresser::new(&sefer.work, Some(sefer.sections()));
        Self::of_with(sefer, segment, pointing, shemos, style, lexicon, &addresser)
    }

    /// The same, with the sefer's address facts prepared once for a whole window.
    ///
    /// [`Line::of`] builds an [`Addresser`](crate::sending::Addresser) per line,
    /// which is right for a single row (a correction redraw, a print sheet's
    /// helper) and needlessly repeats for the six hundred lines of a window.
    /// The shell's reading commands call this with one addresser for the whole
    /// slice — see `Addresser`'s own note for what stops being rebuilt per
    /// line. The line is otherwise built by the same body, so there is one
    /// answer to what a line says.
    #[must_use]
    pub fn of_with(
        sefer: &crate::Open,
        segment: &girsa_corpus::import::Segment,
        pointing: crate::session::Pointing,
        shemos: crate::shemos::Shemos,
        style: girsa_cite::CiteStyle,
        lexicon: Option<&girsa_ref::Lexicon>,
        addresser: &crate::sending::Addresser<'_>,
    ) -> Self {
        let corrected = sefer.correction(&segment.id);
        // The text the pane is about to draw, and the one linkify is run over.
        // Not `segment.text`: taking the nikud out shortens the string, and a
        // citation found in the pointed text and reported against the stored
        // text lands a few letters to the left of the words it was about.
        // **The shemos first, then the pointing.** The rule that tells `אֵל`
        // from `אֶל` is the nikud on the alef, so a page drawn without nikud
        // would lose the only evidence there is. Every substitution is one
        // letter for one letter (`crate::shemos`), so doing it first costs
        // nothing: every offset below still lands where it did.
        let said = crate::shemos::written(&segment.text, shemos);
        let shown = display::pointed(&said, pointing);
        let cites = match lexicon {
            Some(lexicon) if sefer.work.source == girsa_corpus::work::Source::Mine => {
                crate::linkify(lexicon, &shown)
            }
            _ => Vec::new(),
        };
        let runs = display::runs_citing(&shown, &[], &cites);
        // The margin says what a citation would say — and only the part of it
        // that is about *this* line. See `printed_address_split_in`: a Mishnah
        // printed its perek on all six of its mishnayos, in a 3.4em column.
        let (above, leaf) = addresser.split(&segment.id, style);
        Self {
            id: segment.id.to_string(),
            // **The margin says what a citation would say.** It used to be
            // `SegmentId::address` — the id's own spelling of where it is,
            // never meant to be read by a person — so a Hebrew daf carried
            // `30b:11` and `31a:4` down its side while `girsa_cite` one call
            // away rendered the same place as `שבת דף לא. שורה א'`. One
            // formatter now: `crate::sending::printed_address`.
            address: leaf,
            above,
            kind: segment.kind.as_str(),
            opens: opens_a_siman(segment, &runs),
            runs,
            fixed: corrected.map_or_else(Vec::new, |c| {
                c.applied
                    .iter()
                    .map(|a| FixMark::of(a, true))
                    .chain(c.noted.iter().map(|a| FixMark::of(a, false)))
                    .collect()
            }),
            printed: corrected.map(|_| {
                display::Shown::of(
                    &crate::shemos::written(sefer.as_printed(&segment.id), shemos),
                    pointing,
                )
                .text()
                .to_string()
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(title: &str, edited: u64) -> NoteRow {
        NoteRow {
            slug: format!("note/{title}"),
            name: title.to_string(),
            title: title.to_string(),
            opening: String::new(),
            tags: Vec::new(),
            paragraphs: 0,
            edited,
            on: Vec::new(),
        }
    }

    fn patch(id: &str, when: u64) -> PatchRow {
        PatchRow {
            id: id.to_string(),
            segment: String::new(),
            work: String::new(),
            title: String::new(),
            address: String::new(),
            kind: "text",
            was: String::new(),
            now: String::new(),
            who: String::new(),
            when,
            note: None,
            source: None,
        }
    }

    #[test]
    fn notes_are_newest_first() {
        let mut rows = vec![note("א", 10), note("ב", 30), note("ג", 20)];
        NoteRow::newest_first(&mut rows);
        assert_eq!(
            rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
            ["ב", "ג", "א"]
        );
    }

    #[test]
    fn two_notes_written_in_the_same_second_do_not_swap_places() {
        // Which is what happens when one errand writes both. Without the
        // tiebreak the order was the shelf's map iteration, and the panel
        // reordered itself between two openings with nothing having changed.
        let mut rows = vec![note("ג", 10), note("א", 10), note("ב", 10)];
        NoteRow::newest_first(&mut rows);
        let once: Vec<String> = rows.iter().map(|r| r.title.clone()).collect();
        rows.reverse();
        NoteRow::newest_first(&mut rows);
        let twice: Vec<String> = rows.iter().map(|r| r.title.clone()).collect();
        assert_eq!(once, twice);
        assert_eq!(once, ["א", "ב", "ג"]);
    }

    #[test]
    fn a_correction_queue_is_read_from_the_top() {
        let mut rows = vec![patch("a", 1), patch("b", 3), patch("c", 2)];
        PatchRow::newest_first(&mut rows);
        assert_eq!(
            rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            ["b", "c", "a"]
        );
    }

    #[test]
    fn the_timeline_filter_folds_names_like_every_other_search() {
        let row = |key: &str, name: &str, also: &[&str], en: Option<&str>| CommentatorRow {
            key: key.to_string(),
            name: name.to_string(),
            also_called: also.iter().map(|s| (*s).to_string()).collect(),
            en_name: en.map(str::to_string),
            era: None,
            years: None,
            works: 1,
            on: Vec::new(),
            doubted: Vec::new(),
        };
        let view = CommentatorsView {
            people: vec![
                row("rashi", "רש״י", &["רש\"י"], Some("Rashi")),
                row("rambam", "רמב\"ם", &[], Some("Maimonides")),
            ],
            anonymous: 3,
            unplaced: 2,
        };
        assert_eq!(view.matching("").people.len(), 2);
        assert_eq!(view.matching("רש\"י").people[0].key, "rashi");
        assert_eq!(view.matching("rashi").people[0].key, "rashi");
        assert_eq!(view.matching("רי\"ש").people.len(), 0);
        assert_eq!(view.matching("רמבם").people[0].key, "rambam");
        assert!(view.matching("זזזז").people.is_empty());
        // Counts of what the register cannot place do not change with a filter.
        let filtered = view.matching("rashi");
        assert_eq!((filtered.anonymous, filtered.unplaced), (3, 2));
    }

    #[test]
    fn two_corrections_stamped_in_the_same_second_hold_still() {
        let mut rows = vec![patch("c", 5), patch("a", 5), patch("b", 5)];
        PatchRow::newest_first(&mut rows);
        assert_eq!(
            rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
    }
}
