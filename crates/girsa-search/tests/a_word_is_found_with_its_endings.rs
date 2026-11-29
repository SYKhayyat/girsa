//! A word typed bare reaches the same word wearing an ending (issue #17).
//!
//! spec.md §9.4 has the sentence this was missing from: *"43 results — 12 match
//! other forms of כתב"*. The ladder could reach `וכשהמלך` from `מלך` — letters in
//! front — and had nothing at all for letters behind. `כתב` did not find `כתבו`,
//! `ספר` did not find `ספרים`, in the literal mode's offers or in Smart, and the
//! only rung that got there was the consonant skeleton, which also gets to
//! `כותבין` and `מכתיב` and is never applied by Smart for that reason.
//!
//! What is asserted here is the rung's whole contract, both columns of §9.6's
//! table:
//!
//! - **offered** in the literal mode with its count worked out, and nothing
//!   applied;
//! - **applied** by Smart, announced, and undone by one query;
//! - both directions — an ending put on, and the typed word's own ending taken
//!   off;
//! - and the three floors that keep it from being a wildcard: the word in front
//!   of an ending is whole (`חי` is not inside `אחיו`), an ending of one letter
//!   is never taken off (`שלום` is not `שלו`), and what is left is never a
//!   particle (`עלינו` is not every `על` on the shelf).

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_corpus::import::{Segment, SegmentKind};
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_hebrew::VariantKind;
use girsa_search::index::SearchIndex;
use girsa_search::ladder::{Rung, Standing, Widened};
use girsa_search::smart::Smart;
use girsa_search::torat_emet::{Match, Query, Together};

const PREFIXES: Rung = Rung::Forms(VariantKind::PrefixPeeled);

/// The rung, by the name it travels under.
///
/// By name and not by variant, so this file compiles on a tree that has no
/// such rung and fails there for the reason it should: nothing answers to it.
fn endings() -> Rung {
    Rung::named("endings").expect("a rung of the ladder named `endings`")
}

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

/// Each line is there for one claim, and the number is what the claims cite.
fn shelf() -> Vec<&'static str> {
    vec![
        // 1 · the word, bare.
        "כתב משה את התורה",
        // 2 · the same word with an ending.
        "והם כתבו על הלוח",
        // 3 · with a prefix **and** an ending — reachable only when both rungs
        //     are applied.
        "אלו שכתבתי לך",
        // 4 · the letters with `נ` in front, which is not a prefix: never
        //     reached. And `ספר` behind one that is.
        "ונכתבו בספר",
        // 5 · a plural.
        "שלשה ספרים נפתחים",
        // 6 · its singular.
        "ספר תורה שנמצא",
        // 7, 8 · a word that is on the shelf only with an ending on it.
        "דברים אחדים",
        "ושמע את דבריו",
        // 9, 10 · `שלום` is not `שלו` + `ם`.
        "הכל שלו",
        "שלום רב",
        // 11, 12 · `עלינו` is `על` + `ינו`, and `על` is a particle.
        "על השלחן",
        "עלינו לשבח",
        // 13, 14 · `חי` is not inside `אחיו`.
        "אחיו של יוסף",
        "וחי בהם",
        // 15 · prefix and ending at once, on the other word.
        "בספרו של הרמבם",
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

fn lines(index: &SearchIndex, query: &Query) -> Vec<u32> {
    let found = index.search(query).expect("a search");
    let mut out: Vec<u32> = found.hits.iter().map(line_of).collect();
    out.sort_unstable();
    out
}

fn wide_lines(index: &SearchIndex, widened: &Widened) -> Vec<u32> {
    let found = index.search_widened(widened).expect("a widened search");
    let mut out: Vec<u32> = found.hits.iter().map(line_of).collect();
    out.sort_unstable();
    out
}

// ---------------------------------------------------------------------------
// The rung
// ---------------------------------------------------------------------------

#[test]
fn the_ladder_has_a_rung_for_endings_and_it_can_be_climbed() {
    let rung = endings();
    assert_eq!(rung.standing(), Standing::Ready);
    assert_eq!(rung.name(), "endings");
    assert_eq!(rung.label(), "other endings");
    // With the other affix, and before the respellings: what is put on a word
    // before what is done to its letters.
    assert!(PREFIXES.height() < rung.height());
    assert!(rung.height() < Rung::Forms(VariantKind::KtivSwapped).height());
}

#[test]
fn a_word_typed_bare_reaches_the_same_word_with_an_ending() {
    let index = loaded();
    let typed = Query::new("כתב");
    assert_eq!(
        lines(&index, &typed),
        [1],
        "the literal mode finds the word"
    );

    let reached = wide_lines(&index, &Widened::new(typed, [endings()]));
    assert_eq!(
        reached,
        [1, 2],
        "כתבו answers כתב with an ending; שכתבתי and נכתבו have letters in front"
    );
}

#[test]
fn a_word_typed_with_an_ending_reaches_the_word_without_it() {
    // The other direction, which every rung has where the two differ: the
    // reader typed the longer word and the page has the shorter one.
    let index = loaded();
    let typed = Query::new("ספרים");
    assert_eq!(lines(&index, &typed), [5]);
    assert_eq!(
        wide_lines(&index, &Widened::new(typed, [endings()])),
        [5, 6]
    );
}

#[test]
fn the_endings_are_offered_on_a_zero_with_the_count_worked_out() {
    // `דבר` is on this shelf only as `דברים` and `דבריו`. The literal mode says
    // zero, offers the rung with the number already beside it, and applies
    // nothing.
    let index = loaded();
    let typed = Query::new("דבר");
    assert_eq!(index.search(&typed).expect("a search").total, 0);

    let offers = index.offers(&typed);
    let offer = offers
        .offers
        .iter()
        .find(|o| o.rung == endings())
        .expect("an offer of the word's endings");
    assert_eq!(offer.count, 2, "two lines, counted before any click");
    assert_eq!(offer.label, "other endings");
    assert_eq!(wide_lines(&index, &offer.widened), [7, 8]);

    let after = index.search(&typed).expect("a search");
    assert_eq!(after.total, 0, "pricing an offer applied it");
    assert!(after.widening.is_none());
}

#[test]
fn the_count_beside_the_offer_is_what_clicking_it_produces() {
    let index = loaded();
    for typed in ["כתב", "ספר", "ספרים", "דבר", "שלום", "עלינו", "חי"] {
        for offer in index.offers(&Query::new(typed)).offers {
            let found = index.search_widened(&offer.widened).expect("applied");
            assert_eq!(
                found.total, offer.count,
                "{typed:?} · {:?} promised {} and produced {}",
                offer.rung, offer.count, found.total
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The floors
// ---------------------------------------------------------------------------

#[test]
fn the_word_in_front_of_an_ending_is_the_whole_word() {
    // The issue's own example: `חי` never matches inside `אחיו`. `א` is not a
    // prefix, so neither rung — nor the two together — may reach it.
    let index = loaded();
    let alone = wide_lines(&index, &Widened::new(Query::new("חי"), [endings()]));
    assert!(!alone.contains(&13), "{alone:?}");
    let both = wide_lines(
        &index,
        &Widened::new(Query::new("חי"), [PREFIXES, endings()]),
    );
    assert_eq!(both, [14], "וחי and nothing else");

    // And the same for `כתב` inside `נכתבו`.
    let both = wide_lines(
        &index,
        &Widened::new(Query::new("כתב"), [PREFIXES, endings()]),
    );
    assert!(!both.contains(&4), "{both:?}");
}

#[test]
fn an_ending_of_one_letter_is_never_taken_off() {
    // `שלום` ends in a letter that is an ending. Taking it off would answer
    // *peace* with every `שלו` on the shelf — and the same rule would make
    // `היום` into `היו` and `תורה` into `תור`.
    let index = loaded();
    let reached = wide_lines(&index, &Widened::new(Query::new("שלום"), [endings()]));
    assert_eq!(reached, [10], "the one-letter ending was taken off");
}

#[test]
fn what_is_left_under_an_ending_is_never_a_particle() {
    // `עלינו` really is `על` + `ינו`. A reader who typed it did not ask for
    // every `על` in Shas, which is what a two-letter stem would hand them.
    let index = loaded();
    let reached = wide_lines(&index, &Widened::new(Query::new("עלינו"), [endings()]));
    assert_eq!(reached, [12], "a stem of two letters was offered");
}

#[test]
fn an_abbreviation_is_not_given_endings() {
    // `שו"ע` is not a word that inflects, and `ש"ות` does not end in a plural.
    for typed in ["שו\"ע", "ש\"ות", "abc"] {
        let widening = Widened::new(Query::new(typed), [endings()]).widening();
        assert!(!widening.changes_anything(), "{typed:?} was given endings");
    }
}

#[test]
fn the_endings_are_not_put_on_under_an_operator_that_already_reaches_them() {
    // `contains כתב` already finds `כתבו`. A chip that changes nothing is a
    // lie about what the engine can do — the prefix rung's ruling, kept.
    for matching in [Match::Contains, Match::Letters] {
        let query = Query::new("כתב").matching(matching);
        let widening = Widened::new(query, [endings()]).widening();
        assert!(!widening.changes_anything(), "{matching:?}");
    }
}

// ---------------------------------------------------------------------------
// Where it meets the prefix rung
// ---------------------------------------------------------------------------

#[test]
fn a_prefix_and_an_ending_on_one_word_are_reached_when_both_rungs_are_applied() {
    // A word can wear both at once. Reaching `בספר` and `ספרו` and not
    // `בספרו` would be a gap nobody could predict from the two chips.
    let index = loaded();
    let typed = Query::new("ספר");
    assert_eq!(
        wide_lines(&index, &Widened::new(typed.clone(), [PREFIXES])),
        [4, 6]
    );
    assert_eq!(
        wide_lines(&index, &Widened::new(typed.clone(), [endings()])),
        [5, 6]
    );
    assert_eq!(
        wide_lines(&index, &Widened::new(typed, [PREFIXES, endings()])),
        [4, 5, 6, 15]
    );
}

#[test]
fn the_two_together_cost_a_phrase_no_more_than_the_prefixes_did() {
    // Every alternative at a position multiplies the exact searches a phrase
    // takes, and past the ceiling Smart refuses. So where the prefix rung is
    // already applied the ending rides on its alternative instead of being
    // one more: `…כתב…` in the place of `…כתב`.
    let query = Query::new("גדול נכנס").together(Together::Phrase);
    let without = Widened::new(query.clone(), [PREFIXES]).widening();
    let with = Widened::new(query, [PREFIXES, endings()]).widening();
    assert!(with.changes_anything());
    for (a, b) in without.positions.iter().zip(&with.positions) {
        assert_eq!(
            a.alternatives.len(),
            b.alternatives.len(),
            "{} grew by an alternative",
            a.typed
        );
    }
}

#[test]
fn a_typed_words_own_prefix_and_own_ending_come_off_together() {
    // `ובספרים` is `ספר` with two prefixes and an ending. Each rung took its
    // own off and neither took both, so the word itself was never reached.
    let index = loaded();
    let typed = Query::new("ובספרים");
    let prefixes = wide_lines(&index, &Widened::new(typed.clone(), [PREFIXES]));
    assert_eq!(prefixes, [5], "the prefixes off: ספרים");
    let both = wide_lines(&index, &Widened::new(typed, [PREFIXES, endings()]));
    assert_eq!(both, [4, 5, 6], "and with the ending off too: בספר, ספר");
}

// ---------------------------------------------------------------------------
// What is marked
// ---------------------------------------------------------------------------

#[test]
fn a_hit_marks_the_whole_word_that_answered() {
    // The reader is looking at `שכתבתי`. A mark on `כתב` in the middle of it
    // would point at letters inside a word; the word that answered is all of
    // it, prefix and ending.
    let index = loaded();
    let widened = Widened::new(Query::new("כתב"), [PREFIXES, endings()]);
    let found = index.search_widened(&widened).expect("a widened search");
    let mut marked: Vec<String> = Vec::new();
    for hit in &found.hits {
        for (start, end) in found.marks(hit) {
            marked.push(hit.text[start..end].to_string());
        }
    }
    marked.sort();
    assert_eq!(marked, ["כתב", "כתבו", "שכתבתי"]);
}

#[test]
fn the_words_the_index_answers_with_are_the_words_the_rule_says() {
    // Two descriptions of one rule: a regex the index runs and a function the
    // highlight asks. If they drift, a hit is marked on a word that did not
    // match, or found with nothing marked. So: one word to a line, every
    // shape a prefix, a spelling and an ending can make around three stems —
    // and the shapes that must not answer — and the lines found have to be
    // exactly the lines the rule picks.
    let fronts = ["", "ו", "ש", "וכש", "וכשה", "והוכש", "נ", "א", "וא"];
    let backs = ["", "ו", "ים", "ותיהם", "תי", "א", "ר", "וו", "ימים"];
    let stems = ["כתב", "בב", "שש"];
    // The first stem, written fuller: one letter in, two in, two in one
    // place, and three in one place, which is one too many.
    let spelt = [
        "כתב",
        "כותב",
        "כתיב",
        "כיתוב",
        "כוותב",
        "כתויב",
        "כתוויב",
        "בב",
        "שש",
    ];
    let mut words: Vec<String> = Vec::new();
    for stem in spelt {
        for front in fronts {
            for back in backs {
                words.push(format!("{front}{stem}{back}"));
            }
        }
    }
    words.sort();
    words.dedup();

    let index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    for (i, word) in words.iter().enumerate() {
        #[allow(clippy::cast_possible_truncation)]
        writer
            .add(&segment(i as u32 + 1, word), &[])
            .expect("adding a segment");
    }
    writer.commit().expect("committing");
    index.reload().expect("reloading");

    for stem in stems {
        let spellings = Rung::Forms(VariantKind::KtivSwapped);
        for rungs in [
            vec![endings()],
            vec![PREFIXES, endings()],
            vec![spellings],
            vec![PREFIXES, spellings],
            vec![endings(), spellings],
            vec![PREFIXES, endings(), spellings],
        ] {
            // The pieces the rungs also ask for — a peeled or stripped stem —
            // are plain words and are the same in both descriptions, so the
            // whole widening is compared, not the one pattern.
            let widened = Widened::new(Query::new(stem), rungs.clone());
            let widening = widened.widening();
            let said: Vec<&String> = words
                .iter()
                .filter(|word| widening.matches_word(&girsa_hebrew::normalize(word)))
                .collect();
            let counted = index.count_widened(&widened).expect("a count");
            assert_eq!(
                counted,
                said.len(),
                "{stem} under {rungs:?}: the index found {counted} and the rule says {said:?}"
            );
            assert!(!said.is_empty(), "{stem}: not even the word itself");
            assert!(said.len() < words.len() / 2, "{stem}: nearly everything");
        }
    }
}

// ---------------------------------------------------------------------------
// Smart: applied, and announced
// ---------------------------------------------------------------------------

#[test]
fn smart_mode_finds_the_endings_and_says_how_many_it_added() {
    // spec.md §9.4, the sentence itself: so many results, so many of them
    // other forms of `כתב`.
    let index = loaded();
    let answered = Smart::new(Query::new("כתב"))
        .run(&index)
        .expect("a smart search");
    let mut found: Vec<u32> = answered.found.hits.iter().map(line_of).collect();
    found.sort_unstable();
    assert_eq!(found, [1, 2, 3], "כתב, כתבו, שכתבתי — and not נכתבו");
    assert_eq!(answered.exact_total, 1);
    assert_eq!(answered.from_other_forms(), 2);
    assert!(answered.applied.contains(&endings()));
    let said = answered.announcement();
    assert!(said.contains("other endings"), "{said}");
}

#[test]
fn smart_mode_hands_back_the_word_as_typed_for_one_click_undo() {
    // *[exact form only]* is a query, not a flag.
    let index = loaded();
    let answered = Smart::new(Query::new("כתב"))
        .run(&index)
        .expect("a smart search");
    assert_eq!(lines(&index, &answered.literal), [1]);
}

#[test]
fn smart_mode_still_answers_a_phrase_of_three_words() {
    // The ceiling on exact searches is 1,024 and three ordinary words under
    // Smart were already worth 576 of them. A rung that added an alternative
    // to every position would have turned this into a refusal.
    let index = loaded();
    let answered = Smart::new(Query::new("כהן גדול נכנס").together(Together::Phrase)).run(&index);
    assert!(answered.is_ok(), "{:?}", answered.err());
}
