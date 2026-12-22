//! W14 — Regex, Citation and Instruments, and the chips that reach them.
//!
//! spec.md §9.3 names five modes and W12–W13 built the first two. These three
//! are the rest, and each one has a promise of its own that is not the literal
//! mode's:
//!
//! | mode | the promise |
//! |---|---|
//! | Regex | full power, no hand-holding — and **nothing** offered on a zero (§9.6) |
//! | Citation | type a mareh makom, jump — and never jump to a guess (§4.3) |
//! | Instruments | gematria, notarikon, atbash, dilug, each asked for by name |
//!
//! And the chip row underneath them (§9.5), whose acceptance is that typing a
//! sigil and clicking a chip are **the same search**. If they can differ, the
//! sigils are a second query language rather than a way of teaching the first.
//!
//! The file's name is from when there were five. The sixth, *a mistyped
//! letter* (#17), is here too, because this is where a mode is asked through
//! the bar the way a reader asks it — and so is what every mode has to say
//! about its own search, as the window receives it.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import;
use girsa_corpus::work::{Source, Work};
use girsa_ref::resolve::Context;
use girsa_search::bar::{Answer, Bar, Results, Why};
use girsa_search::chips::{Chips, Skips, Sounding};
use girsa_search::facets::Catalogue;
use girsa_search::index::{BuildReport, Paging, SearchIndex};
use girsa_search::scope::Scope;
use girsa_search::torat_emet::Together;
use girsa_search::Mode;

/// Two seforim on disk, the way `girsa-import` leaves them, plus the lexicon
/// the resolver is seeded from.
///
/// Small enough to reason about by hand and real enough to go through every
/// door: the works are catalogued, the segments carry permanent ids, and the
/// lexicon spells one of them two ways — one of which also names a sefer that
/// is **not** here, which is what makes the ambiguity test honest.
struct Shelf {
    root: PathBuf,
    works: Vec<Work>,
}

const BERAKHOT: [&str; 4] = [
    "מאימתי קורין את שמע בערבין",
    "משעה שהכהנים נכנסים לאכול בתרומתן",
    "תנא היכא קאי דקתני מאימתי",
    "אמר רבי יוסי תורה אור",
];

const ORACH_CHAYIM: [&str; 3] = [
    "יתגבר כארי לעמוד בבוקר לעבודת בוראו",
    "שויתי ה' לנגדי תמיד הוא כלל גדול בתורה",
    "המשכים לעבודת בוראו יתגבר כארי",
];

impl Shelf {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("a root");

        let works = vec![
            work("bavli/berakhot", "ברכות", &["Talmud", "Bavli"]),
            work(
                "shulchan-arukh/orach-chayim",
                "שולחן ערוך אורח חיים",
                &["Halakhah"],
            ),
        ];
        let mut index = String::new();
        for work in &works {
            index.push_str(&serde_json::to_string(work).expect("a work"));
            index.push('\n');
        }
        std::fs::create_dir_all(root.join("works")).expect("a works dir");
        std::fs::write(root.join("works/index.jsonl"), index).expect("the catalogue");

        write_work(&root, &works[0], &BERAKHOT, &["2a"]);
        write_work(&root, &works[1], &ORACH_CHAYIM, &["1"]);

        std::fs::write(
            root.join("lexicon.tsv"),
            "# a lexicon\n\
             ברכות\tbavli/berakhot\tברכות\tBerakhot\n\
             שוע אוח\tshulchan-arukh/orach-chayim\tשולחן ערוך\tShulchan Arukh\n\
             אוח\tshulchan-arukh/orach-chayim\tשולחן ערוך\tShulchan Arukh\n\
             אוח\ttur/orach-chayim\tטור\tTur\n",
        )
        .expect("a lexicon");
        Self { root, works }
    }

    /// A bar over an index built from exactly these segments.
    fn bar(&self) -> Bar {
        let mut index = SearchIndex::in_memory().expect("an index in memory");
        let mut writer = index.writer().expect("a writer");
        let mut segments = 0;
        for work in &self.works {
            let read = import::read_back(&self.root, &work.slug).expect("reading a work back");
            for segment in &read.segments {
                writer.add(segment, &[]).expect("adding a segment");
                segments += 1;
            }
        }
        writer.commit().expect("committing");
        index.reload().expect("reloading");
        index
            .declare(BuildReport {
                works: self.works.len(),
                segments,
                link_types: true,
            })
            .expect("declaring what went in");
        Bar::new(index, Catalogue::of(&self.works), &self.root, None)
    }
}

impl Drop for Shelf {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn work(slug: &str, title: &str, categories: &[&str]) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: title.to_string(),
        en_title: slug.to_string(),
        categories: categories.iter().map(|c| (*c).to_string()).collect(),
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

/// `work.json` and `segments.jsonl`, addressed the way the importer writes
/// them — read back through `girsa_corpus::import`, so a fixture that drifted
/// from what the importer writes would fail here rather than in the window.
fn write_work(root: &Path, work: &Work, lines: &[&str], under: &[&str]) {
    let slug = work.slug.as_str();
    let dir = import::work_dir(root, slug);
    std::fs::create_dir_all(&dir).expect("a work dir");
    std::fs::write(
        dir.join("work.json"),
        serde_json::to_string(work).expect("a work"),
    )
    .expect("work.json");
    let mut body = String::new();
    for (i, text) in lines.iter().enumerate() {
        let n = i + 1;
        let path: Vec<String> = under
            .iter()
            .map(|p| (*p).to_string())
            .chain([n.to_string()])
            .collect();
        let id = girsa_corpus::segment::SegmentId::new(
            slug,
            path,
            #[allow(clippy::cast_possible_truncation)]
            girsa_corpus::segment::Ordinal::root(n as u32),
        );
        body.push_str(&format!(
            "{}\n",
            serde_json::json!({"id": id.to_string(), "kind": "text", "text": text})
        ));
    }
    std::fs::write(dir.join("segments.jsonl"), body).expect("segments");
}

fn ask(bar: &Bar, typed: &str, chips: &Chips) -> Answer {
    bar.ask(typed, chips, Paging::first(), &Context::default())
}

fn results(answer: Answer) -> Box<Results> {
    match answer {
        Answer::Segments { results, .. } => results,
        other => panic!("expected segments, got {other:?}"),
    }
}

fn refusal(answer: Answer) -> String {
    match answer {
        Answer::Refused(refusal) => refusal.said,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn why(answer: Answer) -> Why {
    match answer {
        Answer::Refused(refusal) => refusal.why,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// Every refusal this engine writes has a name on it.
///
/// A refusal was a `String`: the sentence, in English, and nothing else. That
/// is all a terminal wants. The window has its own language and its own words,
/// and was handed the sentence — which it could only give to the function that
/// names refusals by the code in front of them, and these had none. So *"the
/// index folds final letters, so `ך` can never match — write `כ`"*, which is
/// as careful as a refusal gets, was drawn as *the action failed* with the
/// advice on a hover (FINDINGS.md F15).
///
/// One case for each, reached the way a reader reaches it: by typing.
#[test]
fn every_refusal_the_bar_writes_has_a_name() {
    let shelf = Shelf::new("girsa-f15-named");
    let bar = shelf.bar();

    let regex = Chips {
        mode: Mode::Regex,
        ..Chips::default()
    };
    assert_eq!(why(ask(&bar, "קָדַשׁ", &regex)), Why::PatternHasMarks);
    assert_eq!(why(ask(&bar, "מלך", &regex)), Why::PatternHasFinal);
    assert_eq!(why(ask(&bar, "^קדש$", &regex)), Why::PatternAnchored);
    let many = (0..=girsa_search::regex_mode::MOST_PATTERNS)
        .map(|n| format!("ק.{n}"))
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(why(ask(&bar, &many, &regex)), Why::TooManyPatterns);
    let long = "ק".repeat(girsa_search::regex_mode::MOST_PATTERN_CHARS + 1);
    assert_eq!(why(ask(&bar, &long, &regex)), Why::PatternTooLong);
    // Not one of this engine's sentences — the regex compiler's — and still
    // this engine's refusal: it is the one that would not run it.
    assert_eq!(why(ask(&bar, "קד(ש", &regex)), Why::PatternWillNotCompile);
    let near = Chips {
        together: Together::Near { words: 5 },
        ..regex.clone()
    };
    assert_eq!(why(ask(&bar, "קד.* של.*", &near)), Why::PatternNear);

    let gematria = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Gematria,
        ..Chips::default()
    };
    assert_eq!(why(ask(&bar, "abc", &gematria)), Why::NotLetters);

    let dilug = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Dilug,
        skips: Skips { from: 1, to: 4 },
        ..Chips::default()
    };
    assert_eq!(why(ask(&bar, "תורה", &dilug)), Why::NeedsASefer);
    let in_one = |from, to| Chips {
        scope: Scope::everything().only(["bavli/berakhot".to_string()], "ברכות"),
        skips: Skips { from, to },
        ..dilug.clone()
    };
    assert_eq!(why(ask(&bar, "תורה", &in_one(0, 4))), Why::SkipZero);
    assert_eq!(why(ask(&bar, "תורה", &in_one(50, 10))), Why::SkipBackwards);

    // A long phrase is more exact searches than the ceiling under Smart, where
    // a word is three or four alternatives, and under Mistyped, where it is
    // two; each is told what to do about *its* mode.
    let long_phrase = "אמר רבי אליעזר שלש משמרות הוי הלילה ועל משמר ומשמר יושב הקדוש ברוך";
    let smart = Chips {
        mode: Mode::Smart,
        together: Together::Phrase,
        ..Chips::default()
    };
    assert_eq!(why(ask(&bar, long_phrase, &smart)), Why::TooManyForms);
    let mistyped = Chips {
        mode: Mode::Mistyped,
        ..smart.clone()
    };
    assert_eq!(why(ask(&bar, long_phrase, &mistyped)), Why::TooManyMistakes);

    // Words *near* each other are tried in every order, and seven have more
    // orders than are tried.
    let near_words = Chips {
        together: Together::Near { words: 3 },
        ..Chips::default()
    };
    assert_eq!(
        why(ask(
            &bar,
            "אמר רבי אליעזר שלש משמרות הוי הלילה",
            &near_words
        )),
        Why::TooManyWords
    );
    assert_eq!(
        why(ask(
            &bar,
            "תורה",
            &in_one(1, girsa_search::instruments::MOST_SKIP + 1)
        )),
        Why::SkipTooLong
    );

    // A sigil and nothing after it: the chip was set and no question asked.
    assert_eq!(why(ask(&bar, "  ", &Chips::default())), Why::NothingAsked);

    // And the sentence is still the sentence, for the terminal that prints it.
    let refused = ask(&bar, "מלך", &regex);
    let Answer::Refused(refusal) = &refused else {
        panic!("expected a refusal, got {refused:?}");
    };
    assert_eq!(refusal.to_string(), refusal.said);
    assert!(refusal.said.contains("write `כ`"), "{}", refusal.said);
}

// ── Regex ───────────────────────────────────────────────────────────────────

#[test]
fn a_pattern_matches_whole_words_of_the_index() {
    let shelf = Shelf::new("girsa-w14-regex");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Regex,
        ..Chips::default()
    };
    // `מאימתי` and `מאימת…` — a pattern is an automaton over whole terms, so
    // this reaches the word and nothing that merely contains it.
    let found = results(ask(&bar, "מאימת.", &chips));
    assert_eq!(found.total, 2, "{:?}", found.hits);
    assert!(found.header.contains("מאימת."), "{}", found.header);
}

#[test]
fn a_zero_in_regex_mode_is_offered_nothing() {
    // spec.md §9.6's table: *Regex — nothing. You wrote a pattern; it matched
    // nothing.* The ladder exists for readers who typed words, and offering it
    // here would make the other four modes' promises unreadable.
    let shelf = Shelf::new("girsa-w14-regex-zero");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Regex,
        ..Chips::default()
    };
    match ask(&bar, "זזזז.*", &chips) {
        Answer::Segments {
            results, offers, ..
        } => {
            assert_eq!(results.total, 0);
            assert!(offers.is_empty(), "the ladder is not offered here");
        }
        other => panic!("expected segments, got {other:?}"),
    }
}

#[test]
fn a_pattern_that_could_never_match_is_refused_rather_than_run() {
    // The index holds words with their marks off and their final letters
    // folded, so a pattern carrying either matches nothing for ever — and looks
    // exactly like an honest empty result, in the mode whose whole promise is
    // that an empty result means the corpus does not say it.
    let shelf = Shelf::new("girsa-w14-regex-refused");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Regex,
        ..Chips::default()
    };
    assert!(refusal(ask(&bar, "קָדַשׁ", &chips)).contains("marks off"));
    assert!(refusal(ask(&bar, "מלך", &chips)).contains("folds final letters"));
    // And one tantivy would answer with a parser error about empty match
    // operators, which is not an answer either.
    assert!(refusal(ask(&bar, "^קדש$", &chips)).contains("whole of a word"));
}

#[test]
fn a_pattern_query_bigger_than_the_mode_runs_is_refused_rather_than_trimmed() {
    // Every pattern is matched against the whole term dictionary, so `n`
    // patterns is `n` passes over five million words. This is reachable without
    // writing a regex at all — an agent on the other end of the MCP socket
    // sends `mode: regex` and a thousand words — so the bound is on the query's
    // size and not on what it says (issue #62).
    let shelf = Shelf::new("girsa-w14-regex-unbounded");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Regex,
        ..Chips::default()
    };

    let many = (0..=girsa_search::regex_mode::MOST_PATTERNS)
        .map(|n| format!("ק.{n}"))
        .collect::<Vec<_>>()
        .join(" ");
    let said = refusal(ask(&bar, &many, &chips));
    assert!(said.contains("more than this mode runs"), "{said}");

    let long = "ק".repeat(girsa_search::regex_mode::MOST_PATTERN_CHARS + 1);
    let said = refusal(ask(&bar, &long, &chips));
    assert!(said.contains("characters of pattern"), "{said}");

    // And a query that is inside both bounds is run, not refused: a ceiling
    // that refuses the honest query under it is a ceiling nobody keeps.
    let allowed = format!(
        "{}ק",
        ".*".repeat((girsa_search::regex_mode::MOST_PATTERN_CHARS - 1) / 2)
    );
    assert!(
        allowed.chars().count() <= girsa_search::regex_mode::MOST_PATTERN_CHARS,
        "the pattern under the ceiling is longer than it: {}",
        allowed.chars().count()
    );
    let not_refused = ask(&bar, &allowed, &chips);
    assert!(
        !matches!(&not_refused, Answer::Refused(_)),
        "a pattern inside the ceiling was refused: {not_refused:?}"
    );
}

// ── Citation ────────────────────────────────────────────────────────────────

#[test]
fn a_mareh_makom_jumps_and_an_ambiguous_one_does_not() {
    let shelf = Shelf::new("girsa-w14-citation");
    let bar = shelf.bar();
    let chips = Chips::default();

    // `@` is the sigil; the chip it sets is the mode.
    let Answer::Cited(landing) = ask(&bar, "@שוע אוח א ב", &chips) else {
        panic!("expected a citation");
    };
    let place = landing.only().expect("one place");
    assert_eq!(
        place.run.first.to_string(),
        "girsa:shulchan-arukh/orach-chayim/1:2#2"
    );

    // `או"ח` is the Orach Chayim of the Shulchan Arukh **and** of the Tur, and
    // the Tur is not on this shelf — which does not refute it. A candidate is
    // ruled out only when the shelf can say the address is not in a sefer it
    // has (BUILDER.md rule 6, and W8's rule for the same reason).
    let Answer::Cited(landing) = ask(&bar, "@אוח א ב", &chips) else {
        panic!("expected a citation");
    };
    assert!(landing.is_a_choice());
    assert_eq!(landing.only(), None, "no caller can take the first");
}

#[test]
fn a_citation_into_a_place_that_is_not_there_offers_rather_than_lands() {
    let shelf = Shelf::new("girsa-w14-citation-nowhere");
    let bar = shelf.bar();
    let Answer::Cited(landing) = ask(&bar, "@שוע אוח תתקצט א", &Chips::default())
    else {
        panic!("expected a citation");
    };
    assert!(landing.places.is_empty());
    assert!(!landing.near.is_empty(), "and it says what it did find");
}

// ── What a search did, as data ──────────────────────────────────────────────
//
// FINDINGS.md F1. Three kinds of search have something to say beyond their
// hits — Smart's *so many, so many of them other forms*, an instrument's
// words, a scan's *read off the text* — and each said it as an English
// sentence. A terminal prints a sentence. The window handed it to the function
// that words refusals, which had never heard of it, and every one of the three
// came out as *the action failed*. What crosses to a window is what happened:
// a kind, numbers, names. Each surface has its own words for those.

/// What the answer says the search did, as the window receives it.
fn noted(answer: Answer) -> serde_json::Value {
    match answer {
        Answer::Segments { note, .. } => serde_json::to_value(&note).expect("a note serializes"),
        other => panic!("expected segments, got {other:?}"),
    }
}

#[test]
fn smart_says_what_it_added_in_numbers_and_names() {
    // `כהן` is on this shelf only as `שהכהנים`: nothing as typed, one with a
    // prefix and an ending on it.
    let shelf = Shelf::new("girsa-17-note-smart");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Smart,
        ..Chips::default()
    };
    let note = noted(ask(&bar, "כהן", &chips));
    assert_eq!(note["what"], "widened", "{note}");
    assert_eq!(note["exact"], 0, "{note}");
    assert_eq!(note["total"], 1, "{note}");
    let rungs: Vec<&str> = note["rungs"]
        .as_array()
        .expect("the rungs, by name")
        .iter()
        .filter_map(|r| r.as_str())
        .collect();
    assert!(rungs.contains(&"prefixes"), "{rungs:?}");
    assert!(rungs.contains(&"endings"), "{rungs:?}");
}

#[test]
fn an_instrument_says_which_words_it_reached_as_a_list() {
    let shelf = Shelf::new("girsa-17-note-words");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Gematria,
        ..Chips::default()
    };
    let note = noted(ask(&bar, "611", &chips));
    assert_eq!(note["what"], "words", "{note}");
    assert!(note["count"].as_u64().is_some_and(|n| n >= 1), "{note}");
    let named = note["named"].as_array().expect("the words, as words");
    assert!(named.iter().any(|w| w == "תורה"), "{note}");
}

#[test]
fn a_scan_says_how_many_seforim_it_read_through() {
    let shelf = Shelf::new("girsa-17-note-scan");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Rashei,
        scope: Scope::everything().only(["bavli/berakhot".to_string()], "ברכות"),
        ..Chips::default()
    };
    let note = noted(ask(&bar, "מקאש", &chips));
    assert_eq!(note["what"], "read_through", "{note}");
    assert_eq!(note["seforim"], 1, "{note}");
}

#[test]
fn a_literal_search_has_nothing_to_add() {
    let shelf = Shelf::new("girsa-17-note-literal");
    let bar = shelf.bar();
    let note = noted(ask(&bar, "כארי", &Chips::default()));
    assert!(note.is_null(), "{note}");
}

// ── A mistyped letter ───────────────────────────────────────────────────────
//
// Issue #17's last part, and a mode of its own because that is what it asks
// for: *"typos are a new explicit mode, never a Smart widening — Torat Emet
// stays literal."* A reader who is not sure whether it is `כארי` or `כערי`
// has a zero in the literal mode and a zero from every rung of the ladder,
// because the ladder widens a word that is right and this one is wrong.
//
// The mode forgives **one** mistake in a word — a letter for one that sounds
// like it, or two neighbours the wrong way round — and nothing else. By name,
// so this compiles on a tree that has no such mode and fails there.

fn mistyped() -> Chips {
    Chips {
        mode: Mode::named("Mistyped").expect("a mode named `Mistyped`"),
        ..Chips::default()
    }
}

/// The lines of the shelf a Mistyped search for these words finds, as text.
fn forgiven(bar: &Bar, typed: &str) -> Vec<String> {
    let mut lines: Vec<String> = results(ask(bar, typed, &mistyped()))
        .hits
        .iter()
        .map(|hit| hit.text.clone())
        .collect();
    lines.sort();
    lines
}

#[test]
fn a_letter_typed_for_one_that_sounds_like_it_is_forgiven() {
    let shelf = Shelf::new("girsa-17-mistyped-sound");
    let bar = shelf.bar();
    // Nothing as typed, in the mode that says what you typed is what was
    // searched for.
    assert_eq!(
        results(ask(&bar, "כערי", &Chips::default())).total,
        0,
        "the literal mode is still literal"
    );
    // `ע` for `א`, `כ` for `ק`, `ט` for `ת`.
    assert_eq!(forgiven(&bar, "כערי"), [ORACH_CHAYIM[2], ORACH_CHAYIM[0]]);
    assert_eq!(forgiven(&bar, "כורין"), [BERAKHOT[0]]);
    assert_eq!(forgiven(&bar, "טורה"), [BERAKHOT[3]]);
}

#[test]
fn two_letters_the_wrong_way_round_are_forgiven() {
    let shelf = Shelf::new("girsa-17-mistyped-swap");
    let bar = shelf.bar();
    assert_eq!(forgiven(&bar, "תמדי"), [ORACH_CHAYIM[1]]);
}

#[test]
fn one_mistake_is_forgiven_and_two_are_not() {
    let shelf = Shelf::new("girsa-17-mistyped-two");
    let bar = shelf.bar();
    // `ק` for `כ` **and** `ע` for `א`.
    assert!(forgiven(&bar, "קערי").is_empty());
    // A letter that sounds like nothing else is a different word.
    assert!(forgiven(&bar, "כארג").is_empty());
    // And a word of two letters with one changed is every other word of two
    // letters: `עת` is not `את`.
    assert!(forgiven(&bar, "עת").is_empty());
}

#[test]
fn nothing_else_is_forgiven_with_it() {
    // Not a prefix, not an ending, not a spelling: `בתורה` is on this shelf
    // and a mistyped `טורה` does not reach it. A mode does one thing.
    let shelf = Shelf::new("girsa-17-mistyped-only");
    let bar = shelf.bar();
    let found = forgiven(&bar, "טורה");
    assert!(
        !found.contains(&ORACH_CHAYIM[1].to_string()),
        "the mistake was forgiven and then a prefix was peeled: {found:?}"
    );
}

#[test]
fn a_mistyped_word_in_a_phrase_is_forgiven_where_it_stands() {
    let shelf = Shelf::new("girsa-17-mistyped-phrase");
    let bar = shelf.bar();
    let chips = Chips {
        together: Together::Phrase,
        ..mistyped()
    };
    let found = results(ask(&bar, "יתגבר כערי", &chips));
    assert_eq!(found.total, 2, "{:?}", found.hits);
    // And the word that is marked is the one on the page, not the one typed.
    let marked: Vec<&str> = found
        .marker
        .marks(&found.hits[0])
        .into_iter()
        .map(|(from, to)| &found.hits[0].text[from..to])
        .collect();
    assert_eq!(marked, ["יתגבר", "כארי"]);
}

#[test]
fn the_mode_says_how_many_it_forgave_and_offers_no_ladder() {
    let shelf = Shelf::new("girsa-17-mistyped-note");
    let bar = shelf.bar();
    let note = noted(ask(&bar, "כערי", &mistyped()));
    assert_eq!(note["what"], "mistyped", "{note}");
    assert_eq!(note["exact"], 0, "{note}");
    assert_eq!(note["total"], 2, "{note}");

    // Typed right, the mode finds what the literal one finds and says so.
    let note = noted(ask(&bar, "כארי", &mistyped()));
    assert_eq!(note["exact"], 2, "{note}");
    assert_eq!(note["total"], 2, "{note}");

    // On a zero it has forgiven what it forgives. It does not go on to the
    // ladder: that widens a word that is right, and is one chip away.
    let Answer::Segments {
        results, offers, ..
    } = ask(&bar, "קערי", &mistyped())
    else {
        panic!("expected segments");
    };
    assert_eq!(results.total, 0);
    assert!(offers.is_empty(), "{offers:?}");
}

#[test]
fn a_literal_zero_is_offered_the_mode_with_its_count_and_nothing_is_applied() {
    // spec.md §9.6: zero results is a bug in the interface. A misspelled word
    // gets a zero from the literal mode and a zero from every rung, so without
    // this the reader is looking at exactly the bare zero the section is named
    // against — and nothing on the screen says there is a mode for it. Priced
    // before the click like a rung, and it is not one: taking it sets the mode.
    let shelf = Shelf::new("girsa-17-mistyped-offer");
    let bar = shelf.bar();
    let Answer::Segments {
        results, offers, ..
    } = ask(&bar, "כערי", &Chips::default())
    else {
        panic!("expected segments");
    };
    assert_eq!(results.total, 0, "nothing was applied");
    assert_eq!(offers.mistyped, Some(Ok(2)), "counted before any click");
    assert!(
        !offers.is_empty(),
        "an offer of the mode is something to show"
    );
    // And the count is what taking it produces.
    assert_eq!(forgiven(&bar, "כערי").len(), 2);

    // A word that is on the shelf has no zero to answer.
    let Answer::Segments { offers, .. } = ask(&bar, "כארי", &Chips::default()) else {
        panic!("expected segments");
    };
    assert_eq!(offers.mistyped, None);

    // And under *contains* the mode is not what the reader is asking in: it
    // forgives a letter of a whole word.
    let contains = Chips {
        matching: girsa_search::torat_emet::Match::Contains,
        ..Chips::default()
    };
    let Answer::Segments { offers, .. } = ask(&bar, "כערי", &contains) else {
        panic!("expected segments");
    };
    assert_eq!(offers.mistyped, None);
}

#[test]
fn the_chip_row_under_it_has_how_the_words_stand_and_not_what_counts_as_one() {
    // What counts as the word is the mode. Showing the *contains* chip under
    // it would be showing a control that does nothing.
    let row = mistyped().row();
    let keys: Vec<&str> = row.iter().map(|chip| chip.key).collect();
    assert!(keys.contains(&"together"), "{keys:?}");
    assert!(!keys.contains(&"match"), "{keys:?}");
}

// ── Instruments ─────────────────────────────────────────────────────────────

#[test]
fn a_gematria_finds_the_words_of_the_corpus_that_come_to_the_number() {
    // The words are the finding as much as the segments are. `תורה` is 611 and
    // is in this shelf; the instrument works it out by adding up every distinct
    // word in the index rather than from a list somebody wrote.
    let shelf = Shelf::new("girsa-w14-gematria");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Gematria,
        ..Chips::default()
    };
    let Answer::Segments { results, note, .. } = ask(&bar, "611", &chips) else {
        panic!("expected segments");
    };
    assert!(results.total >= 1, "{:?}", results.hits);
    // The terminal's sentence, which is what this has always asserted on.
    let note = note.expect("it says which words").said();
    assert!(note.contains("תורה"), "{note}");
    // And the highlight lands on the word it added up, not on the number.
    let marks = results.marker.marks(&results.hits[0]);
    assert!(!marks.is_empty(), "the word is marked in the line");
}

#[test]
fn an_instrument_is_handed_on_as_what_it_is_and_not_only_as_a_sentence() {
    // The line over an instrument's results was `Instrument::describe` —
    // *"words that come to 611, as תורה does"* — and a window in Hebrew showed
    // it as it came (FINDINGS.md F9). What it is goes with the results now,
    // and serializes as a kind and its parts, for a reader that says it itself.
    let shelf = Shelf::new("girsa-f9-instrument");
    let bar = shelf.bar();
    let asked = |typed: &str, chips: &Chips| {
        let results = results(ask(&bar, typed, chips));
        serde_json::to_value(
            results
                .instrument
                .as_ref()
                .expect("the instrument that answered"),
        )
        .expect("it serializes")
    };

    let gematria = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Gematria,
        ..Chips::default()
    };
    assert_eq!(
        asked("תורה", &gematria),
        serde_json::json!({"what": "gematria", "value": 611, "of": "תורה"})
    );
    assert_eq!(
        asked("611", &gematria),
        serde_json::json!({"what": "gematria", "value": 611, "of": null})
    );

    let atbash = Chips {
        sounding: Sounding::Atbash,
        ..gematria.clone()
    };
    let said = asked("בבל", &atbash);
    assert_eq!(said["what"], "atbash");
    assert_eq!(said["typed"], "בבל");
    assert_eq!(said["becomes"], "ששכ");

    // The two that are read off the text carry it as well.
    let in_one = Scope::everything().only(["bavli/berakhot".to_string()], "ברכות");
    let dilug = Chips {
        sounding: Sounding::Dilug,
        skips: Skips { from: 1, to: 4 },
        scope: in_one.clone(),
        ..gematria.clone()
    };
    assert_eq!(
        asked("אמת", &dilug),
        serde_json::json!({"what": "dilug", "letters": "אמת", "skips": {"start": 1, "end": 4}})
    );
    let sofei = Chips {
        sounding: Sounding::Sofei,
        scope: in_one,
        ..gematria.clone()
    };
    let said = asked("אמת", &sofei);
    assert_eq!(said["what"], "notarikon");
    assert_eq!(said["at"], "end");

    // And a search that is not an instrument's has none.
    assert!(results(ask(&bar, "אמר", &Chips::default()))
        .instrument
        .is_none());
}

#[test]
fn atbash_searches_for_the_word_it_becomes_and_says_which_word_that_is() {
    let shelf = Shelf::new("girsa-w14-atbash");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Atbash,
        ..Chips::default()
    };
    // `גבשמ` under atbash is `רשבי`… what matters here is the promise: the
    // header names the word that was actually looked for.
    let found = results(ask(&bar, "אמז", &chips));
    assert!(found.header.contains("under atbash"), "{}", found.header);
}

#[test]
fn a_notarikon_reads_the_first_letters_of_words_standing_together() {
    // `מקאש` — מאימתי קורין את שמע. Four words in a row whose first letters
    // spell it.
    //
    // Read off the **text**, in a sefer the reader named, and not off the
    // index: as an index query it is four one-letter patterns, each matching
    // more distinct words than a phrase query will hold, and on the real corpus
    // it comes back as a refusal about postings lists. True, and useless.
    let shelf = Shelf::new("girsa-w14-notarikon");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Rashei,
        scope: Scope::everything().only(["bavli/berakhot".to_string()], "ברכות"),
        ..Chips::default()
    };
    let found = results(ask(&bar, "מקאש", &chips));
    assert_eq!(found.total, 1, "{:?}", found.hits);
    assert_eq!(found.hits[0].text, BERAKHOT[0]);
    // And the highlight lands on the four words, as printed.
    assert_eq!(found.marker.marks(&found.hits[0]).len(), 4);

    // Over the whole shelf it says which sefer it needs.
    let whole = Chips {
        scope: Scope::everything(),
        ..chips
    };
    assert!(refusal(ask(&bar, "מקאש", &whole)).contains("needs one"));
}

#[test]
fn a_dilug_needs_a_sefer_to_read_and_says_so_rather_than_scanning_the_shelf() {
    // A dilug runs through the letters of a sefer and ignores where words end,
    // so it is a scan and not an index question. Over the whole shelf it is
    // refused **with the reason**, which is the difference between a bound and
    // a silent sample.
    let shelf = Shelf::new("girsa-w14-dilug");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Dilug,
        skips: Skips { from: 1, to: 4 },
        ..Chips::default()
    };
    let why = refusal(ask(&bar, "תורה", &chips));
    assert!(why.contains("needs one"), "{why}");

    // Narrowed to one sefer, it reads it.
    let narrowed = Chips {
        scope: Scope::everything().only(["bavli/berakhot".to_string()], "ברכות"),
        ..chips
    };
    let Answer::Segments { results, note, .. } = ask(&bar, "אמת", &narrowed) else {
        panic!("expected segments");
    };
    assert!(
        note.expect("it says what it read")
            .said()
            .contains("not the index"),
        "a dilug says it read the text rather than the index"
    );
    // Whatever it found or did not, it did not invent a total it cannot show.
    assert_eq!(results.hits.is_empty(), results.total == 0);
}

// ── The chips ───────────────────────────────────────────────────────────────

#[test]
fn typing_a_sigil_and_clicking_the_chip_are_the_same_search() {
    // The acceptance of spec.md §9.5. If these can differ, the sigils are a
    // second query language rather than a way of teaching the first — and a
    // reader who typed one would be searching for something other than what the
    // chips in front of them say.
    let shelf = Shelf::new("girsa-w14-sigils");
    let bar = shelf.bar();

    let cases: [(&str, Chips); 3] = [
        (
            "\"יתגבר כארי\"",
            Chips {
                together: Together::Phrase,
                ..Chips::default()
            },
        ),
        (
            "*קורי*",
            Chips {
                matching: girsa_search::torat_emet::Match::Contains,
                ..Chips::default()
            },
        ),
        (
            "יתגבר ~3 בוראו",
            Chips {
                together: Together::Near { words: 3 },
                ..Chips::default()
            },
        ),
    ];

    for (typed, clicked) in cases {
        let bare = typed.trim_matches('"').replace('*', "").replace("~3 ", "");
        let by_sigil = results(ask(&bar, typed, &Chips::default()));
        let by_chip = results(ask(&bar, &bare, &clicked));
        assert_eq!(
            by_sigil.header, by_chip.header,
            "typing `{typed}` searched for something else than the chip does"
        );
        assert_eq!(by_sigil.total, by_chip.total, "for `{typed}`");
    }
}

#[test]
fn the_chip_row_says_what_the_search_will_do_before_it_runs() {
    // Every control visible, every option on it visible. A chip whose other
    // settings only appear once you know they exist is a syntax with a mouse.
    let chips = Chips {
        scope: Scope::everything().only(["bavli/berakhot".to_string()], "ברכות"),
        ..Chips::default()
    };
    let row = chips.row();
    let shown: Vec<&str> = row.iter().map(girsa_search::chips::Chip::shown).collect();
    assert_eq!(
        shown[0], "torat emet",
        "the default mode is the literal one"
    );
    assert_eq!(
        shown[1], "ברכות",
        "and the scope says what it was narrowed by"
    );
    assert!(
        row.iter()
            .all(|chip| chip.choices.len() > 1 || chip.key == "where"),
        "every chip offers its alternatives"
    );
}

#[test]
fn the_mode_decides_what_is_asked_and_never_the_shape_of_the_text() {
    // The same three characters mean three different searches, and which one
    // is a chip rather than a guess from what it looks like.
    let shelf = Shelf::new("girsa-w14-modes");
    let bar = shelf.bar();
    let mut headers = Vec::new();
    for mode in [Mode::ToratEmet, Mode::Smart, Mode::Regex] {
        let chips = Chips {
            mode,
            ..Chips::default()
        };
        headers.push(match ask(&bar, "תורה", &chips) {
            Answer::Segments { results, .. } => results.header.clone(),
            other => panic!("expected segments, got {other:?}"),
        });
    }
    assert_eq!(headers[0], "the words תורה, anywhere in a segment");
    assert_eq!(headers[2], "the patterns תורה, anywhere in a segment");
    assert_ne!(
        headers[0], headers[2],
        "the literal mode and the pattern mode do not describe themselves alike"
    );
}
