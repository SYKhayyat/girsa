//! The words on a chain panel, asked for once (#14).
//!
//! A chain panel draws its hops and then asks what each of them says. The
//! request names every sefer the walk reached, and `link_words::across` answers
//! for all of them. Asking sefer by sefer would be the same answer in as many
//! requests as the walk has seforim.
//!
//! Two claims are held here, over every walk the fixture shelf has:
//!
//! 1. **The answer is the same.** One request for the whole walk says, row for
//!    row and in the same order, what a request for each sefer says.
//! 2. **The requests fall and the reads do not.** One request for a walk against
//!    one for each of its seforim; a sefer is opened once either way, because
//!    that is the half nothing can batch away.
//!
//! The rest is what a batch must not get wrong: one sefer that will not open, or
//! one place a sefer does not have, costs its own words and nobody else's.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::cell::Cell;
use std::path::Path;

use girsa_app::chaining::{self, Hop};
use girsa_app::link_words::{across, in_sefer, Drawn};
use girsa_app::naming::Names;
use girsa_app::session::{Language, Pointing};
use girsa_app::shelf::{Open, Shelf};
use girsa_app::shemos::Shemos;
use girsa_app::view::WordsRow;
use girsa_cite::CiteStyle;
use girsa_corpus::era::Timeline;
use girsa_link::chain::{Direction, Graph, Limits};

fn corpus() -> &'static Path {
    girsa_fixture::linked().root()
}

/// As a reader who has changed nothing has it.
const AS_OPENED: Drawn = Drawn {
    pointing: Pointing::Full,
    shemos: Shemos::Changed,
    cite: CiteStyle::HebrewFull,
};

/// With every one of the three settings moved.
const OTHERWISE: Drawn = Drawn {
    pointing: Pointing::Plain,
    shemos: Shemos::AsWritten,
    cite: CiteStyle::English,
};

/// Named per test: these run in parallel, and two of them removing and
/// creating one directory is a race that fails whichever loses.
fn shelf(name: &str) -> (Shelf, Timeline) {
    let personal = std::env::temp_dir().join(format!("girsa-chain-words-{name}"));
    let _ = std::fs::remove_dir_all(&personal);
    std::fs::create_dir_all(&personal).expect("a personal layer");
    let shelf = Shelf::open(corpus(), &personal).expect("the shelf opens");
    let timeline = Timeline::across(corpus(), &personal).expect("the catalogue reads");
    (shelf, timeline)
}

/// Every walk the fixture has: from each line of each sefer, both ways, as far
/// as the panel walks. Only the ones that reached something.
fn every_walk(shelf: &Shelf, timeline: &Timeline) -> Vec<Vec<Hop>> {
    let names = Names::new(shelf, Some(timeline), Language::Hebrew, AS_OPENED.cite);
    let mut graph = Graph::new(corpus(), timeline, shelf.repairs());
    let mut walks = Vec::new();
    for work in shelf.works() {
        let Ok(sefer) = shelf.read(&work.slug) else {
            continue;
        };
        for segment in &sefer.segments {
            for direction in [Direction::Forward, Direction::Back] {
                let chain = chaining::walk(
                    &mut graph,
                    &names,
                    &segment.id,
                    direction,
                    Limits::default(),
                    &sefer.standing(&segment.id),
                );
                if !chain.hops.is_empty() {
                    walks.push(chain.hops);
                }
            }
        }
    }
    walks
}

/// What the window sends for a walk: `byWork` in `app/src/chainview.ts`, which
/// has its own test for the grouping. One entry for each sefer, in the order
/// the walk met them.
fn by_work(hops: &[Hop]) -> Vec<(String, Vec<String>)> {
    let mut by: Vec<(String, Vec<String>)> = Vec::new();
    for hop in hops {
        match by.iter_mut().find(|(work, _)| *work == hop.work) {
            Some((_, ats)) => ats.push(hop.at.clone()),
            None => by.push((hop.work.clone(), vec![hop.at.clone()])),
        }
    }
    by
}

/// A shelf to open seforim from, counting each time one is opened.
struct Counted<'a> {
    shelf: &'a Shelf,
    opened: Cell<usize>,
}

impl<'a> Counted<'a> {
    fn new(shelf: &'a Shelf) -> Self {
        Self {
            shelf,
            opened: Cell::new(0),
        }
    }

    fn open(&self, slug: &str) -> Option<Open> {
        self.opened.set(self.opened.get() + 1);
        self.shelf.read(slug).ok()
    }
}

/// The walk that reaches the most seforim, so that a test about several seforim
/// is about as many as the fixture can give.
fn widest(walks: &[Vec<Hop>]) -> Vec<(String, Vec<String>)> {
    walks
        .iter()
        .map(|hops| by_work(hops))
        .max_by_key(Vec::len)
        .expect("the fixture has a walk")
}

#[test]
fn one_request_for_a_walk_says_what_a_request_for_each_sefer_says() {
    let (shelf, timeline) = shelf("one_request_for_a_walk_says_what_a_request_for_each_sefer_says");
    let walks = every_walk(&shelf, &timeline);
    assert!(!walks.is_empty(), "the fixture has walks to ask about");

    let mut rows = 0;
    for hops in &walks {
        let asked = by_work(hops);
        for drawn in [AS_OPENED, OTHERWISE] {
            let together = across(&asked, |slug| shelf.read(slug).ok(), drawn);
            let apart: Vec<WordsRow> = asked
                .iter()
                .flat_map(|pair| {
                    across(
                        std::slice::from_ref(pair),
                        |slug| shelf.read(slug).ok(),
                        drawn,
                    )
                })
                .collect();
            assert_eq!(
                together,
                apart,
                "a walk across {} seforim is answered differently in one request",
                asked.len()
            );
            // The same bytes on the wire, which is what the window is sent.
            assert_eq!(
                serde_json::to_string(&together).unwrap(),
                serde_json::to_string(&apart).unwrap()
            );
            // And it is an answer: every hop of the walk has its words, in the
            // order the request named them.
            let places: Vec<&String> = asked.iter().flat_map(|(_, ats)| ats).collect();
            let answered: Vec<&String> = together.iter().map(|row| &row.at).collect();
            assert_eq!(answered, places, "a hop came back without its words");
            for row in &together {
                assert!(!row.said.is_empty(), "{} says nothing", row.at);
                assert!(!row.opening.is_empty(), "{} has no opening", row.at);
                assert!(!row.address.is_empty(), "{} has no address", row.at);
            }
            rows += together.len();
        }
    }
    assert!(rows > 0);
}

#[test]
fn the_requests_fall_to_one_a_walk_and_the_reads_stay_one_a_sefer() {
    let (shelf, timeline) = shelf("the_requests_fall_to_one_a_walk_and_the_reads_stay_one_a_sefer");
    let walks = every_walk(&shelf, &timeline);

    let (mut requests_apart, mut requests_together) = (0, 0);
    let (apart, together) = (Counted::new(&shelf), Counted::new(&shelf));
    let mut seforim = 0;
    for hops in &walks {
        let asked = by_work(hops);
        seforim += asked.len();

        // A request for each sefer of the walk.
        for pair in &asked {
            let _ = across(
                std::slice::from_ref(pair),
                |slug| apart.open(slug),
                AS_OPENED,
            );
            requests_apart += 1;
        }
        // One request for the walk.
        let _ = across(&asked, |slug| together.open(slug), AS_OPENED);
        requests_together += 1;
    }
    // Shown by `cargo test -- --nocapture`; the assertions below hold the shape
    // of it and not the counts, which are the fixture's and move when it does.
    eprintln!(
        "{} walks across {seforim} seforim: {requests_apart} requests one sefer at a time, \
         {requests_together} together; {} and {} seforim opened",
        walks.len(),
        apart.opened.get(),
        together.opened.get(),
    );

    assert_eq!(requests_together, walks.len(), "one request for a walk");
    assert_eq!(
        requests_apart, seforim,
        "one request for each sefer of a walk"
    );
    assert!(
        requests_together < requests_apart,
        "no walk in the fixture reaches two seforim, so this measured nothing"
    );
    // What one request cannot save: each sefer is still opened, and once.
    assert_eq!(together.opened.get(), seforim);
    assert_eq!(together.opened.get(), apart.opened.get());

    // The widest walk the fixture has is where the difference is plainest.
    let most = widest(&walks);
    assert!(most.len() > 2, "a walk of {} seforim", most.len());
    let counted = Counted::new(&shelf);
    let _ = across(&most, |slug| counted.open(slug), AS_OPENED);
    assert_eq!(counted.opened.get(), most.len());
}

#[test]
fn a_sefer_that_will_not_open_costs_only_its_own_words() {
    let (shelf, timeline) = shelf("a_sefer_that_will_not_open_costs_only_its_own_words");
    let asked = widest(&every_walk(&shelf, &timeline));
    let whole = across(&asked, |slug| shelf.read(slug).ok(), AS_OPENED);

    for (shut, its_places) in &asked {
        let said = across(
            &asked,
            |slug| {
                if slug == shut {
                    None
                } else {
                    shelf.read(slug).ok()
                }
            },
            AS_OPENED,
        );
        let without: Vec<WordsRow> = whole
            .iter()
            .filter(|row| !its_places.contains(&row.at))
            .cloned()
            .collect();
        assert_eq!(
            said, without,
            "{shut} would not open and another sefer lost or changed its words"
        );
        assert_eq!(said.len(), whole.len() - its_places.len());
    }
}

#[test]
fn a_place_a_sefer_does_not_have_is_left_out_and_the_rest_keep_their_order() {
    let (shelf, timeline) =
        shelf("a_place_a_sefer_does_not_have_is_left_out_and_the_rest_keep_their_order");
    let asked = widest(&every_walk(&shelf, &timeline));
    let whole = across(&asked, |slug| shelf.read(slug).ok(), AS_OPENED);

    // Each sefer is also asked for a place that is not an id at all and for a
    // place that belongs to the next sefer along.
    let muddled: Vec<(String, Vec<String>)> = asked
        .iter()
        .enumerate()
        .map(|(nth, (work, ats))| {
            let (_, elsewhere) = &asked[(nth + 1) % asked.len()];
            let mut places = vec!["not a place".to_string()];
            places.extend(ats.iter().cloned());
            places.push(elsewhere[0].clone());
            (work.clone(), places)
        })
        .collect();
    assert_eq!(
        across(&muddled, |slug| shelf.read(slug).ok(), AS_OPENED),
        whole
    );

    // Nothing asked is nothing answered, and nothing opened.
    let counted = Counted::new(&shelf);
    assert_eq!(across(&[], |slug| counted.open(slug), AS_OPENED), []);
    assert_eq!(counted.opened.get(), 0);
}

#[test]
fn the_words_are_the_line_as_the_reader_has_it_drawn() {
    let (shelf, timeline) = shelf("the_words_are_the_line_as_the_reader_has_it_drawn");
    let asked = widest(&every_walk(&shelf, &timeline));

    let as_opened = across(&asked, |slug| shelf.read(slug).ok(), AS_OPENED);
    let otherwise = across(&asked, |slug| shelf.read(slug).ok(), OTHERWISE);
    assert_eq!(as_opened.len(), otherwise.len());
    // The settings reach the words: a batch that dropped them would answer the
    // same thing twice here.
    assert!(
        as_opened
            .iter()
            .zip(&otherwise)
            .any(|(a, b)| a.said != b.said),
        "no line is drawn differently without its pointing and with the shemos as written"
    );
    assert!(
        as_opened
            .iter()
            .zip(&otherwise)
            .all(|(a, b)| a.address != b.address),
        "an address reads the same in a Hebrew citation and an English one"
    );

    // One sefer of a batch is that sefer asked for alone.
    for (work, ats) in &asked {
        let sefer = shelf.read(work).expect("the sefer opens");
        let alone = in_sefer(&sefer, ats, OTHERWISE);
        let within: Vec<WordsRow> = otherwise
            .iter()
            .filter(|row| ats.contains(&row.at))
            .cloned()
            .collect();
        assert_eq!(alone, within, "{work} is quoted differently inside a batch");
    }
}
