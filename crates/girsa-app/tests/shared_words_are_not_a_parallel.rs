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

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_app::shelf::Shelf;
use girsa_app::{Lenses, Link};
use girsa_corpus::segment::SegmentId;
use girsa_link::{Anchor, EdgeType, Method};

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
