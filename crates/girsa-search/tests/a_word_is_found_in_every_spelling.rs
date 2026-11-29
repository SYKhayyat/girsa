//! A word is found however full it is written, and with everything on it at
//! once (issue #17; FINDINGS.md F3 and F4).
//!
//! Two things were wrong with the spellings rung and they were one thing.
//!
//! It moved **one letter at a time**: `דבר` reached `דובר` and `דיבר` and never
//! `דיבור`, `קידושין` never reached `קדשין`. And each of those single moves was
//! **an alternative of its own** — six or seven for a word of four letters —
//! so a position under Smart was worth about eight exact searches and a phrase
//! of four words was 8⁴, four times the ceiling: refused, whatever the words.
//!
//! One pattern says the whole rule — *any of the word's own `ו` and `י` left
//! out, or one more written in* — and one pattern is one alternative. The
//! same pattern carries the prefixes in front of it and the ending behind it,
//! so the three rungs meet on a word the way a word wears them.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_corpus::import::{Segment, SegmentKind};
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_hebrew::VariantKind;
use girsa_search::index::SearchIndex;
use girsa_search::ladder::{Rung, Widened};
use girsa_search::smart::Smart;
use girsa_search::torat_emet::{Match, Query, Together};

const SPELLINGS: Rung = Rung::Forms(VariantKind::KtivSwapped);
const PREFIXES: Rung = Rung::Forms(VariantKind::PrefixPeeled);

fn segment(n: u32, text: &str) -> Segment {
    Segment {
        id: SegmentId::new(
            "shas",
            vec![n.to_string(), "1".to_string()],
            Ordinal::root(n),
        ),
        kind: SegmentKind::Text,
        text: text.to_string(),
        anchors: Vec::new(),
    }
}

fn shelf() -> Vec<&'static str> {
    vec![
        // 1, 2 · a word, and the same word with two letters written in.
        "דבר אחד",
        "דיבור המתחיל",
        // 3, 4 · a letter written in beside one that is there.
        "דוד המלך",
        "דויד בן ישי",
        // 5, 6 · `יום` without its `ו` is another word, and two letters long.
        "יום אחד",
        "ים סוף",
        // 7, 8 · a `י` is not a `ו`.
        "עיר גדולה",
        "עור ובשר",
        // 9, 10 · a prefix, a fuller spelling and an ending on one word.
        "והכוהנים עומדים",
        "כהן גדול",
        // 11 · three letters left out.
        "קדשין נינהו",
        // 12 · four words in a row.
        "אמר רבי אליעזר שלש משמרות",
        // 13 · the fuller spelling inside a longer word.
        "בדיבורו של הקב\"ה",
    ]
}

fn loaded() -> SearchIndex {
    let index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    for (i, text) in shelf().into_iter().enumerate() {
        #[allow(clippy::cast_possible_truncation)]
        writer
            .add(&segment(i as u32 + 1, text), &[])
            .expect("adding a segment");
    }
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    index
}

fn line_of(hit: &girsa_search::index::Hit) -> u32 {
    hit.id
        .path()
        .first()
        .and_then(|p| p.parse().ok())
        .unwrap_or(0)
}

fn wide_lines(index: &SearchIndex, widened: &Widened) -> Vec<u32> {
    let found = index.search_widened(widened).expect("a widened search");
    let mut out: Vec<u32> = found.hits.iter().map(line_of).collect();
    out.sort_unstable();
    out
}

fn spelled(index: &SearchIndex, typed: &str) -> Vec<u32> {
    wide_lines(index, &Widened::new(Query::new(typed), [SPELLINGS]))
}

// ---------------------------------------------------------------------------
// The rule
// ---------------------------------------------------------------------------

#[test]
fn two_letters_written_in_are_reached_at_once() {
    // `דבר` → `דיבור` is a `י` and a `ו`. One letter at a time stops at `דיבר`.
    let index = loaded();
    assert_eq!(spelled(&index, "דבר"), [1, 2]);
}

#[test]
fn every_letter_that_is_written_may_be_absent() {
    // And the other way: `קידושין` has three, and `קדשין` has none of them.
    let index = loaded();
    assert_eq!(spelled(&index, "קידושין"), [11]);
    assert_eq!(spelled(&index, "דיבור"), [1, 2]);
}

#[test]
fn a_letter_may_be_written_beside_one_that_is_there() {
    // `דוד` and `דויד` are one name, and each reaches the other.
    let index = loaded();
    assert_eq!(spelled(&index, "דוד"), [3, 4]);
    assert_eq!(spelled(&index, "דויד"), [3, 4]);
}

#[test]
fn a_vav_is_never_turned_into_a_yud() {
    // Full and lean spelling is a letter there or not there. `עיר` and `עור`
    // are two words, and a rule loose enough to join them would be a wildcard
    // over the two commonest letters in the language.
    let index = loaded();
    assert_eq!(spelled(&index, "עיר"), [7], "one letter became the other");
    assert_eq!(spelled(&index, "עור"), [8], "one letter became the other");
}

#[test]
fn a_word_of_two_letters_is_never_the_answer_and_never_the_question() {
    // `יום` without its `ו` is `ים`. The rung used to go there, and in Smart
    // that is every sea on the shelf under a search for a day.
    let index = loaded();
    assert_eq!(
        spelled(&index, "יום"),
        [5],
        "the letter was taken out of יום"
    );
    assert_eq!(
        spelled(&index, "ים"),
        [6],
        "a word of two letters was respelled"
    );
    assert!(
        !Widened::new(Query::new("ים"), [SPELLINGS])
            .widening()
            .changes_anything(),
        "a word of two letters was given spellings"
    );
}

#[test]
fn the_spellings_are_one_alternative_however_many_there_are() {
    // The whole of F3. Six alternatives a word was six times the exact
    // searches a phrase cost; one pattern is one.
    for typed in ["אליעזר", "כהן", "קידושין", "דבר"] {
        let widening = Widened::new(Query::new(typed), [SPELLINGS]).widening();
        assert_eq!(
            widening.positions[0].alternatives.len(),
            2,
            "{typed}: the word, and one pattern for its spellings"
        );
    }
}

// ---------------------------------------------------------------------------
// The other two operators
// ---------------------------------------------------------------------------

#[test]
fn a_word_that_contains_the_fuller_spelling_is_found_by_contains() {
    let index = loaded();
    let query = Query::new("דבר").matching(Match::Contains);
    assert_eq!(
        wide_lines(&index, &Widened::new(query, [SPELLINGS])),
        [1, 2, 13]
    );
}

#[test]
fn the_leaner_spelling_is_found_by_its_letters() {
    // `~דיבור` asks for those five letters in order, so `דבר` does not answer
    // it. With the spellings applied the `י` and the `ו` are not required.
    let index = loaded();
    let query = Query::new("דיבור").matching(Match::Letters);
    let reached = wide_lines(&index, &Widened::new(query, [SPELLINGS]));
    assert!(reached.contains(&1), "{reached:?}");
    assert!(reached.contains(&2), "{reached:?}");
}

// ---------------------------------------------------------------------------
// Everything on one word
// ---------------------------------------------------------------------------

#[test]
fn a_prefix_a_fuller_spelling_and_an_ending_are_reached_on_one_word() {
    // F4. `והכוהנים` is `כהן` with all three, and each rung alone — and each
    // pair — stops short of it.
    let index = loaded();
    let endings = Rung::named("endings").expect("the endings rung");
    let all = [PREFIXES, endings, SPELLINGS];
    for missing in 0..3 {
        let two: Vec<Rung> = all
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != missing)
            .map(|(_, r)| *r)
            .collect();
        let reached = wide_lines(&index, &Widened::new(Query::new("כהן"), two.clone()));
        assert_eq!(reached, [10], "{two:?} reached it without the third");
    }
    assert_eq!(
        wide_lines(&index, &Widened::new(Query::new("כהן"), all)),
        [9, 10]
    );
}

#[test]
fn smart_mode_finds_the_word_with_all_three_on_it() {
    let index = loaded();
    let answered = Smart::new(Query::new("כהן"))
        .run(&index)
        .expect("a smart search");
    let mut found: Vec<u32> = answered.found.hits.iter().map(line_of).collect();
    found.sort_unstable();
    assert_eq!(found, [9, 10]);
    assert_eq!(answered.from_other_forms(), 1);
}

#[test]
fn smart_mode_answers_a_phrase_of_four_words() {
    // F3, from the outside. Refused before, with *4032 exact searches (the
    // limit is 1024)*, for these words and for any four.
    let index = loaded();
    let answered = Smart::new(Query::new("אמר רבי אליעזר שלש").together(Together::Phrase))
        .run(&index)
        .expect("a phrase of four words is a question Smart can answer");
    let found: Vec<u32> = answered.found.hits.iter().map(line_of).collect();
    assert_eq!(found, [12]);
}

#[test]
fn a_hit_marks_the_word_that_answered_in_whatever_it_is_wearing() {
    let index = loaded();
    let answered = Smart::new(Query::new("כהן"))
        .run(&index)
        .expect("a smart search");
    let mut marked: Vec<String> = Vec::new();
    for hit in &answered.found.hits {
        for (start, end) in answered.found.marks(hit) {
            marked.push(hit.text[start..end].to_string());
        }
    }
    marked.sort();
    assert_eq!(marked, ["והכוהנים", "כהן"]);
}
