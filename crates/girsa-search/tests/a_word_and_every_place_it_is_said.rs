//! #48 — a word, and every place the shelf says it.
//!
//! The acceptance for the item is a reader who selects a word and gets *all* of
//! it: every instance, in the shelf's own order, each one able to say where in
//! the printed line it sits. So these tests are about three things a concordance
//! can get wrong while still looking right:
//!
//! 1. **It lists fewer places than it counted** — a bounded list that does not
//!    say it was cut reads as *this is all of them*.
//! 2. **It ranks**, which turns *every place* into *the best places* without
//!    changing the header.
//! 3. **It widens**, which turns *this word* into *words like this word* — the
//!    one thing a concordance must never do, because the whole value of a
//!    concordance is that the count is of one form.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_corpus::import::{Segment, SegmentKind};
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_corpus::work::{Source, Work};
use girsa_search::bar::Bar;
use girsa_search::concordance::{concordance, one_form, Asking, NotAForm, AT_MOST};
use girsa_search::facets::Catalogue;
use girsa_search::index::SearchIndex;
use girsa_search::scope::Scope;

/// Three seforim, and one word that appears in two of them, twice in the first.
///
/// Small enough to count by hand, which is the point: every assertion here is
/// against a number this file can derive from the fixture rather than from the
/// index.
const BAVLI: [&str; 3] = [
    "יתגבר כארי לעמוד בבוקר",
    "לעולם יהא אדם עז כנמר קל כנשר",
    "יתגבר כארי אף שהוא קשה",
];

const SHULCHAN_ARUKH: [&str; 2] = ["יתגבר כארי לעבוד את בוראו", "ויכוין לבו לשמים"];

const MISHNAH_BERURAH: [&str; 2] = ["כארי — ולא כאריה", "ויבטח בה׳"];

struct Shelf {
    bar: Bar,
}

fn work(slug: &str, title: &str) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: title.to_string(),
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

fn segment(slug: &str, n: u32, text: &str) -> Segment {
    Segment {
        id: SegmentId::new(slug, vec!["1".to_string(), n.to_string()], Ordinal::root(n)),
        kind: SegmentKind::Text,
        text: text.to_string(),
        anchors: Vec::new(),
    }
}

fn shelf() -> Shelf {
    let works = vec![
        work("bavli/berakhot", "ברכות"),
        work("shulchan-arukh/orach-chayim", "שולחן ערוך אורח חיים"),
        work("mishnah-berurah", "משנה ברורה"),
    ];
    let lines: [(&str, &[&str]); 3] = [
        ("bavli/berakhot", &BAVLI),
        ("shulchan-arukh/orach-chayim", &SHULCHAN_ARUKH),
        ("mishnah-berurah", &MISHNAH_BERURAH),
    ];
    let index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    for (slug, texts) in lines {
        for (i, text) in texts.iter().enumerate() {
            #[allow(clippy::cast_possible_truncation)]
            let n = (i + 1) as u32;
            writer
                .add(&segment(slug, n, text), &[])
                .expect("adding a segment");
        }
    }
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    Shelf {
        bar: Bar::new(
            index,
            Catalogue::of(&works),
            &std::env::temp_dir().join("girsa-48-concordance"),
            None,
        ),
    }
}

/// Every place in the fixture that says `כארי`, counted from the fixture.
fn places_of_kari() -> usize {
    BAVLI
        .iter()
        .chain(SHULCHAN_ARUKH.iter())
        .chain(MISHNAH_BERURAH.iter())
        .filter(|line| {
            line.split_whitespace()
                .any(|word| word.trim_matches('־') == "כארי")
        })
        .count()
}

#[test]
fn every_place_is_listed_and_the_count_is_the_count() {
    let shelf = shelf();
    let found = concordance(&shelf.bar, "כארי", Asking::default()).expect("a concordance");
    let expected = places_of_kari();
    assert_eq!(found.total, expected, "{found:?}");
    assert_eq!(found.shown, expected, "the list is every place, not a page");
    assert!(!found.is_cut());
    // Three seforim hold it, which is what makes this a shelf-wide answer rather
    // than a list of one sefer's repetitions.
    assert_eq!(found.seforim, 3, "{:?}", found.places);
}

#[test]
fn the_places_are_in_reading_order_not_in_score_order() {
    // A concordance has no best hit: every place matched the same form. So the
    // order is the shelf's — and it is *checked*, because equal scores make both
    // orders look plausible and only one of them stays put when the index is
    // rebuilt.
    let shelf = shelf();
    let found = concordance(&shelf.bar, "כארי", Asking::default()).expect("a concordance");
    let ids: Vec<SegmentId> = found.places.iter().map(|place| place.id.clone()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted, "reading order");
}

#[test]
fn a_place_says_where_in_the_printed_line_the_form_sits() {
    // The acceptance's other half: a hit a reader lands on must be a position,
    // not a bare verse. `marks` are offsets into the printed text, so they are
    // checked against the fixture's own line rather than against `shown`, which
    // has brackets added and characters dropped.
    let shelf = shelf();
    let found = concordance(&shelf.bar, "כארי", Asking::default()).expect("a concordance");
    let place = found
        .places
        .iter()
        .find(|place| place.work == "bavli/berakhot")
        .expect("a place in the Bavli");
    assert_eq!(place.marks.len(), 1, "{place:?}");
    let (from, to) = place.marks[0];
    let line = BAVLI[0];
    // Byte spans, which is what `Marker::marks` speaks — slicing chars here would
    // read the mark as pointing one word further on, which is how this test was
    // first written and how it first failed.
    let marked = &line[from..to];
    assert_eq!(
        girsa_hebrew::normalize(marked),
        found.indexed,
        "the mark covers the word that answered, and nothing else"
    );
    // And the snippet shows it, bracketed — a list of forty places with no
    // visible match is a list a reader has to land in all forty to read.
    assert!(place.shown.contains(&format!("[{marked}]")), "{place:?}");
}

#[test]
fn a_pointed_selection_is_answered_about_the_bare_word_and_says_so() {
    // The index holds normal forms (W11), so `וַיֹּאמֶר` and `ויאמר` are one
    // question. What must not happen is the *reader* being told the pointed word
    // is what was counted.
    let shelf = shelf();
    let found = concordance(&shelf.bar, "כָּאֲרִי", Asking::default()).expect("a concordance");
    assert_eq!(found.indexed, "כארי");
    assert!(!found.as_typed(), "{found:?}");
    assert_eq!(found.total, places_of_kari());
    assert!(found.describe().contains("כארי"), "{}", found.describe());
}

#[test]
fn a_phrase_is_refused_by_name_and_told_where_to_go() {
    // *Every place this word is said* and *every place these two words are said
    // together* are different questions with different counts. Answering the
    // first when the second was asked is the failure, so it is refused and the
    // two commands that do answer sentences are named.
    let shelf = shelf();
    let refused = concordance(&shelf.bar, "יתגבר כארי", Asking::default())
        .expect_err("two words are not a concordance");
    assert!(refused.contains("find"), "{refused}");
    assert!(refused.contains("where-from"), "{refused}");
}

#[test]
fn a_bound_that_cuts_the_list_says_that_it_cut_the_list() {
    let shelf = shelf();
    let found = concordance(
        &shelf.bar,
        "כארי",
        Asking {
            at_most: 2,
            ..Asking::default()
        },
    )
    .expect("a concordance");
    assert_eq!(
        found.total,
        places_of_kari(),
        "the count is still the count"
    );
    assert_eq!(found.shown, 2);
    assert!(found.is_cut());
    // The count is not the only thing that survives the bound: the seforim are
    // counted over the whole result set too. Deriving them from the two places
    // that fit said *975 places in 5 seforim* on the real shelf, because the
    // bound was recomputing a fact about a set it had already cut.
    assert_eq!(found.seforim, 3, "{:?}", found.places);
    let said = found.describe();
    assert!(said.contains("מוצגים 2"), "{said}");
    assert!(said.contains("ב־3 ספרים"), "{said}");
}

#[test]
fn a_form_the_shelf_does_not_hold_is_zero_and_is_not_widened_into_a_guess() {
    // `כאריי` is one letter away from a word the shelf has three times, and the
    // ladder's spelling rung reaches `כארי` from it — the search bar finds two
    // places for this, offered and counted as an offer. A concordance may not: a
    // count of near matches presented as *the places this word is said* is a
    // wrong count that looks like a right one.
    //
    // (The pair is measured, not assumed: a first draft used `כאריות` and stayed
    // green when the mode was switched to Smart, because nothing in the ladder
    // reaches it. A guard that cannot fail is the shape this repository refuses
    // by name.)
    let shelf = shelf();
    let found = concordance(&shelf.bar, "כאריי", Asking::default()).expect("a concordance");
    assert_eq!(found.total, 0, "{found:?}");
    assert!(found.places.is_empty());
    assert_eq!(found.describe(), "אין בשום ספר");
}

#[test]
fn a_scope_narrows_the_places_and_the_count_together() {
    // The pane's concordance and the shelf-wide one are one question with one
    // chip different (spec.md §9.8). If the count did not move with the list,
    // the header would be describing a search that did not happen.
    let shelf = shelf();
    let only = Scope::everything().only(["bavli/berakhot".to_string()], "בבלי");
    let found = concordance(
        &shelf.bar,
        "כארי",
        Asking {
            scope: Some(only),
            ..Asking::default()
        },
    )
    .expect("a concordance");
    assert_eq!(found.seforim, 1);
    assert!(
        found
            .places
            .iter()
            .all(|place| place.work == "bavli/berakhot"),
        "{:?}",
        found.places
    );
    assert_eq!(
        found.total,
        BAVLI
            .iter()
            .filter(|line| line
                .split_whitespace()
                .any(|word| word.trim_matches('־') == "כארי"))
            .count()
    );
}

#[test]
fn the_default_bound_is_the_one_this_module_states() {
    // A default written in one place and read in another is how a caller ends up
    // asking for a different number than the document says. `Asking::bound` is
    // the one reader.
    assert_eq!(Asking::default().bound(), AT_MOST);
    assert_eq!(
        Asking {
            at_most: 7,
            ..Asking::default()
        }
        .bound(),
        7
    );
}

#[test]
fn what_is_not_a_form_says_which_way_it_is_not_one() {
    // The window looks its sentence up by name, so *nothing was highlighted* and
    // *that is a phrase* have to arrive as two different things rather than as two
    // Hebrew sentences somebody would have to read to tell apart.
    assert_eq!(one_form(""), Err(NotAForm::Nothing));
    assert_eq!(one_form("  \u{5be} , "), Err(NotAForm::Nothing));
    assert_eq!(one_form("יתגבר כארי"), Err(NotAForm::Words(2)));
    // A maqaf is a boundary in the index (W11), so it is one here.
    assert_eq!(one_form("בית־המקדש"), Err(NotAForm::Words(2)));
    // …and one word is the form the index holds: pointing off, the final folded.
    assert_eq!(one_form("כָּאֲרִי"), Ok("כארי".to_string()));
    assert_eq!(one_form(" שמים, "), Ok("שמימ".to_string()));
}

#[test]
fn a_place_carries_the_text_its_marks_are_offsets_into() {
    // A caller that draws a place needs the words and not a rendering of them:
    // `shown` has brackets added, and the corpus has brackets of its own.
    let shelf = shelf();
    let found = concordance(&shelf.bar, "כארי", Asking::default()).expect("a concordance");
    assert!(!found.places.is_empty());
    for place in &found.places {
        assert_eq!(place.characters, place.text.chars().count());
        for (from, to) in &place.marks {
            assert_eq!(
                place.text.get(*from..*to),
                Some("כארי"),
                "{} marks {from}..{to} of {:?}",
                place.id,
                place.text
            );
        }
    }
    // Not on the wire: a program has `shown`, and did not ask for the segments.
    let sent = serde_json::to_value(&found).expect("an answer serializes");
    assert!(sent["places"][0].get("text").is_none(), "{sent}");
}

// ---------------------------------------------------------------------------
// The acceptance, past the bound: *lists every occurrence*.
//
// Everything above is true of a word the shelf says five times. The item's own
// example is `וַיֹּאמֶר`, which a shelf says tens of thousands of times, and for a
// word like that the first version listed five hundred places chosen by the
// search's ranking and had no way to the rest.

/// A shelf that says `ויאמר` more often than one answer holds, in three seforim.
///
/// Built so that no accident makes a wrong order look right: the lines go into
/// the index **backwards**, so insert order is the reverse of reading order,
/// and the lines differ in length, so the search's ranking — which prefers a
/// short line — is neither.
fn a_long_shelf() -> (Shelf, Vec<SegmentId>) {
    const SAID: [(&str, &str, u32); 3] = [
        ("bereshit", "בראשית", 700),
        ("rashi-al-bereshit", "רש״י על בראשית", 30),
        ("shemot", "שמות", 620),
    ];
    let works: Vec<Work> = SAID
        .iter()
        .map(|(slug, title, _)| work(slug, title))
        .collect();
    let index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    let mut says: Vec<SegmentId> = Vec::new();
    for (slug, _, lines) in SAID.iter().rev() {
        for n in (1..=*lines * 2).rev() {
            // Every other line says it; the ones between say a word that has
            // it inside, which a concordance must not count.
            let padding = "מילה ".repeat((n % 7) as usize);
            let text = if n % 2 == 0 {
                format!("{padding}ויאמר אליו {n}")
            } else {
                format!("{padding}ויאמרו אליו {n}")
            };
            let line = segment(slug, n, &text);
            if n % 2 == 0 {
                says.push(line.id.clone());
            }
            writer.add(&line, &[]).expect("adding a segment");
        }
    }
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    // Reading order, worked out here from the ids and not taken from the engine.
    says.sort();
    let bar = Bar::new(
        index,
        Catalogue::of(&works),
        &std::env::temp_dir().join("girsa-48-concordance-long"),
        None,
    );
    (Shelf { bar }, says)
}

fn ids(found: &girsa_search::concordance::Found) -> Vec<SegmentId> {
    found.places.iter().map(|place| place.id.clone()).collect()
}

#[test]
fn a_cut_list_is_the_first_places_in_reading_order_and_not_the_best_ranked() {
    // Two of the three places, on the small shelf. They are the first two the
    // shelf holds — both in Berakhot — and not the two the search scores
    // highest, which is what came back when the bound was taken off the
    // search's pages: the short line in the Mishnah Berurah first.
    let shelf = shelf();
    let found = concordance(
        &shelf.bar,
        "כארי",
        Asking {
            at_most: 2,
            ..Asking::default()
        },
    )
    .expect("a concordance");
    let works: Vec<&str> = found
        .places
        .iter()
        .map(|place| place.work.as_str())
        .collect();
    assert_eq!(
        works,
        ["bavli/berakhot", "bavli/berakhot"],
        "{:?}",
        found.places
    );
}

#[test]
fn every_place_is_reached_by_walking_and_none_of_them_twice() {
    let (shelf, says) = a_long_shelf();
    assert_eq!(says.len(), 1350, "the fixture moved");
    assert!(
        says.len() > 2 * AT_MOST,
        "the walk has to cross the bound twice"
    );

    let mut walked: Vec<SegmentId> = Vec::new();
    let mut stretches: Vec<usize> = Vec::new();
    let mut from = Some(0);
    while let Some(at) = from {
        let found = concordance(
            &shelf.bar,
            "וַיֹּאמֶר",
            Asking {
                from: at,
                ..Asking::default()
            },
        )
        .expect("a concordance");
        // Every stretch says the whole count and the whole spread.
        assert_eq!(found.total, says.len());
        assert_eq!(found.seforim, 3);
        assert_eq!(found.from, at);
        stretches.push(found.shown);
        walked.extend(ids(&found));
        from = found.next();
        assert!(stretches.len() <= 4, "the walk does not end: {stretches:?}");
    }
    assert_eq!(stretches, [AT_MOST, AT_MOST, 350]);
    // The acceptance: every occurrence, in reading order, once.
    assert_eq!(
        walked, says,
        "the stretches laid end to end are not the list"
    );
}

#[test]
fn a_stretch_is_cut_out_of_reading_order_wherever_it_starts() {
    let (shelf, says) = a_long_shelf();
    // Across the join between two seforim, and from the middle of one.
    for (from, at_most) in [(0, 3), (695, 10), (699, 40), (729, 5), (1348, 500)] {
        let found = concordance(
            &shelf.bar,
            "ויאמר",
            Asking {
                from,
                at_most,
                ..Asking::default()
            },
        )
        .expect("a concordance");
        let until = (from + at_most).min(says.len());
        assert_eq!(
            ids(&found),
            says[from..until],
            "from {from}, at most {at_most}"
        );
    }
}

#[test]
fn a_stretch_says_which_one_it_is_and_whether_there_is_another() {
    let (shelf, says) = a_long_shelf();
    let middle = concordance(
        &shelf.bar,
        "ויאמר",
        Asking {
            from: 500,
            ..Asking::default()
        },
    )
    .expect("a concordance");
    assert!(middle.is_cut());
    assert_eq!(middle.next(), Some(1000));
    let said = middle.describe();
    assert!(said.contains("מוצגים 501–1000"), "{said}");
    // One place is said as one, not as a stretch from itself to itself.
    let one = concordance(
        &shelf.bar,
        "ויאמר",
        Asking {
            from: 1349,
            ..Asking::default()
        },
    )
    .expect("a concordance");
    assert_eq!(one.shown, 1);
    assert!(
        one.describe().ends_with("(מוצג 1350)"),
        "{}",
        one.describe()
    );

    // Past the end is an empty stretch with the count still on it — an answer
    // about the list, not an error — and nothing after it to ask for.
    let past = concordance(
        &shelf.bar,
        "ויאמר",
        Asking {
            from: says.len() + 5,
            ..Asking::default()
        },
    )
    .expect("a concordance");
    assert!(past.places.is_empty());
    assert_eq!(past.total, says.len());
    assert_eq!(past.next(), None);
}

#[test]
fn a_walk_inside_one_sefer_is_that_sefer_and_all_of_it() {
    let (shelf, says) = a_long_shelf();
    let in_shemot: Vec<SegmentId> = says
        .iter()
        .filter(|id| id.work() == "shemot")
        .cloned()
        .collect();
    assert_eq!(in_shemot.len(), 620);
    let only = Scope::everything().only(["shemot".to_string()], "שמות");
    let mut walked = Vec::new();
    let mut from = Some(0);
    while let Some(at) = from {
        let found = concordance(
            &shelf.bar,
            "ויאמר",
            Asking {
                scope: Some(only.clone()),
                from: at,
                ..Asking::default()
            },
        )
        .expect("a concordance");
        assert_eq!((found.total, found.seforim), (620, 1));
        walked.extend(ids(&found));
        from = found.next();
    }
    assert_eq!(walked, in_shemot);
}


/// #86: equal scores break by `SegmentId::Ord` — work, then the ordinal as a
/// number — and not by the document address or the written id's lexical text
/// (which would put `#10` before `#9`). The documents are inserted in reverse
/// and interleaved order, so neither insertion order nor segment order can
/// accidentally be the expected answer.
#[test]
fn equal_scores_break_by_the_segment_id_as_a_number_and_not_as_text() {
    let index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    let plans = [
        ("b", 2_u32),
        ("a", 10),
        ("b", 9),
        ("a", 2),
        ("a", 9),
        ("b", 1),
        ("a", 1),
        ("b", 10),
    ];
    for (slug, n) in plans {
        let id = SegmentId::new(
            slug,
            vec![n.to_string()],
            Ordinal::root(n),
        );
        writer
            .add(
                &Segment {
                    id,
                    kind: SegmentKind::Text,
                    text: "כארי".to_string(),
                    anchors: Vec::new(),
                },
                &[],
            )
            .expect("adding a segment");
    }
    writer.commit().expect("committing");
    index.reload().expect("reloading");

    let hits = index.words("כארי").expect("a lookup");
    assert_eq!(hits.len(), plans.len());
    let first = hits[0].score;
    for hit in &hits {
        assert_eq!(hit.score, first, "the documents are meant to tie: {hit:?}");
    }
    let got: Vec<String> = hits.iter().map(|hit| hit.id.to_string()).collect();
    assert_eq!(
        got,
        [
            "girsa:a/1#1",
            "girsa:a/2#2",
            "girsa:a/9#9",
            "girsa:a/10#10",
            "girsa:b/1#1",
            "girsa:b/2#2",
            "girsa:b/9#9",
            "girsa:b/10#10",
        ],
        "ties are in reading order, numeric ordinal and work first"
    );
}
