//! Two places that share words are not thereby parallel (issue #47).
//!
//! A parallel is a claim somebody made: the corpus under a label that says
//! so, or the reader by hand. It is an edge of kind `parallel-to`, and the
//! shipped `girsa` lens is where a reader sees those today. Nothing in this
//! tree reads two texts and decides they echo each other, and the triage on
//! the issue names what happens if something starts to: *a false parallel
//! misleads silently*.
//!
//! So this holds the refusal at the two places a parallel can come from and
//! the one place it is shown, on a shelf where the words really are shared.
//! The test shelf has all three cases a detector would get wrong:
//!
//! * `Berakhot 2a:1` and `Mishnah Berakhot 2:1` open with the same four words
//!   and are two different laws, the evening Shema and the morning one.
//!   Nothing joins them.
//! * `Berakhot 2a:1` and `Mishnah Berakhot 1:1` share those four words and
//!   **are** joined, by a row whose kind the corpus left blank. A link that
//!   does not say parallel is not one.
//! * The same two places once somebody has said they are parallel, which is
//!   the control: the refusals above are not an empty list being empty.
//!
//! Every test checks its own premise, that the words are shared, so a change
//! to the test shelf cannot turn one of these into a statement about two
//! unrelated lines.
//!
//! # And the two places side by side
//!
//! `girsa_app::parallels::compare` is the comparison the issue asks for: two
//! refs, and both places as they stand today. It is held to the same three
//! cases, so it opens on the claim and refuses on the words, and then to
//! what the claim's life in the graph can do to it: the reader rejects it,
//! the reader says of an untyped link that it is a parallel, upstream moves
//! one place and pushes the other down, upstream deletes one. Those run on
//! a shelf this file imports twice, because a redirect is something only a
//! second import writes.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use girsa_app::parallels::{self, Refused};
use girsa_app::shelf::Shelf;
use girsa_app::{Lenses, Link, Workspace};
use girsa_corpus::import::{ImportedWork, Previous, RawSegment, SegmentKind, Why};
use girsa_corpus::segment::SegmentId;
use girsa_corpus::work::{Source, Work};
use girsa_link::repair::Verdict;
use girsa_link::{Anchor, Edge, EdgeType, Method};

const GEMARA: &str = "bavli/berakhot";
const MISHNAH: &str = "mishnah-berakhot";

/// How many words in a row two places must share for a premise to hold.
const SHARED: usize = 4;

fn shelf(name: &str) -> Shelf {
    let personal: PathBuf = std::env::temp_dir().join(format!("girsa-parallels-{name}"));
    let _ = std::fs::remove_dir_all(&personal);
    Shelf::open(girsa_fixture::linked().root(), &personal).expect("the shelf opens")
}

/// A place by its address, and the words printed there.
fn place(shelf: &Shelf, slug: &str, address: &str) -> (SegmentId, String) {
    shelf
        .read(slug)
        .expect("the sefer opens")
        .segments
        .iter()
        .find(|s| s.id.address() == address)
        .map(|s| (s.id.clone(), s.text.clone()))
        .unwrap_or_else(|| panic!("{slug} {address} is on the shelf"))
}

/// The words of a line with the pointing and cantillation taken off.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| {
            word.chars()
                .filter(|c| !('\u{0591}'..='\u{05C7}').contains(c))
                .collect::<String>()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

/// The longest run of consecutive words two lines have in common.
fn shared_run(a: &str, b: &str) -> usize {
    let (a, b) = (words(a), words(b));
    let mut longest = 0;
    for i in 0..a.len() {
        for j in 0..b.len() {
            let run = a[i..]
                .iter()
                .zip(&b[j..])
                .take_while(|(x, y)| x == y)
                .count();
            longest = longest.max(run);
        }
    }
    longest
}

fn links_at(shelf: &Shelf, at: &SegmentId) -> Vec<Link> {
    let standing = shelf.read(at.work()).expect("the sefer opens").standing(at);
    girsa_app::touching(shelf, shelf.repairs(), &standing).links
}

/// What is offered as parallel to a place: the links of that kind on it.
fn parallels_at(shelf: &Shelf, at: &SegmentId) -> Vec<Link> {
    links_at(shelf, at)
        .into_iter()
        .filter(|link| link.repaired.edge.edge_type == EdgeType::ParallelTo)
        .collect()
}

/// What the shipped lens for parallels shows on a place.
fn through_the_lens(shelf: &Shelf, at: &SegmentId) -> Vec<Link> {
    let lenses = Lenses::default();
    assert!(lenses.get("girsa").is_some(), "the lens ships");
    lenses.through("girsa", shelf, links_at(shelf, at))
}

fn names(links: &[Link], place: &SegmentId) -> usize {
    links
        .iter()
        .filter(|link| link.other.from == *place)
        .count()
}

#[test]
fn two_places_that_open_with_the_same_words_and_say_different_things_are_not_joined() {
    let shelf = shelf("unclaimed");
    let (evening, evening_text) = place(&shelf, GEMARA, "2a:1");
    let (morning, morning_text) = place(&shelf, MISHNAH, "2:1");
    assert!(
        shared_run(&evening_text, &morning_text) >= SHARED,
        "the premise: the two lines share {SHARED} words in a row"
    );
    assert_ne!(
        words(&evening_text),
        words(&morning_text),
        "the premise: they are not the same line"
    );

    for (here, there) in [(&evening, &morning), (&morning, &evening)] {
        assert_eq!(
            names(&links_at(&shelf, here), there),
            0,
            "nobody linked {here} to {there}, and shared words are not a link"
        );
        assert_eq!(
            names(&parallels_at(&shelf, here), there),
            0,
            "shared words are not a claim of parallel: {here} was joined to {there}"
        );
        assert_eq!(
            names(&through_the_lens(&shelf, here), there),
            0,
            "the lens for parallels offered {there} on {here}"
        );
    }
}

#[test]
fn a_link_that_does_not_say_parallel_is_not_one_however_alike_the_words() {
    let shelf = shelf("untyped");
    let (gemara, gemara_text) = place(&shelf, GEMARA, "2a:1");
    let (mishnah, mishnah_text) = place(&shelf, MISHNAH, "1:1");
    assert!(
        shared_run(&gemara_text, &mishnah_text) >= SHARED,
        "the premise: the two lines share {SHARED} words in a row"
    );

    for (here, there) in [(&gemara, &mishnah), (&mishnah, &gemara)] {
        let joining: Vec<Link> = links_at(&shelf, here)
            .into_iter()
            .filter(|link| link.other.from == *there)
            .collect();
        assert_eq!(
            joining.len(),
            1,
            "the premise: one shipped link joins {here} and {there}"
        );
        let kind = joining[0].repaired.edge.edge_type;
        assert_eq!(
            kind,
            EdgeType::References,
            "the corpus left this row's kind blank, and blank is not parallel"
        );
        assert!(!kind.is_asserted(), "it says connected, and not how");
        assert_eq!(
            names(&parallels_at(&shelf, here), there),
            0,
            "an untyped link is not a claim of parallel: {here} was joined to {there}"
        );
    }
}

#[test]
fn the_lens_for_parallels_lets_no_weaker_link_through() {
    let shelf = shelf("lens");
    let (gemara, gemara_text) = place(&shelf, GEMARA, "2a:1");
    let (mishnah, mishnah_text) = place(&shelf, MISHNAH, "1:1");
    assert!(
        shared_run(&gemara_text, &mishnah_text) >= SHARED,
        "the premise: the two lines share {SHARED} words in a row"
    );

    for (here, there) in [(&gemara, &mishnah), (&mishnah, &gemara)] {
        assert_eq!(
            names(&links_at(&shelf, here), there),
            1,
            "the premise: a link joins {here} and {there}"
        );
        assert_eq!(
            names(&through_the_lens(&shelf, here), there),
            0,
            "the lens shows only what somebody called parallel: it offered {there} on {here}"
        );
    }
}

#[test]
fn a_parallel_somebody_claimed_is_offered_from_either_end_and_alone() {
    let mut shelf = shelf("claimed");
    let (gemara, _) = place(&shelf, GEMARA, "2a:1");
    let (mishnah, _) = place(&shelf, MISHNAH, "1:1");
    assert!(parallels_at(&shelf, &gemara).is_empty());

    shelf
        .repairs_mut()
        .draw(
            Anchor::point(gemara.clone()),
            Anchor::point(mishnah.clone()),
            EdgeType::ParallelTo,
            "the test",
        )
        .expect("draws");

    // Said once, standing on one of them, and read from both.
    for (here, there) in [(&gemara, &mishnah), (&mishnah, &gemara)] {
        let offered = parallels_at(&shelf, here);
        assert_eq!(
            names(&offered, there),
            1,
            "the parallel somebody claimed is offered on {here}"
        );
        assert_eq!(
            offered.len(),
            1,
            "and it is the only one: the untyped link between the same two places is still not a parallel"
        );
        assert_eq!(offered[0].repaired.edge.method, Method::ByHand);
        assert_eq!(
            names(&through_the_lens(&shelf, here), there),
            1,
            "the lens for parallels shows it on {here}"
        );
        assert_eq!(
            names(&links_at(&shelf, here), there),
            2,
            "both links are still on the line; only one of them says parallel"
        );
    }
}

// The two places side by side (#47). Everything above asks what is offered on
// a line. This asks for the comparison itself, with both places named.

#[test]
fn two_places_that_share_words_are_not_put_side_by_side() {
    let shelf = shelf("compare-unclaimed");
    let (evening, evening_text) = place(&shelf, GEMARA, "2a:1");
    let (morning, morning_text) = place(&shelf, MISHNAH, "2:1");
    assert!(
        shared_run(&evening_text, &morning_text) >= SHARED,
        "the premise: the two lines share {SHARED} words in a row"
    );

    for (here, there) in [(&evening, &morning), (&morning, &evening)] {
        let refused = parallels::compare(&shelf, here, there)
            .expect_err("shared words put two places side by side");
        assert_eq!(
            refused,
            Refused::Unjoined,
            "nothing joins them, and the refusal says that and no more"
        );
    }
}

#[test]
fn an_untyped_link_does_not_put_two_places_side_by_side() {
    let shelf = shelf("compare-untyped");
    let (gemara, gemara_text) = place(&shelf, GEMARA, "2a:1");
    let (mishnah, mishnah_text) = place(&shelf, MISHNAH, "1:1");
    assert!(
        shared_run(&gemara_text, &mishnah_text) >= SHARED,
        "the premise: the two lines share {SHARED} words in a row"
    );

    for (here, there) in [(&gemara, &mishnah), (&mishnah, &gemara)] {
        assert_eq!(
            names(&links_at(&shelf, here), there),
            1,
            "the premise: a link joins {here} and {there}"
        );
        let refused = parallels::compare(&shelf, here, there)
            .expect_err("a link that does not say parallel put two places side by side");
        assert_eq!(
            refused,
            Refused::NotParallel {
                kinds: vec![EdgeType::References],
            },
            "the refusal names what the link does say"
        );
        assert!(
            parallels::at(&shelf, &standing(&shelf, here))
                .parallels
                .is_empty(),
            "and the lane offers nothing on {here}"
        );
    }
}

#[test]
fn a_parallel_somebody_claimed_puts_the_two_places_side_by_side() {
    let mut shelf = shelf("compare-claimed");
    let (gemara, gemara_text) = place(&shelf, GEMARA, "2a:1");
    let (mishnah, mishnah_text) = place(&shelf, MISHNAH, "1:1");
    let who = (&gemara, &gemara_text);
    let whom = (&mishnah, &mishnah_text);
    assert!(parallels::compare(&shelf, &gemara, &mishnah).is_err());

    shelf
        .repairs_mut()
        .draw(
            Anchor::point(gemara.clone()),
            Anchor::point(mishnah.clone()),
            EdgeType::ParallelTo,
            "the test",
        )
        .expect("draws");

    // Said once, from one of them, and compared in either order.
    for (left, right) in [(who, whom), (whom, who)] {
        let compared = parallels::compare(&shelf, left.0, right.0)
            .expect("the parallel somebody claimed opens side by side");
        assert_eq!(&compared.left.at, left.0);
        assert_eq!(&compared.right.at, right.0);
        assert_eq!(&compared.left.text, left.1, "the left column is its place");
        assert_eq!(
            &compared.right.text, right.1,
            "the right column is its place"
        );
        assert!(!compared.left.moved() && !compared.right.moved());
        assert_eq!(compared.pair(), (left.0, right.0));
        // Who said so travels with it: this one is the reader's own.
        assert_eq!(compared.claim.edge.edge_type, EdgeType::ParallelTo);
        assert_eq!(compared.claim.edge.method, Method::ByHand);
        assert!(compared.claim.mine);

        let lane = parallels::at(&shelf, &standing(&shelf, left.0)).parallels;
        assert_eq!(lane.len(), 1, "the lane on {} offers one place", left.0);
        assert_eq!(&lane[0].other.from, right.0);
    }

    // On the window's own model: a tab of two columns, each at its place.
    let compared = parallels::compare(&shelf, &gemara, &mishnah).expect("opens");
    let mut workspace = Workspace::default();
    let before = workspace.tabs.len();
    let (left, right) = compared.seat(&mut workspace).expect("two columns");
    assert_eq!(workspace.tabs.len(), before + 1, "in a tab of their own");
    let tab = workspace.active_tab().expect("the tab is in front");
    assert_eq!(tab.panes.len(), 2);
    let (left, right) = (
        tab.pane(left).expect("left"),
        tab.pane(right).expect("right"),
    );
    assert_eq!(
        (left.slug.as_str(), left.at.as_ref()),
        (GEMARA, Some(&gemara))
    );
    assert_eq!(
        (right.slug.as_str(), right.at.as_ref()),
        (MISHNAH, Some(&mishnah))
    );
    assert_eq!(
        (left.follows, right.follows),
        (None, None),
        "neither column follows the other: the claim is about two places, not the lines after them"
    );

    // Taken back, the two places are joined by the untyped link alone again.
    assert!(shelf
        .repairs_mut()
        .undraw(
            &Anchor::point(gemara.clone()),
            &Anchor::point(mishnah.clone())
        )
        .expect("undraws"));
    assert!(matches!(
        parallels::compare(&shelf, &gemara, &mishnah),
        Err(Refused::NotParallel { .. })
    ));
}

#[test]
fn a_drawn_parallel_the_reader_rejects_says_rejected_and_undraw_leaves_the_rejection() {
    let mut shelf = shelf("compare-drawn-rejected");
    let (gemara, _) = place(&shelf, GEMARA, "2a:1");
    let (morning, _) = place(&shelf, MISHNAH, "2:1");
    let from = Anchor::point(gemara.clone());
    let to = Anchor::point(morning.clone());
    shelf
        .repairs_mut()
        .draw(from.clone(), to.clone(), EdgeType::ParallelTo, "the test")
        .expect("draws");
    assert!(parallels::compare(&shelf, &gemara, &morning).is_ok());

    let drawn = links_at(&shelf, &gemara)
        .into_iter()
        .find(|link| link.repaired.mine && link.other.from == morning)
        .expect("the drawn claim is on the line")
        .repaired
        .edge;
    shelf
        .repairs_mut()
        .judge(&drawn, Verdict::Rejected, "the test")
        .expect("rejects the drawn claim");

    for (here, there) in [(&gemara, &morning), (&morning, &gemara)] {
        assert_eq!(
            parallels::compare(&shelf, here, there)
                .expect_err("a drawn claim the reader rejected opened side by side"),
            Refused::Rejected,
            "a rejection of a drawn claim is named rejected, not unjoined"
        );
        assert!(
            parallels::at(&shelf, &standing(&shelf, here))
                .parallels
                .is_empty(),
            "and the lane no longer offers it"
        );
    }

    // Taking the drawing back leaves the rejection standing: the pair still
    // has no edge, and the verdict was not thrown away with it.
    assert!(shelf.repairs_mut().undraw(&from, &to).expect("undraws"));
    assert!(matches!(
        parallels::compare(&shelf, &gemara, &morning),
        Err(Refused::Unjoined)
    ));
}

#[test]
fn an_untyped_link_the_reader_calls_parallel_puts_the_two_places_side_by_side() {
    let mut shelf = shelf("compare-retyped");
    let (gemara, _) = place(&shelf, GEMARA, "2a:1");
    let (mishnah, _) = place(&shelf, MISHNAH, "1:1");
    let untyped = links_at(&shelf, &gemara)
        .into_iter()
        .find(|link| link.other.from == mishnah)
        .expect("the premise: one shipped link joins them")
        .repaired
        .edge;
    assert_eq!(untyped.edge_type, EdgeType::References);

    shelf
        .repairs_mut()
        .retype(&untyped, EdgeType::ParallelTo, "the test")
        .expect("retypes");

    for (here, there) in [(&gemara, &mishnah), (&mishnah, &gemara)] {
        let compared = parallels::compare(&shelf, here, there)
            .expect("a link the reader called parallel opens side by side");
        assert_eq!(compared.pair(), (here, there));
        // It is the corpus's row with the reader's word over it, and says so.
        assert!(!compared.claim.mine);
        assert_eq!(
            compared.claim.shipped.as_ref().map(|edge| edge.edge_type),
            Some(EdgeType::References),
            "what the corpus shipped is kept beside what the reader said"
        );
    }
}

// The same, on a shelf that changes under the claim. Two seforim of three
// se'ifim, in English so the words can be read here, and one shipped row that
// says a se'if of the first is parallel to a se'if of the second.

const ONE: &str = "sefer-one";
const TWO: &str = "sefer-two";

const LAW: &str = "these four words open a law about the evening";
const OTHER_LAW: &str = "these four words open a law about the morning";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-parallels-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn a_work(slug: &str) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: slug.to_string(),
        en_title: slug.to_string(),
        categories: vec!["Halakhah".into()],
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

fn catalogue(root: &Path) {
    std::fs::create_dir_all(root.join("works")).expect("a works dir");
    let body: String = [ONE, TWO]
        .iter()
        .map(|slug| {
            let line = serde_json::to_string(&a_work(slug)).expect("serializes");
            format!("{line}\n")
        })
        .collect();
    std::fs::write(root.join("works/index.jsonl"), body).expect("a catalogue");
}

fn seif(n: usize, text: &str) -> RawSegment {
    RawSegment {
        path: vec!["1".into(), n.to_string()],
        kind: SegmentKind::Text,
        text: text.to_string(),
    }
}

/// Import a sefer, over whatever the last run left of it.
fn import(root: &Path, slug: &str, seifim: Vec<RawSegment>) -> ImportedWork {
    let previous = Previous::on_the_shelf(root, slug);
    let imported = ImportedWork::assemble_after(a_work(slug), seifim, &previous);
    girsa_corpus::import::write(root, &imported).expect("the sefer writes");
    imported
}

fn id_saying(imported: &ImportedWork, text: &str) -> SegmentId {
    imported
        .segments
        .iter()
        .find(|s| s.text == text)
        .map(|s| s.id.clone())
        .unwrap_or_else(|| panic!("no segment says {text}"))
}

/// A row of the shipped graph, in the shard of the work it points from.
fn shipped(from: &SegmentId, to: &SegmentId, kind: EdgeType) -> Edge {
    Edge {
        from: Anchor::point(from.clone()),
        to: Anchor::point(to.clone()),
        edge_type: kind,
        method: Method::SefariaSeed,
        direction: girsa_link::Direction::NotRecorded,
        source_label: String::new(),
    }
}

fn ship(root: &Path, edge: &Edge) {
    let mut writer = girsa_link::store::Writer::default();
    writer.push(edge);
    writer.flush(root).expect("the shard writes");
}

/// The shelf as first imported: the third se'if of each sefer opens with the
/// same four words, and the two are different laws. Answers the first sefer's
/// law, then the second sefer's middle se'if and its law.
fn two_seforim(root: &Path) -> (SegmentId, SegmentId, SegmentId) {
    catalogue(root);
    let one = import(
        root,
        ONE,
        vec![
            seif(1, "a first line"),
            seif(2, "a second line"),
            seif(3, LAW),
        ],
    );
    let two = import(
        root,
        TWO,
        vec![
            seif(1, "an opening line"),
            seif(2, "a middle line"),
            seif(3, OTHER_LAW),
        ],
    );
    assert!(
        shared_run(LAW, OTHER_LAW) >= SHARED,
        "the premise: the two lines share {SHARED} words in a row"
    );
    (
        id_saying(&one, LAW),
        id_saying(&two, "a middle line"),
        id_saying(&two, OTHER_LAW),
    )
}

fn standing(shelf: &Shelf, at: &SegmentId) -> girsa_corpus::standing::Standing {
    shelf.read(at.work()).expect("the sefer opens").standing(at)
}

#[test]
fn a_claim_written_from_the_other_place_is_found_with_no_landing_index() {
    // The row is in the shard of the sefer it points from. Standing on the
    // other one it is in the incoming half, and this shelf never built the
    // index that half is read from.
    let root = scratch("one-way");
    let personal = scratch("one-way-personal");
    let (law, _, other) = two_seforim(&root);
    ship(&root, &shipped(&law, &other, EdgeType::ParallelTo));

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert!(
        girsa_app::touching(&shelf, shelf.repairs(), &standing(&shelf, &other)).incoming_unknown,
        "the premise: standing on the far place, the incoming half is unknown"
    );
    for (here, there) in [(&law, &other), (&other, &law)] {
        let compared = parallels::compare(&shelf, here, there)
            .expect("a claim stored once is a claim from either place");
        assert_eq!(compared.pair(), (here, there));
        assert_eq!(compared.claim.edge.method, Method::SefariaSeed);
        assert!(!compared.claim.mine);
    }

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_shipped_link_that_does_not_say_parallel_is_refused_on_this_shelf_too() {
    // The control for every test below: the same row with another kind opens
    // nothing, so what opens there opens on the kind.
    let root = scratch("shipped-untyped");
    let personal = scratch("shipped-untyped-personal");
    let (law, _, other) = two_seforim(&root);
    ship(&root, &shipped(&law, &other, EdgeType::References));

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    for (here, there) in [(&law, &other), (&other, &law)] {
        assert_eq!(
            parallels::compare(&shelf, here, there).expect_err("opened on an untyped row"),
            Refused::NotParallel {
                kinds: vec![EdgeType::References],
            }
        );
    }

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_claim_the_reader_rejected_puts_nothing_side_by_side() {
    let root = scratch("rejected");
    let personal = scratch("rejected-personal");
    let (law, _, other) = two_seforim(&root);
    let claim = shipped(&law, &other, EdgeType::ParallelTo);
    ship(&root, &claim);

    let mut shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert!(parallels::compare(&shelf, &law, &other).is_ok());
    shelf
        .repairs_mut()
        .judge(&claim, Verdict::Rejected, "the test")
        .expect("rejects");

    for (here, there) in [(&law, &other), (&other, &law)] {
        assert_eq!(
            parallels::compare(&shelf, here, there)
                .expect_err("a claim the reader rejected opened side by side"),
            Refused::Rejected,
            "the refusal says whose word it is: not that nothing joins them"
        );
    }
    assert!(
        parallels::at(&shelf, &standing(&shelf, &law))
            .parallels
            .is_empty(),
        "and the lane does not offer it"
    );

    // A rejection is the reader's to take back.
    assert!(shelf.repairs_mut().undo(&claim).expect("undoes"));
    assert!(parallels::compare(&shelf, &law, &other).is_ok());

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_comparison_follows_both_places_through_a_resegmentation() {
    let root = scratch("followed");
    let personal = scratch("followed-personal");
    let (law, _, other) = two_seforim(&root);
    ship(&root, &shipped(&law, &other, EdgeType::ParallelTo));

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let before = parallels::compare(&shelf, &law, &other).expect("opens");
    assert!(!before.left.moved() && !before.right.moved());
    drop(shelf);

    // Upstream folds the first sefer's third se'if into its second...
    let folded = format!("a second line {LAW}");
    let one = import(&root, ONE, vec![seif(1, "a first line"), seif(2, &folded)]);
    let merged = id_saying(&one, &folded);
    assert!(
        !one.segments.iter().any(|s| s.id == law),
        "the premise: the place the claim names is not a place of the sefer any more"
    );
    // ...and puts a se'if above the second sefer's third.
    let two = import(
        &root,
        TWO,
        vec![
            seif(1, "an opening line"),
            seif(2, "a line nobody had seen"),
            seif(3, "a middle line"),
            seif(4, OTHER_LAW),
        ],
    );
    let pushed = id_saying(&two, OTHER_LAW);
    assert_eq!(
        pushed.path(),
        ["1", "4"],
        "the premise: it is one place down"
    );
    assert!(
        !two.redirects.iter().any(|row| row.from == other),
        "the premise: and no row says so, because it kept its name"
    );

    // The comparison is the pair of refs it was made with, asked again.
    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    for (here, there) in [(&law, &other), (&other, &law)] {
        let compared =
            parallels::compare(&shelf, here, there).expect("a comparison follows its two places");
        let (first, second) = if here == &law {
            (&compared.left, &compared.right)
        } else {
            (&compared.right, &compared.left)
        };
        assert_eq!(
            first.at, merged,
            "the folded place is opened where its words are"
        );
        assert!(first.text.contains(LAW));
        assert!(first.moved());
        assert_eq!(
            second.at.to_string(),
            pushed.to_string(),
            "the place pushed down is opened where it stands, not where it stood"
        );
        assert_eq!(second.text, OTHER_LAW);
        assert!(second.moved());
        // The row on disk still names both ends as it was written, which is
        // what names this claim in the reader's layer.
        assert_eq!(compared.claim.edge.from.from, law);
        assert_eq!(compared.claim.edge.to.from, other);
    }
    // And asked by today's names it is the same comparison.
    let today = parallels::compare(&shelf, &merged, &pushed).expect("opens by today's names");
    assert_eq!(today.pair(), (&merged, &pushed));
    assert!(!today.left.moved() && !today.right.moved());

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_comparison_with_a_place_upstream_deleted_says_so_and_opens_nothing() {
    let root = scratch("deleted");
    let personal = scratch("deleted-personal");
    let (law, middle, _) = two_seforim(&root);
    ship(&root, &shipped(&law, &middle, EdgeType::ParallelTo));
    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert!(parallels::compare(&shelf, &law, &middle).is_ok());
    drop(shelf);

    // Upstream deletes the claimed se'if from the middle of the siman.
    let two = import(
        &root,
        TWO,
        vec![seif(1, "an opening line"), seif(2, OTHER_LAW)],
    );
    let row = two
        .redirects
        .iter()
        .find(|row| row.from == middle)
        .expect("the premise: the importer recorded that the claimed se'if went");
    assert_eq!(row.why, Why::Gone);
    // The trap: the se'if after it has moved up into its address, and it
    // opens with the same four words as the first sefer's law.
    let next = id_saying(&two, OTHER_LAW);
    assert_eq!(next.path(), middle.path());

    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    for (here, there) in [(&law, &middle), (&middle, &law)] {
        assert_eq!(
            parallels::compare(&shelf, here, there)
                .expect_err("a place that is gone was put beside something"),
            Refused::Gone(middle.clone()),
            "the refusal names the place that is gone"
        );
    }
    assert_eq!(
        parallels::compare(&shelf, &law, &next)
            .expect_err("the se'if now standing at the address was compared in its place"),
        Refused::Unjoined,
        "nobody said the se'if that moved up is parallel to anything"
    );
    // The lane still lists the claim, as a place that is gone and cannot be
    // opened, which is how the reader finds it to reject it.
    let lane = parallels::at(&shelf, &standing(&shelf, &law)).parallels;
    assert_eq!(lane.len(), 1);
    assert!(lane[0].gone);
    assert_eq!(lane[0].address, "", "a place that is gone has no address");

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn two_places_upstream_folded_into_one_are_not_compared_with_themselves() {
    let root = scratch("one-place");
    let personal = scratch("one-place-personal");
    catalogue(&root);
    let first = import(
        &root,
        ONE,
        vec![seif(1, "a first line"), seif(2, OTHER_LAW), seif(3, LAW)],
    );
    let (second, third) = (id_saying(&first, OTHER_LAW), id_saying(&first, LAW));
    ship(&root, &shipped(&second, &third, EdgeType::ParallelTo));
    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert!(parallels::compare(&shelf, &second, &third).is_ok());
    drop(shelf);

    let folded = format!("{OTHER_LAW} {LAW}");
    let after = import(&root, ONE, vec![seif(1, "a first line"), seif(2, &folded)]);
    let merged = id_saying(&after, &folded);

    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    assert_eq!(
        parallels::compare(&shelf, &second, &third).expect_err("one place was put beside itself"),
        Refused::OnePlace(merged)
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_ref_that_names_nothing_is_refused_by_name() {
    let shelf = shelf("compare-nowhere");
    let (gemara, _) = place(&shelf, GEMARA, "2a:1");
    let stranger: SegmentId = "girsa:no-such-sefer/1:1#1".parse().expect("an id");
    assert_eq!(
        parallels::compare(&shelf, &gemara, &stranger).expect_err("opened"),
        Refused::NotOnShelf("no-such-sefer".into())
    );
    let nowhere: SegmentId = format!("girsa:{GEMARA}/999a:1#999999")
        .parse()
        .expect("an id");
    assert_eq!(
        parallels::compare(&shelf, &nowhere, &gemara).expect_err("opened"),
        Refused::NoSuchPlace(nowhere)
    );
}
