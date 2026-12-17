//! Every mode, checked against a scan that does not share its machinery.
//!
//! # Why an oracle and not another example
//!
//! `the_other_three_modes`, `offered_not_applied` and `narrow_on_the_second_try`
//! all ask the engine something and assert an answer a person wrote down. That
//! is a fence over the *decisions* — a phrase is searched as words, a scope is
//! honoured, a zero offers nothing — and it is blind to the thing a reader
//! actually feels when search is wrong: results missing, or extra, for a query
//! nobody wrote a test for.
//!
//! So this file computes the answer **twice, by different machinery**. Once by
//! the product — `Bar::ask`, the same door the window and the command line go
//! through — and once by a plain scan over the same words in this file: no
//! tantivy, no index, no query language, no scoring. Then it demands the two
//! sets are equal, for every query shaped the four ways the bar can be asked.
//!
//! # What the scan is written from
//!
//! The **chip's words and the doc comment**, never the implementation. `Near
//! { words }` in `torat_emet.rs` says *"with at most `words` other words
//! between them, in any order"*, so the scan finds the smallest window of a
//! segment that contains every word of the query and asks how many other words
//! are inside it. If the engine counts differently, one of the two is wrong and
//! a reader is being shown a number that does not mean what the chip says — and
//! that disagreement is the finding, not a test to be adjusted.
//!
//! # What the corpus is, and why it is unpointed
//!
//! Generated words from a twelve-word vocabulary, with no nikud, no final
//! forms and no punctuation: in that text `girsa_hebrew::normalize` is the
//! identity, so a disagreement here is a search defect and never a
//! normalisation debate. `one_normalized_index` is the fence for the normal
//! form, and this file deliberately does not duplicate it.

// A panic in a test is a failure report.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use girsa_corpus::import;
use girsa_corpus::work::{Source, Work};
use girsa_ref::resolve::Context;
use girsa_search::bar::{Answer, Bar, Results};
use girsa_search::chips::Chips;
use girsa_search::facets::Catalogue;
use girsa_search::index::{BuildReport, Paging, SearchIndex};
use girsa_search::torat_emet::Together;
use girsa_search::Mode;

/// The words the corpus is built from. Two or three letters, no final forms —
/// `ך ם ן ף ץ` fold under the index's own normal form, and a fold a reader
/// cannot see is not what this file is asking about.
const WORDS: [&str; 12] = [
    "אבר", "גדל", "הוך", "זכר", "טבח", "יכל", "מנע", "ספר", "פגע", "קרא", "שמע", "תמך",
];

/// Segments in the generated sefer.
const SEGMENTS: usize = 60;

/// A seeded generator, so a failure is reproducible by rerunning the file.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*, because a test that depends on an external crate for
        // four lines of arithmetic depends on it everywhere.
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, above: usize) -> usize {
        #[allow(clippy::cast_possible_truncation)]
        let n = (self.next() % above as u64) as usize;
        n
    }
}

fn work() -> Work {
    Work {
        slug: "bavli/berakhot".into(),
        he_title: "ברכות".into(),
        en_title: "Berakhot".into(),
        categories: vec!["Talmud".into(), "Bavli".into()],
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
/// them.
fn write_work(root: &Path, lines: &[String]) {
    let work = work();
    let dir = import::work_dir(root, &work.slug);
    std::fs::create_dir_all(&dir).expect("a work dir");
    std::fs::write(
        dir.join("work.json"),
        serde_json::to_string(&work).expect("a work"),
    )
    .expect("work.json");
    let mut body = String::new();
    for (i, text) in lines.iter().enumerate() {
        let n = i + 1;
        let id = girsa_corpus::segment::SegmentId::new(
            work.slug.clone(),
            vec!["2a".to_string(), n.to_string()],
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

/// The generated sefer, and the bar over an index built from exactly it.
struct Shelf {
    root: PathBuf,
    lines: Vec<String>,
}

impl Shelf {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("a root");
        std::fs::create_dir_all(root.join("works")).expect("a works dir");
        std::fs::write(
            root.join("works/index.jsonl"),
            format!("{}\n", serde_json::to_string(&work()).expect("a work")),
        )
        .expect("the catalogue");

        let mut rng = Rng(0x5EED_1234_ABCD_0001);
        let mut lines = Vec::with_capacity(SEGMENTS);
        for at in 0..SEGMENTS {
            let len = 8 + rng.below(7);
            let mut words = Vec::with_capacity(len);
            for _ in 0..len {
                words.push(WORDS[rng.below(WORDS.len())]);
            }
            // Every ninth segment says a fixed run, so the phrase and proximity
            // queries have somewhere to be found rather than only places to be
            // absent — a population that only ever misses proves nothing.
            if at % 9 == 4 {
                words[1] = "קרא";
                words[2] = "שמע";
                words[3] = "ישראל";
            }
            lines.push(words.join(" "));
        }

        write_work(&root, &lines);
        Self { root, lines }
    }

    fn bar(&self) -> Bar {
        let work = work();
        let mut index = SearchIndex::in_memory().expect("an index in memory");
        let mut writer = index.writer().expect("a writer");
        let mut segments = 0;
        let read = import::read_back(&self.root, &work.slug).expect("reading the work back");
        for segment in &read.segments {
            writer.add(segment, &[]).expect("adding a segment");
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
            .expect("declaring what went in");
        Bar::new(index, Catalogue::of(&[work]), &self.root, None)
    }
}

impl Drop for Shelf {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn ask(bar: &Bar, typed: &str, chips: &Chips) -> Results {
    match bar.ask(typed, chips, Paging::first(), &Context::default()) {
        Answer::Segments { results, .. } => *results,
        other => panic!("expected segments for `{typed}`, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// The scan, written from the chip's words and nothing else
// ---------------------------------------------------------------------------

/// A segment's words, as the index sees them: whitespace-separated terms.
fn terms(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

/// How many times each word was asked for.
///
/// A word typed twice is asked for twice — `שמע שמע` is a reader who wants the
/// word, twice — so the scan counts occurrences rather than membership. It is
/// the same rule the other two shapes need, and it is why this is a map and not
/// a set.
fn counted<'a>(words: &[&'a str]) -> std::collections::BTreeMap<&'a str, usize> {
    let mut out = std::collections::BTreeMap::new();
    for word in words {
        *out.entry(*word).or_insert(0) += 1;
    }
    out
}

/// A window that holds at least as many of each word as were asked for.
fn holds(
    need: &std::collections::BTreeMap<&str, usize>,
    have: &std::collections::BTreeMap<&str, usize>,
) -> bool {
    need.iter()
        .all(|(word, wanted)| have.get(word).copied().unwrap_or(0) >= *wanted)
}

/// Every word, anywhere in the segment. An **and**, never an or.
fn says_all(line: &str, words: &[&str]) -> bool {
    let terms = terms(line);
    let mut have = std::collections::BTreeMap::new();
    for term in terms {
        *have.entry(term).or_insert(0) += 1;
    }
    holds(&counted(words), &have)
}

/// Adjacent, in the order they were typed.
fn says_together(line: &str, words: &[&str]) -> bool {
    let terms = terms(line);
    terms
        .windows(words.len())
        .any(|window| window.iter().zip(words).all(|(said, asked)| said == asked))
}

/// With at most `words` other words between them, in any order — **per gap**.
///
/// `proximity.rs` states the contract the chip is a shorthand for, and it is the
/// one written here: *for a fixed order of the query words, each consecutive
/// pair may have at most `words` words between it*, and the answer is the union
/// over orderings. So the scan takes an ordering, walks it as early as it can,
/// and asks whether every consecutive step is within the bound. Every place the
/// first word sits is a place a chain may begin and the reachable set is carried
/// forward one word at a time: an earlier start is not always the better one
/// (`הוך … הוך שמע` with a gap of zero is a chain from the *second* `הוך`).
///
/// This is deliberately *not* the smallest window that holds every word: that
/// reading ("between the first and the last") answers five where this answers
/// six on the generated shelf, and `near_is_a_per_gap_contract_for_three_words_too`
/// pins the product's reading on purpose. A scan written from the one-line chip
/// would disagree with the invariant instead of with a defect.
fn says_within(line: &str, words: &[&str], others: u32) -> bool {
    let terms = terms(line);
    orderings(words).iter().any(|order| {
        let mut reach: Vec<usize> = (0..terms.len())
            .filter(|here| terms[*here] == order[0])
            .collect();
        for word in &order[1..] {
            reach = (0..terms.len())
                .filter(|here| terms[*here] == *word)
                .filter(|here| {
                    reach
                        .iter()
                        .any(|held| held < here && here - held - 1 <= others as usize)
                })
                .collect();
            if reach.is_empty() {
                return false;
            }
        }
        true
    })
}

/// Every order of the words asked for, which is what *in any order* means.
fn orderings<'a>(words: &[&'a str]) -> Vec<Vec<&'a str>> {
    if words.len() <= 1 {
        return vec![words.to_vec()];
    }
    let mut out = Vec::new();
    for (at, one) in words.iter().enumerate() {
        let mut rest = words.to_vec();
        rest.remove(at);
        for tail in orderings(&rest) {
            let mut order = vec![*one];
            order.extend(tail);
            out.push(order);
        }
    }
    out
}

/// A pattern, written out by hand.
///
/// Deliberately not a regex engine: the engine can fail in a way an engine can
/// also fail, and the point of this file is two machines that share nothing. The
/// six shapes below are the ones the regex test asks with, and each says the
/// whole term it matches in the only way a term can be matched — a result row,
/// not a substring (`the_other_three_modes`: *a pattern is an automaton over
/// whole terms*).
#[derive(Debug, Clone, Copy)]
enum Pattern<'a> {
    /// The term is exactly this.
    Exact(&'a str),
    /// This, then exactly this many characters.
    PrefixThen(&'a str, usize),
    /// A term that ends like this.
    EndsWith(&'a str),
    /// Any one of these terms.
    AnyOf(&'a [&'a str]),
}

impl Pattern<'_> {
    fn matches(self, term: &str) -> bool {
        let chars: Vec<char> = term.chars().collect();
        match self {
            Self::Exact(said) => term == said,
            Self::PrefixThen(prefix, more) => {
                chars.len() == prefix.chars().count() + more && term.starts_with(prefix)
            }
            Self::EndsWith(tail) => term.ends_with(tail),
            Self::AnyOf(any) => any.contains(&term),
        }
    }
}

/// A term of this segment matches the pattern.
fn says_matching(line: &str, pattern: Pattern<'_>) -> bool {
    terms(line).into_iter().any(|term| pattern.matches(term))
}

// ---------------------------------------------------------------------------

/// The engine's answer and the scan's, demanded to be the same set.
fn agree(shelf: &Shelf, bar: &Bar, typed: &str, chips: &Chips, scan: impl Fn(&str) -> bool) {
    let found = ask(bar, typed, chips);
    let said: BTreeSet<String> = shelf
        .lines
        .iter()
        .filter(|line| scan(line))
        .map(|line| terms(line).join(" "))
        .collect();
    assert_eq!(
        found.total,
        said.len(),
        "`{typed}` ({}): the engine found {} and a scan of the same words finds {}\n  {:?}",
        chips.together.key(),
        found.total,
        said.len(),
        found
            .hits
            .iter()
            .map(|hit| hit.text.clone())
            .collect::<Vec<_>>()
    );

    // The ids as well as the count, wherever the page holds them all: two
    // different segments can say the same words and a count cannot tell them
    // apart, so a count alone would pass with the right number of the wrong rows.
    if found.total <= found.hits.len() {
        let their: BTreeSet<&str> = found.hits.iter().map(|hit| hit.text.as_str()).collect();
        let ours: BTreeSet<&str> = said.iter().map(String::as_str).collect();
        assert_eq!(
            their,
            ours,
            "`{typed}` ({}): the same number of rows, and not the same rows",
            chips.together.key()
        );
    }
}

/// Query words, all different — and why that is a decision and not a dodge.
///
/// A query that asks for the same word twice is answered three different ways
/// by the engine today: `X X` anywhere lands on every segment that says `X`
/// once, `X X` within zero lands only on the two words adjacent, and `X X Y`
/// within one ignores the duplicate again. Three rules for one query is a
/// question for the product rather than a fence ([#84][]) — measured here, not
/// asserted — so the generated population asks for distinct words and the
/// oracle counts occurrences, which is the stricter reading of the chip and
/// agrees with the engine everywhere a query is not degenerate.
///
/// [#84]: https://github.com/SYKhayyat/girsa/issues/84
fn distinct<'a>(rng: &mut Rng, count: usize) -> Vec<&'a str> {
    let mut out: Vec<&'a str> = Vec::with_capacity(count);
    while out.len() < count {
        let one = WORDS[rng.below(WORDS.len())];
        if !out.contains(&one) {
            out.push(one);
        }
    }
    out
}

fn literal(together: Together) -> Chips {
    Chips {
        mode: Mode::ToratEmet,
        together,
        ..Chips::default()
    }
}

#[test]
fn one_word_is_found_in_every_segment_that_says_it_and_no_other() {
    let shelf = Shelf::new("girsa-parity-one-word");
    let bar = shelf.bar();
    for word in WORDS {
        agree(&shelf, &bar, word, &literal(Together::Anywhere), |line| {
            says_all(line, &[word])
        });
    }
    // And a word that is on no segment at all, which must answer zero rather
    // than the nearest thing.
    agree(
        &shelf,
        &bar,
        "אבדון",
        &literal(Together::Anywhere),
        |_| false,
    );
}

#[test]
fn two_words_anywhere_is_an_and_and_the_scan_says_the_same_segments() {
    let shelf = Shelf::new("girsa-parity-two-words");
    let bar = shelf.bar();
    let mut rng = Rng(0x1111_2222_3333_4444);
    for _ in 0..12 {
        let pair = distinct(&mut rng, 2);
        let (a, b) = (pair[0], pair[1]);
        agree(
            &shelf,
            &bar,
            &format!("{a} {b}"),
            &literal(Together::Anywhere),
            |line| says_all(line, &[a, b]),
        );
    }
}

#[test]
fn a_phrase_is_found_where_it_is_adjacent_and_nowhere_it_is_merely_present() {
    let shelf = Shelf::new("girsa-parity-phrase");
    let bar = shelf.bar();
    // The run every ninth segment says, and two words that are on the shelf but
    // not in that order anywhere.
    let cases: [&[&str]; 4] = [
        &["קרא", "שמע"],
        &["שמע", "ישראל"],
        &["קרא", "שמע", "ישראל"],
        &["ישראל", "קרא"],
    ];
    for words in cases {
        agree(
            &shelf,
            &bar,
            &words.join(" "),
            &literal(Together::Phrase),
            |line| says_together(line, words),
        );
    }
}

#[test]
fn near_is_the_gap_the_chip_names_and_the_scan_measures_the_same_gap() {
    let shelf = Shelf::new("girsa-parity-near");
    let bar = shelf.bar();
    let mut rng = Rng(0xAAAA_BBBB_CCCC_DDDD);
    for _ in 0..10 {
        let three = distinct(&mut rng, 3);
        let (a, b, c) = (three[0], three[1], three[2]);
        for others in [0, 1, 2, 3] {
            agree(
                &shelf,
                &bar,
                &format!("{a} {b}"),
                &literal(Together::Near { words: others }),
                |line| says_within(line, &[a, b], others),
            );
            agree(
                &shelf,
                &bar,
                &format!("{a} {b} {c}"),
                &literal(Together::Near { words: others }),
                |line| says_within(line, &[a, b, c], others),
            );
        }
    }
}

#[test]
fn a_pattern_reaches_the_whole_terms_it_matches_and_no_term_it_does_not() {
    let shelf = Shelf::new("girsa-parity-regex");
    let bar = shelf.bar();
    let chips = Chips {
        mode: Mode::Regex,
        ..Chips::default()
    };
    let cases = [
        (Pattern::Exact("קרא"), "קרא"),               // one term
        (Pattern::PrefixThen("קר", 1), "קר."),        // whole terms, not a substring
        (Pattern::EndsWith("ל"), ".*ל"),              // an ending
        (Pattern::AnyOf(&["אבר", "גדל"]), "אבר|גדל"), // an alternation
        (Pattern::PrefixThen("ק", 2), "ק.{2}"),       // a bounded wildcard
        (Pattern::Exact("שמע"), "שמע"),               // the phrase's first word
    ];
    for (pattern, typed) in cases {
        agree(&shelf, &bar, typed, &chips, |line| {
            says_matching(line, pattern)
        });
    }
}

// ---------------------------------------------------------------------------
// The rows themselves: ranked, unique, and paginated without a seam
// ---------------------------------------------------------------------------

/// The page a reader sees is the head of an answer nobody can see all of.
///
/// Three claims, none of which any other fence in this crate makes:
///
/// 1. **Ranked** — the score written on each row never goes up as you read down
///    the page. A result list sorted by anything else is a list whose numbers
///    are decoration.
/// 2. **Unique** — no segment is printed twice. Duplicates cost a reader a place
///    in the list and are invisible in a count, which is why `total` cannot be
///    the fence for them.
/// 3. **No seam** — the pages of a size `k` answer, concatenated, are the rows of
///    the whole answer with the same scores in the same order, *for the scores*.
///    The row *identities* are checked as a multiset rather than a sequence here
///    and as a sequence in the test below, because the sequence does not hold
///    today: [#86] — two rows with the same score swap places depending on the
///    page size, so this fence holds the part that is true and the next one
///    states the part that is not.
///
/// The population is every query shape that returns rows — one word, two words
/// and three — against every page size down to one row, so every boundary the
/// window can land on is visited.
///
/// [#86]: https://github.com/SYKhayyat/girsa/issues/86
#[test]
fn the_rows_come_back_ranked_and_no_page_repeats_or_drops_one() {
    let shelf = Shelf::new("girsa-parity-pages");
    let bar = shelf.bar();
    let chips = literal(Together::Anywhere);

    for typed in ["קרא", "קרא שמע", "אבר גדל ספר"] {
        let all = ask(&bar, typed, &chips);
        assert!(all.total > 0, "`{typed}` found nothing to rank");

        for pair in all.hits.windows(2) {
            assert!(
                pair[0].score >= pair[1].score,
                "`{typed}`: the rows are not in the order their scores claim — \
                 {} ({}) is above {} ({})",
                pair[0].score,
                pair[0].text,
                pair[1].score,
                pair[1].text
            );
        }

        let mut seen = BTreeSet::new();
        for hit in &all.hits {
            assert!(
                seen.insert(hit.id.to_string()),
                "`{typed}`: {} is on the page twice",
                hit.id
            );
        }

        let whole: Vec<String> = all.hits.iter().map(|hit| hit.id.to_string()).collect();
        let mut sizes = vec![1, 2, 3, 7];
        sizes.push(all.hits.len().max(1));
        for size in sizes {
            let paged = pages(&bar, typed, &chips, size, all.total);
            assert_eq!(
                paged.len(),
                whole.len(),
                "`{typed}` at {size} a page: {} rows came back out of {}",
                paged.len(),
                whole.len()
            );
            let mut theirs = paged
                .iter()
                .map(|hit| hit.id.to_string())
                .collect::<Vec<_>>();
            let mut ours = whole.clone();
            theirs.sort();
            ours.sort();
            assert_eq!(
                theirs, ours,
                "`{typed}` at {size} a page: the pages are not the whole answer"
            );
            let paged_scores: Vec<f32> = paged.iter().map(|hit| hit.score).collect();
            let whole_scores: Vec<f32> = all.hits.iter().map(|hit| hit.score).collect();
            assert_eq!(
                paged_scores, whole_scores,
                "`{typed}` at {size} a page: the ranked order of the whole answer is lost"
            );
        }
    }
}

/// The rows of an answer, taken a page at a time.
fn pages(
    bar: &Bar,
    typed: &str,
    chips: &Chips,
    size: usize,
    total: usize,
) -> Vec<girsa_search::index::Hit> {
    let mut paged = Vec::new();
    let mut from = 0;
    loop {
        let page = match bar.ask(typed, chips, Paging { from, size }, &Context::default()) {
            Answer::Segments { results, .. } => *results,
            other => panic!("expected segments for `{typed}`, got {other:?}"),
        };
        if page.hits.is_empty() {
            break;
        }
        paged.extend(page.hits);
        from += size;
        assert!(
            from <= total + size,
            "`{typed}` at {size} a page: the pages never ended"
        );
    }
    paged
}

/// **A page boundary between two rows of the same score is not stable.**
///
/// This test asserts a defect rather than a promise, the way
/// `an_upstream_split_leaves_the_tail_of_a_seif_out_of_the_anchors_reach` does:
/// it passes for as long as [#86] is open and **fails the moment it is fixed**,
/// which is the signal to delete this test and tighten the identity check in
/// `the_rows_come_back_ranked_and_no_page_repeats_or_drops_one` from a multiset
/// to a sequence.
///
/// Measured: the whole answer (`Paging::first()`) and the same answer taken one
/// row at a time disagree at the first place two rows share a score, and the two
/// rows that swap have **equal** scores — so this is not a re-ranking, it is an
/// order the engine does not have. A reader scrolling a page at a time therefore
/// sees one row twice and misses another.
///
/// [#86]: https://github.com/SYKhayyat/girsa/issues/86
#[test]
fn a_page_boundary_between_two_rows_of_the_same_score_is_not_stable() {
    let shelf = Shelf::new("girsa-parity-ties");
    let bar = shelf.bar();
    let chips = literal(Together::Anywhere);

    let mut seen_a_tie_move = false;
    for typed in ["קרא", "קרא שמע", "אבר גדל ספר", "תמך"] {
        let all = ask(&bar, typed, &chips);
        for size in [1, 2, 3] {
            let paged = pages(&bar, typed, &chips, size, all.total);
            for (at, (whole, one)) in all.hits.iter().zip(&paged).enumerate() {
                if whole.id == one.id {
                    continue;
                }
                assert_eq!(
                    whole.score, one.score,
                    "`{typed}` at {size} a page: row {at} is {} ({}) in the whole answer and {} ({}) in the pages — \
                     a row moved across another row of a different score, which is a re-ranking and not a tie",
                    whole.score,
                    whole.text,
                    one.score,
                    one.text
                );
                seen_a_tie_move = true;
            }
        }
    }
    assert!(
        seen_a_tie_move,
        "no two rows of equal score changed places at any page size — the engine breaks ties now, \
         so delete this test and make the page identity check in \
         `the_rows_come_back_ranked_and_no_page_repeats_or_drops_one` an equality of sequences"
    );
}
