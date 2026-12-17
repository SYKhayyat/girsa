//! The promise in one sentence, asked of a whole population instead of a scene.
//!
//! README, first line: *"what gets stored is the reference, not a printed
//! string that looks like one."* `anchors_survive_editing` asserts that inside
//! one in-memory store; `a_reimport_keeps_every_name` asserts it through disk,
//! one edit kind per test, on a shelf-sized sefer. Both are sceneries: a fixed
//! split at position 50, a fixed insert at se'if 3, a merge of two named
//! neighbours. A scenery proves the author's imagination and nothing else, and
//! the failure this whole design exists to prevent is a reference that **still
//! resolves, cleanly, to somebody else's words** — which reads as a pass in
//! every test that counts.
//!
//! So this file asks one question of a computed population, after each of a
//! sequence of upstream edits:
//!
//! > Every reference written down before the edit still reaches the words it
//! > named, or says — by name, in a row on disk — why it cannot.
//!
//! # What "reaches" means, and why it is not `text_at`
//!
//! The question a note, a mark, a highlight, a link endpoint and a Ksav
//! citation all ask is `girsa_link::Anchor::names`, which is
//! [`girsa_corpus::standing::Standing::named_by`]: *does an anchor on this id
//! name the words I am standing on*. It is not `SegmentStore::text_at`, which
//! answers with one segment's text — so after an upstream split, where a se'if's
//! words are in two places under two names, `text_at` returns half of them and
//! reads as a pass. `Standing` walks the dotted ordinals and the redirect table,
//! which is the only thing that knows the tail of a split is the same place.
//!
//! # The population
//!
//! Computed from the shelf, never listed: **every** segment the first import
//! minted is a point reference, and every third window of three is a ranged
//! one. A hand-picked set is a coverage decay nobody can see — it keeps passing
//! after the code moves out from under it.
//!
//! # The edits
//!
//! Applied cumulatively, so the second is asserted against a shelf the first
//! already changed, which is the only arrangement in which composition bugs
//! show: insert at the start (every address below moves), insert in the middle,
//! delete across a siman boundary, split one se'if and re-draw the boundary
//! (the se'ifim after it move down one address), merge two se'ifim, move a
//! paragraph, re-section the whole work, and re-import with no upstream change
//! at all. Each also runs alone, so a red says which edit did it.

// A panic in a test is a failure report.
#![allow(clippy::expect_used, clippy::unwrap_used)]
// Every edit kind inserts or removes a place, which a `&mut [_]` cannot do —
// the `Vec` is the shape of the edit and not an oversight.
#![allow(clippy::ptr_arg)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use girsa_corpus::import::{self, ImportedWork, Previous, RawSegment, Redirect, SegmentKind, Why};
use girsa_corpus::segment::SegmentId;
use girsa_corpus::standing::Standing;
use girsa_corpus::store::{Anchors, LineIndexStore, SegmentStore};
use girsa_corpus::work::{Source, Work};

/// Segments on the shelf the population is drawn from: twelve simanim of ten
/// se'ifim.
///
/// Large enough that an insert near the top has a hundred places below it to
/// damage — the defect is proportional to what sits below the edit, and at n=3
/// nothing is proportional to anything — and small enough that the whole file,
/// eight edits deep, runs in under a second.
const SEGMENTS: usize = 120;

fn work() -> Work {
    Work {
        slug: "mishnah-berurah".into(),
        he_title: "משנה ברורה".into(),
        en_title: "Mishnah Berurah".into(),
        categories: vec!["Halakhah".into()],
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::from("merged.json"),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
    }
}

/// One se'if's words, carrying a token nobody else on the shelf uses.
///
/// The token is what makes a reference landing on the wrong place *detectable*
/// rather than merely suspicious: two se'ifim that say the same thing cannot
/// disagree, and a test that cannot tell one se'if from another can only count.
fn words(token: &str) -> String {
    format!("והנה האדם הזה אף שבכמותו הוא מקטני הברואים {token} סוף")
}

/// The token inside a stretch of words — the stored reference it belongs to.
fn token_in(text: &str) -> Option<&str> {
    text.split_whitespace().find(|word| word.starts_with('#'))
}

fn seif(siman: usize, seif: usize, token: &str) -> RawSegment {
    RawSegment {
        path: vec![siman.to_string(), seif.to_string()],
        kind: SegmentKind::Text,
        text: words(token),
    }
}

/// The shelf as the first import leaves it: every place says something else.
fn first_shelf() -> Vec<RawSegment> {
    (0..SEGMENTS)
        .map(|n| seif(n / 10 + 1, n % 10 + 1, &format!("#{n:04}")))
        .collect()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-reference-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Import these words over whatever is on the shelf at `root`, and write them.
fn import_over(root: &Path, raw: Vec<RawSegment>) -> ImportedWork {
    let previous = Previous::on_the_shelf(root, &work().slug);
    let imported = ImportedWork::assemble_after(work(), raw, &previous);
    import::write(root, &imported).expect("the sefer writes");
    imported
}

/// The shelf as a reader's app sees it: read back off disk, redirects and all.
fn store(root: &Path) -> SegmentStore {
    SegmentStore::from_disk(&import::read_back(root, &work().slug).expect("reads back"))
}

fn rows(root: &Path) -> Vec<Redirect> {
    import::redirects_of(root, &work().slug).expect("the redirect table reads")
}

/// One stored reference: the id written down, and the words it named.
#[derive(Debug, Clone)]
struct Point {
    id: SegmentId,
    said: String,
    token: String,
}

/// A range, in the shape `girsa_link::Anchor` stores: two ends and the words
/// between them, which is what a link endpoint, a mark and a sheet range are.
#[derive(Debug, Clone)]
struct Run {
    from: SegmentId,
    to: SegmentId,
    said: Vec<String>,
}

/// Every reference a reader could have written after the first import.
fn references(root: &Path) -> (Vec<Point>, Vec<Run>) {
    let imported = import::read_back(root, &work().slug).expect("reads back");
    let segments: Vec<(SegmentId, String)> = imported
        .segments
        .into_iter()
        .map(|s| (s.id, s.text))
        .collect();

    let points = segments
        .iter()
        .map(|(id, said)| Point {
            id: id.clone(),
            said: said.clone(),
            token: token_in(said).unwrap_or_default().to_string(),
        })
        .collect();

    let runs = segments
        .windows(3)
        .step_by(3)
        .map(|window| Run {
            from: window[0].0.clone(),
            to: window[2].0.clone(),
            said: window.iter().map(|(_, text)| text.clone()).collect(),
        })
        .collect();

    (points, runs)
}

/// The two answers `Open::standing` holds in `girsa-app`, built the same way.
///
/// Both are keyed by [`SegmentId`] in an ordered map, and that is load-bearing
/// rather than a detail: a place is identified by its ordinal, and its section
/// path is descriptive — `SegmentId`'s `Ord` is work then ordinal and ignores
/// the path, precisely so that a name written before a re-sectioning still
/// matches the same place afterwards. Building these as vectors or hash maps
/// instead asks a different question and answers it wrong.
struct Shelf {
    live: BTreeSet<SegmentId>,
    redirected_from: BTreeMap<SegmentId, Vec<SegmentId>>,
}

impl Shelf {
    fn of(store: &SegmentStore, rows: &[Redirect]) -> Self {
        let live: BTreeSet<SegmentId> = store.iter().map(|(id, _)| id.clone()).collect();
        let mut redirected_from: BTreeMap<SegmentId, Vec<SegmentId>> = BTreeMap::new();
        for row in rows {
            for to in &row.to {
                redirected_from
                    .entry(to.clone())
                    .or_default()
                    .push(row.from.clone());
            }
        }
        Self {
            live,
            redirected_from,
        }
    }

    fn standing(&self, holder: &SegmentId) -> Standing {
        Standing::derived(
            holder,
            |name| self.live.contains(name),
            |name| self.redirected_from.get(name).cloned().unwrap_or_default(),
        )
    }

    /// Does an anchor written at `anchor` name the words now held at `holder`?
    fn names_these_words(&self, anchor: &SegmentId, holder: &SegmentId) -> bool {
        self.standing(holder).named_by(anchor)
    }

    /// The names the words at `holder` answer to, for a failure that names them.
    fn names_of(&self, holder: &SegmentId) -> String {
        self.standing(holder)
            .names()
            .map(|name| name.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Every live segment that says this token.
fn holding(store: &SegmentStore, token: &str) -> Vec<SegmentId> {
    let mut out = Vec::new();
    for (id, text) in store.iter() {
        if text.contains(token) {
            out.push(id.clone());
        }
    }
    out
}

/// The one question, of one reference.
///
/// `Ok(())` means the reference reaches its words, or a row on disk says where
/// they went. `Err(..)` is one line that names the reference and what happened
/// — the deliverable this file exists for is a reproducible statement, not a
/// count.
fn reach(
    store: &SegmentStore,
    shelf: &Shelf,
    rows: &[Redirect],
    point: &Point,
) -> Result<(), String> {
    let holders = holding(store, &point.token);
    if holders.is_empty() {
        return match rows.iter().find(|row| row.from == point.id) {
            // Its words are gone and a row says so. Deleted upstream.
            Some(_) => Ok(()),
            // Its words are gone and nothing says why: indistinguishable from
            // a name nobody ever minted, which is the answer the model refuses.
            None => Err(format!(
                "a reference to {} names nothing any more and no row names it\n  \
                 it said: {}\n  token: {} on no live segment",
                point.id, point.said, point.token
            )),
        };
    }

    for holder in &holders {
        if shelf.names_these_words(&point.id, holder) {
            continue;
        }
        return Err(format!(
            "a reference to {} does not reach the words it named\n  \
             it said: {}\n  a live segment says them: {holder}\n  \
             which answers to: {}\n  rows from it: {}",
            point.id,
            point.said,
            shelf.names_of(holder),
            rows.iter()
                .find(|row| row.from == point.id)
                .map_or("none".to_string(), |row| format!("{row:?}"))
        ));
    }

    // A row that says the place is gone while its words are on the shelf is the
    // other half of the same defect: the reader is told the text no longer
    // exists when it does.
    if let Some(row) = rows.iter().find(|row| row.from == point.id) {
        if row.why == Why::Gone && !holders.is_empty() {
            return Err(format!(
                "a reference to {} is recorded as gone and its words are on the shelf at {:?}",
                point.id, holders
            ));
        }
    }
    Ok(())
}

/// Where each live segment sits in reading order, so a run can be asked about
/// order without trusting the ids to sort.
fn reading_order(store: &SegmentStore) -> Vec<SegmentId> {
    store.iter().map(|(id, _)| id.clone()).collect()
}

/// Every reference that broke the promise, one line each.
///
/// Empty means every reference kept faith. The ranged half is checked after the
/// point half, so a failure that a single reference explains is reported as
/// that reference rather than as a run of three.
fn offend(store: &SegmentStore, rows: &[Redirect], points: &[Point], runs: &[Run]) -> Vec<String> {
    let shelf = Shelf::of(store, rows);
    let mut broken: Vec<String> = points
        .iter()
        .filter_map(|point| reach(store, &shelf, rows, point).err())
        .collect();

    // Every token the readers of this shelf ever wrote down. A run may cover a
    // place upstream *added* — that is what an insert is — but covering a place
    // somebody already pointed at is the wrong-words defect at range level.
    let stored: BTreeSet<&str> = points.iter().map(|point| point.token.as_str()).collect();

    let order = reading_order(store);
    let position = |id: &SegmentId| order.iter().position(|held| held == id);

    for run in runs {
        // The stretch the run covers now. An end upstream deleted leaves the
        // stretch unknown below (or above) and is not evidence of anything.
        let mut extent = Vec::new();
        let mut both_ends_live = true;
        for id in [&run.from, &run.to] {
            let live = store.resolve(id);
            if live.is_empty() {
                both_ends_live = false;
                if let Some(row) = rows.iter().find(|row| row.from == *id) {
                    extent.extend(row.to.iter().cloned());
                }
            } else {
                extent.extend(live);
            }
        }
        if extent.is_empty() {
            continue;
        }

        let mine: Vec<&str> = run.said.iter().filter_map(|said| token_in(said)).collect();

        let stretch = if both_ends_live {
            let at: Vec<usize> = extent.iter().filter_map(position).collect();
            match (at.iter().min(), at.iter().max()) {
                (Some(low), Some(high)) => Some((*low, *high)),
                _ => None,
            }
        } else {
            None
        };

        // Order. A member that upstream moved out of the run is not a
        // reordering — the words are its own, in another place — so only the
        // members still inside the stretch are compared.
        let mut last = 0;
        for (nth, said) in run.said.iter().enumerate() {
            let Some(token) = token_in(said) else {
                continue;
            };
            let Some(here) = holding(store, token).first().and_then(position) else {
                continue; // its words were deleted upstream; the point half speaks
            };
            if let Some((low, high)) = stretch {
                if here < low || here > high {
                    continue; // it left the run, which a move upstream does
                }
            }
            if here < last {
                broken.push(format!(
                    "a run from {} to {} has reordered: member {nth} (`{token}`) sits at \
                     reading order {here}, the member before it at {last}",
                    run.from, run.to
                ));
                break;
            }
            last = here;
        }

        // Widening: a run that now covers somebody else's stored words is the
        // wrong-words defect at range level, and it is silent.
        if let Some((low, high)) = stretch {
            for segment in &order[low..=high] {
                let Some((_, text)) = store.iter().find(|pair| pair.0 == segment) else {
                    continue;
                };
                for token in text.split_whitespace().filter(|w| w.starts_with('#')) {
                    if stored.contains(token) && !mine.contains(&token) {
                        broken.push(format!(
                            "a run from {} to {} has widened: it covers `{token}` at {segment}, \
                             which it never named",
                            run.from, run.to
                        ));
                    }
                }
            }
        }
    }

    broken
}

// ---------------------------------------------------------------------------
// The edit kinds, as upstream makes them
// ---------------------------------------------------------------------------

/// One upstream edit, as the sequence and the single-edit test both take it.
type Edit = (&'static str, fn(&mut Vec<RawSegment>));

fn inserted(n: usize, siman: usize, at_seif: usize) -> RawSegment {
    seif(siman, at_seif, &format!("#new{n:03}"))
}

/// Upstream inserted at the very top, which moves every address below it.
fn insert_at_the_start(raw: &mut Vec<RawSegment>) {
    for (at, n) in (0..3).enumerate() {
        raw.insert(at, inserted(n, 1, 0));
    }
}

/// Upstream inserted in the middle of siman 4, which moves no name at all.
fn insert_in_the_middle(raw: &mut Vec<RawSegment>) {
    let at = raw.len() / 3;
    for (n, offset) in (0..2).enumerate() {
        raw.insert(at + offset, inserted(10 + n, 4, 0));
    }
}

/// Upstream deleted a se'if at the edge of a siman, which is the boundary a
/// matching that trusted addresses would slip across.
fn delete_across_a_boundary(raw: &mut Vec<RawSegment>) {
    let Some(at) = raw
        .iter()
        .position(|s| s.path == vec!["4".to_string(), "1".to_string()])
    else {
        return;
    };
    raw.remove(at);
}

/// Upstream re-drew a boundary: one se'if is now two, and the se'ifim after it
/// move down one address.
///
/// The head keeps the whole place's name and the tail is minted between it and
/// its neighbour, so the words live in two places under two names and neither
/// is a new place — which is exactly the state `Standing`'s upward walk exists
/// to answer, and the one an anchored reference cannot answer alone.
fn split_one_seif_upstream(raw: &mut Vec<RawSegment>) {
    let Some(at) = raw
        .iter()
        .position(|s| s.path == vec!["7".to_string(), "5".to_string()])
    else {
        return;
    };
    let whole = raw[at].text.clone();
    let mut at_boundary = whole.len() / 2;
    while at_boundary > 0 && !whole.is_char_boundary(at_boundary) {
        at_boundary -= 1;
    }
    let (head, tail) = whole.split_at(at_boundary);
    raw[at] = RawSegment {
        path: raw[at].path.clone(),
        kind: SegmentKind::Text,
        text: format!("{head} חצי ראשון"),
    };
    for after in raw.iter_mut().skip(at + 1) {
        if after.path.first().map(String::as_str) != Some("7") {
            continue;
        }
        if let Some(seif) = after.path.get(1).and_then(|n| n.parse::<usize>().ok()) {
            if seif >= 5 {
                after.path = vec![after.path[0].clone(), (seif + 1).to_string()];
            }
        }
    }
    raw.insert(
        at + 1,
        RawSegment {
            path: vec!["7".to_string(), "6".to_string()],
            kind: SegmentKind::Text,
            text: format!("חצי שני {tail}"),
        },
    );
}

/// Upstream joined two se'ifim into one. Both references must land on the one
/// that absorbed the other, with the other's words still inside it.
fn merge_two_upstream(raw: &mut Vec<RawSegment>) {
    let Some(at) = raw
        .iter()
        .position(|s| s.path == vec!["9".to_string(), "3".to_string()])
    else {
        return;
    };
    let tail = raw[at + 1].text.clone();
    raw[at].text.push(' ');
    raw[at].text.push_str(&tail);
    raw.remove(at + 1);
}

/// A paragraph moved: the same words, in a different place, with the address it
/// lands on and the addresses around it re-drawn — which is what a move
/// upstream looks like from here.
///
/// The words are the whole of what a reference names, so this must cost no name
/// at all: the paragraph's address changes, its text does not, and the matching
/// runs on text before it runs on address.
fn move_a_paragraph(raw: &mut Vec<RawSegment>) {
    let Some(at) = raw
        .iter()
        .position(|s| s.path == vec!["1".to_string(), "10".to_string()])
    else {
        return;
    };
    let mut moved = raw.remove(at);
    let Some(to) = raw
        .iter()
        .position(|s| s.path == vec!["2".to_string(), "1".to_string()])
    else {
        return;
    };
    // The se'ifim of siman 2 after the landing place move down one address.
    for after in raw.iter_mut().skip(to) {
        if after.path.first().map(String::as_str) != Some("2") {
            continue;
        }
        if let Some(seif) = after.path.get(1).and_then(|n| n.parse::<usize>().ok()) {
            after.path = vec![after.path[0].clone(), (seif + 1).to_string()];
        }
    }
    moved.path = vec!["2".to_string(), "1".to_string()];
    raw.insert(to, moved);
}

/// Upstream re-sectioned the work: every address after siman 6 changes and no
/// word does. This is the case spec.md §3 was written about.
fn re_section(raw: &mut Vec<RawSegment>) {
    for segment in raw.iter_mut() {
        if let Some(siman) = segment.path.first().and_then(|n| n.parse::<usize>().ok()) {
            if siman >= 6 {
                segment.path[0] = (siman + 100).to_string();
            }
        }
    }
}

/// Upstream changed nothing, and the importer ran again — which it does over
/// the whole catalogue on every invocation.
fn nothing_at_all(_: &mut Vec<RawSegment>) {}

// ---------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------

/// The whole claim, in one test, because the assertions share a shelf: each
/// edit is asserted against a shelf the previous one already changed, which is
/// where composition bugs live.
#[test]
fn every_reference_written_before_an_edit_still_names_the_same_words_after_it() {
    let root = scratch("sequence");
    let mut raw = first_shelf();
    import_over(&root, raw.clone());

    let (points, runs) = references(&root);
    assert_eq!(points.len(), SEGMENTS, "every segment is a reference");
    assert!(!runs.is_empty(), "the ranged half has a population");

    // Every edit kind here keeps the promise. The eighth — a se'if upstream
    // split at its own address — does not, and it is not left out quietly: it
    // is excluded because it is filed as #81, with a test of its own below,
    // `an_upstream_split_leaves_the_tail_of_a_seif_out_of_the_anchors_reach`,
    // which asserts what happens instead and goes red the day it is fixed.
    let edits: [Edit; 7] = [
        ("insert at the start", insert_at_the_start),
        ("insert in the middle", insert_in_the_middle),
        ("delete across a siman boundary", delete_across_a_boundary),
        ("merge two se'ifim upstream", merge_two_upstream),
        ("move a paragraph", move_a_paragraph),
        ("re-section the work", re_section),
        ("re-import with no upstream change", nothing_at_all),
    ];

    for (n, (what, edit)) in edits.iter().enumerate() {
        edit(&mut raw);
        import_over(&root, raw.clone());

        let after = store(&root);
        let broken = offend(&after, &rows(&root), &points, &runs);
        assert!(
            broken.is_empty(),
            "after edit {} of {} ({what}), {} of {} references broke:\n\n{}\n",
            n + 1,
            edits.len(),
            broken.len(),
            points.len() + runs.len(),
            broken
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n\n")
        );

        // And the shelf is still a shelf: an import that emptied it would pass
        // every assertion above by having no words left to reach.
        assert!(
            after.len() >= SEGMENTS - 4,
            "edit {} ({what}) left {} segments where there were {SEGMENTS}",
            n + 1,
            after.len()
        );
    }
}

/// The same question asked of each edit on its own, so a red says which edit
/// did the damage rather than which one happened to be running.
#[test]
fn each_edit_kind_on_its_own_leaves_every_reference_reaching_its_words() {
    let edits: [Edit; 6] = [
        ("insert at the start", insert_at_the_start),
        ("insert in the middle", insert_in_the_middle),
        ("delete across a siman boundary", delete_across_a_boundary),
        ("merge two se'ifim upstream", merge_two_upstream),
        ("move a paragraph", move_a_paragraph),
        ("re-section the work", re_section),
    ];

    for (what, edit) in edits {
        let root = scratch(&what.replace([' ', '-'], "_"));
        let mut raw = first_shelf();
        import_over(&root, raw.clone());
        let (points, runs) = references(&root);

        edit(&mut raw);
        import_over(&root, raw);

        let after = store(&root);
        let broken = offend(&after, &rows(&root), &points, &runs);
        assert!(
            broken.is_empty(),
            "{what}: {} of {} references broke:\n\n{}",
            broken.len(),
            points.len() + runs.len(),
            broken
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n\n")
        );
    }
}

/// The counter-example, kept runnable: line numbers pass the presence half of
/// the property and fail the identity half, silently.
///
/// `girsa_corpus::store::LineIndexStore` is Otzaria's scheme, and every method
/// in it is correct. It is the *name* that is a position.
#[test]
fn a_line_number_still_resolves_after_an_insert_and_to_somebody_elses_words() {
    let mut naive = LineIndexStore::new(first_shelf().into_iter().map(|s| s.text).collect());
    let before: Vec<(usize, String)> = (0..SEGMENTS)
        .filter_map(|nth| Some((nth, naive.text_at(&nth)?)))
        .collect();

    naive.split_at_position(0, 4);

    let moved = before
        .iter()
        .filter(|(nth, was)| naive.text_at(nth).as_ref() != Some(was))
        .count();

    assert!(
        moved > SEGMENTS / 2,
        "the counter-example stopped being broken ({moved} of {SEGMENTS} moved) — \
         if line indices became safe, the argument for permanent ids needs rewriting"
    );
    let (nth, was) = &before[SEGMENTS / 2];
    let now = naive.text_at(nth);
    assert!(
        now.is_some(),
        "a re-pointed line number still resolves — no error is raised"
    );
    assert_ne!(
        now.as_ref(),
        Some(was),
        "…and names different words, with nothing to notice it by"
    );
}

/// **A filed defect (#81), asserted rather than skipped.**
///
/// Upstream re-drew a boundary in the middle of a se'if: the head keeps the
/// place's name and the tail is minted beside it — as `#65.1`, the same shape
/// `mint_between` gives a se'if somebody *inserted*. The two are the opposite
/// event: `girsa_corpus::standing`'s module note says so — *"a cut deletes its
/// parent and an insertion does not"* — and its upward walk stops at the first
/// ancestor still on the shelf. `#65` is still on the shelf (it is the head),
/// so the walk stops there and the tail answers to `#65.1` alone.
///
/// The consequence, measured below: a note, highlight, link endpoint or Ksav
/// citation written on that se'if before the re-release **no longer reaches the
/// second half of its words**, and no redirect row says where they went. The
/// reference resolves; it resolves to less than it promised, silently.
///
/// This test asserts the defect on the day it was found. It goes red when the
/// importer records a row for the half that left — at which point the assertion
/// below should be replaced by the law, and this file's other two tests should
/// take the split back into their population.
#[test]
fn an_upstream_split_leaves_the_tail_of_a_seif_out_of_the_anchors_reach() {
    let root = scratch("split-tail");
    let mut raw = first_shelf();
    import_over(&root, raw.clone());
    let (points, _) = references(&root);

    // The se'if about to be cut in two, as a reader had it.
    let whole = points
        .iter()
        .find(|point| point.token == "#0064")
        .expect("the se'if the split is aimed at is in the population")
        .clone();

    split_one_seif_upstream(&mut raw);
    import_over(&root, raw);

    let after = store(&root);
    let rows = rows(&root);

    let tail: Vec<SegmentId> = after
        .iter()
        .filter(|thing| thing.1.contains("#0064") && thing.1.starts_with("חצי שני"))
        .map(|(id, _)| id.clone())
        .collect();
    assert_eq!(
        tail.len(),
        1,
        "the second half of the se'if is on the shelf"
    );

    let live: BTreeSet<&SegmentId> = after.iter().map(|(id, _)| id).collect();
    let standing = Standing::derived(
        &tail[0],
        |id| live.contains(id),
        |id| {
            rows.iter()
                .filter(|row| row.to.contains(id))
                .map(|row| row.from.clone())
                .collect()
        },
    );
    let answers_to: Vec<String> = standing.names().map(|name| name.to_string()).collect();

    assert!(
        !standing.named_by(&whole.id),
        "the defect is fixed: {} now answers to {}, so the anchor written before the \
         split reaches the tail's words. Take the split back into the population of the \
         two tests above, and delete this test.",
        tail[0],
        answers_to.join(", ")
    );
    assert!(
        !rows.iter().any(|row| row.from == whole.id),
        "a row now names where the other half went ({:?}); the same applies: assert the \
         law and delete this test",
        rows.iter().find(|row| row.from == whole.id)
    );

    // And the sharper half, which is what a reader meets: `text_at`, the view
    // every test of this trait reads, still answers — with the first half only.
    let now = after.text_at(&whole.id).unwrap_or_default();
    assert!(
        !now.contains("#0064"),
        "the se'if's own token is in what the anchor returns ({now:?}); the promise holds \
         here now — assert it and delete this test"
    );
}
