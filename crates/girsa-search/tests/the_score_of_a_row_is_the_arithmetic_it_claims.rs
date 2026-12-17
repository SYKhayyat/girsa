//! The score on a row is the arithmetic BM25 is, not a number that happens to
//! sort.
//!
//! # What was asserted before
//!
//! `offered_not_applied.rs` and the typo-queue ranking pin *orders* — this
//! answer before that one — and the manifest said so: *"the score formula itself
//! is asserted only through those orders"*. An order survives a great deal of
//! arithmetic going wrong: a formula with the length penalty inverted still
//! ranks a one-word segment above a ten-word one for most queries, and a formula
//! that dropped term frequency still ranks a rare word above a common one.
//!
//! # What is asserted here
//!
//! The two properties that *define* BM25's shape, each over a generated
//! population rather than over a hand-written pair:
//!
//! 1. **More of the word, higher the row** — for two segments of the same length
//!    saying the same word, the one that says it more often scores higher.
//! 2. **Shorter, higher the row** — for two segments saying the word the same
//!    number of times, the shorter one scores higher. This is the length
//!    normalisation, and it is the half that is invisible in an order between a
//!    segment with the word four times and one with it once.
//!
//! Both are compared as *pairs drawn from one population*, never against a
//! literal score: the constants in BM25 are the engine's to choose, and a test
//! that pinned them would break on a tantivy upgrade for no reason. Plus the two
//! degenerate facts a broken formula does break: a segment without the word is
//! not returned at all, and no score is negative or NaN.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use girsa_corpus::import;
use girsa_corpus::work::{Source, Work};
use girsa_ref::resolve::Context;
use girsa_search::bar::{Answer, Bar, Results};
use girsa_search::chips::Chips;
use girsa_search::facets::Catalogue;
use girsa_search::index::{BuildReport, Paging, SearchIndex};
use girsa_search::torat_emet::Together;

const WORD: &str = "אבר";
const FILLER: [&str; 6] = ["גדל", "הוך", "זכר", "טבח", "יכל", "מנע"];

fn work() -> Work {
    Work {
        slug: "bavli/berakhot".into(),
        he_title: "ברכות".into(),
        en_title: "Berakhot".into(),
        categories: vec!["Talmud".into()],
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

/// A segment with `times` copies of [`WORD`] and `filler` other words.
fn line(times: usize, filler: usize) -> String {
    let mut words: Vec<String> = vec![WORD.to_string(); times];
    for at in 0..filler {
        words.push(FILLER[at % FILLER.len()].to_string());
    }
    // Shuffled by a fixed rule, so the word is not always in the same place and a
    // prefix-scoring bug cannot pass by reading position 0.
    let turn = times % words.len();
    words.rotate_left(turn);
    words.join(" ")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

struct Shelf {
    root: PathBuf,
    /// What each segment says, by id — the corpus this fence counts on.
    said: Vec<(String, usize, usize)>,
}

impl Shelf {
    fn new(name: &str) -> Self {
        let root = scratch(name);
        let work = work();
        let dir = import::work_dir(&root, &work.slug);
        std::fs::create_dir_all(&dir).expect("a work dir");
        std::fs::write(
            dir.join("work.json"),
            serde_json::to_string(&work).expect("a work"),
        )
        .expect("work.json");

        // The population: every length from 2 to 9 words, crossed with one, two
        // and three copies of the word. That is 24 segments, and the properties
        // below are checked over every pair inside each group.
        let mut said = Vec::new();
        let mut body = String::new();
        let mut n = 0u32;
        for length in 2..=9usize {
            for times in 1..=3usize.min(length) {
                n += 1;
                let text = line(times, length - times);
                let id = girsa_corpus::segment::SegmentId::new(
                    work.slug.clone(),
                    vec!["2a".to_string(), n.to_string()],
                    girsa_corpus::segment::Ordinal::root(n),
                );
                body.push_str(&format!(
                    "{}\n",
                    serde_json::json!({"id": id.to_string(), "kind": "text", "text": text})
                ));
                said.push((id.to_string(), times, length));
            }
        }
        std::fs::write(dir.join("segments.jsonl"), body).expect("segments");
        std::fs::create_dir_all(root.join("works")).expect("a works dir");
        std::fs::write(
            root.join("works/index.jsonl"),
            format!("{}\n", serde_json::to_string(&work).expect("a work")),
        )
        .expect("the catalogue");
        Self { root, said }
    }

    fn bar(&self) -> Bar {
        let work = work();
        let mut index = SearchIndex::in_memory().expect("an index");
        let mut writer = index.writer().expect("a writer");
        let mut segments = 0;
        let read = import::read_back(&self.root, &work.slug).expect("reading back");
        for segment in &read.segments {
            writer.add(segment, &[]).expect("adding");
            segments += 1;
        }
        writer.commit().expect("committing");
        index.reload().expect("reloading");
        index
            .declare(BuildReport {
                works: 1,
                segments,
                link_types: false,
            })
            .expect("declaring");
        Bar::new(index, Catalogue::of(&[work]), &self.root, None)
    }
}

impl Drop for Shelf {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn ask(bar: &Bar, typed: &str) -> Results {
    let chips = Chips {
        together: Together::Anywhere,
        ..Chips::default()
    };
    match bar.ask(typed, &chips, Paging::first(), &Context::default()) {
        Answer::Segments { results, .. } => *results,
        other => panic!("expected segments for `{typed}`, got {other:?}"),
    }
}

fn score_of(results: &Results, id: &str) -> Option<f32> {
    results
        .hits
        .iter()
        .find(|hit| hit.id.to_string() == id)
        .map(|hit| hit.score)
}

#[test]
fn more_of_the_word_ranks_higher_and_a_shorter_line_ranks_higher() {
    let shelf = Shelf::new("girsa-scoring");
    let bar = shelf.bar();
    let found = ask(&bar, WORD);
    assert_eq!(
        found.total,
        shelf.said.len(),
        "every generated segment says the word and every one must be found"
    );

    // No score is a number a list cannot show.
    for (id, _, _) in &shelf.said {
        let score = score_of(&found, id).unwrap_or_else(|| panic!("{id} was not found"));
        assert!(score.is_finite() && score >= 0.0, "{id} scores {score}");
    }

    // **1. Same length, more copies of the word, higher.** Compared per length —
    // pairs across lengths would be measuring the length penalty, which is the
    // next property.
    let mut compared = 0;
    for (a_id, a_times, a_len) in &shelf.said {
        for (b_id, b_times, b_len) in &shelf.said {
            if a_len != b_len || a_times >= b_times {
                continue;
            }
            compared += 1;
            let (a, b) = (
                score_of(&found, a_id).expect("a score"),
                score_of(&found, b_id).expect("a score"),
            );
            assert!(
                b > a,
                "`{WORD}` {b_times}× in {b_len} words ({b}) does not beat {a_times}× in the same \
                 {a_len} words ({a})"
            );
        }
    }
    assert!(
        compared >= 20,
        "the population compared only {compared} pairs"
    );

    // **2. Same word count, shorter, higher.** This is the length normalisation:
    // a formula that dropped it ranks the long and the short identical.
    let mut compared = 0;
    for (a_id, a_times, a_len) in &shelf.said {
        for (b_id, b_times, b_len) in &shelf.said {
            if a_times != b_times || a_len >= b_len {
                continue;
            }
            compared += 1;
            let (short, long) = (
                score_of(&found, a_id).expect("a score"),
                score_of(&found, b_id).expect("a score"),
            );
            assert!(
                short > long,
                "{a_len} words ({short}) does not beat {b_len} words ({long}) at the same \
                 {a_times}× `{WORD}`"
            );
        }
    }
    assert!(
        compared >= 20,
        "the length population compared only {compared} pairs"
    );
}

#[test]
fn a_segment_that_does_not_say_the_word_is_not_scored_at_all() {
    // The other side of a ranking, and the one a default score would break: a
    // segment that does not say the word must not be in the answer. A formula
    // that scored everything would pass both orderings above.
    let shelf = Shelf::new("girsa-scoring-absent");
    let bar = shelf.bar();
    let found = ask(&bar, "ספר");
    assert!(
        found.hits.is_empty(),
        "a word nobody says found {} rows",
        found.hits.len()
    );
    assert_eq!(found.total, 0);
}
