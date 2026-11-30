//! Full and lean spelling — every `ו` and `י` inside a word, at once (#17).
//!
//! `כהן` and `כוהן` are one word. Whether an edition writes the vowel letter
//! in is an editor's habit, and the corpus is inconsistent about it in exactly
//! the way that makes a search miss a line that is on the page.
//!
//! `girsa_hebrew` has had a rung for this from the start, and it moves **one
//! letter**: a `ו` or a `י` put in, or one taken out, each result a word of
//! its own. Two things followed. `דבר` reached `דיבר` and never `דיבור`, which
//! is two letters away. And a word of four letters became six or seven
//! alternatives, each one multiplying the exact searches a phrase costs, so
//! that four words under Smart came to 8⁴ and were refused
//! ([`crate::ladder::MOST_EXACT_QUERIES`]).
//!
//! # The rule
//!
//! Between the first letter and the last:
//!
//! > **any `ו` or `י` the word has may be left out, and where two letters
//! > meet one more may be written in.**
//!
//! That is one pattern, and one pattern is one alternative. It is still not a
//! reading of the word: without nikud there is no telling a vowel letter from a
//! consonant, so `מצוה` reaches `מצה`, as it did. What the rule will not do:
//!
//! - **Touch the first or the last letter.** A leading `ו` is *and* and belongs
//!   to the prefixes; a last `ו` or `י` is *his* or *my* and belongs to the
//!   endings. (`girsa_hebrew`'s ruling, kept.)
//! - **Turn one into the other.** `עיר` is not `עור`. Where a `י` is written
//!   it can be absent, or have a second letter beside it — `דוד`, `דויד` — but
//!   nothing is put in its place.
//! - **Make or take a word of two letters** ([`LEAST_LETTERS`], at both
//!   ends). `יום` without its `ו` is `ים`. The one-letter rung went there,
//!   and in a mode that applies it unasked that is every sea on the shelf
//!   under a search for a day. This is the one place the new rule is
//!   *narrower* than the old one.

use girsa_hebrew::is_hebrew_letter;

use crate::torat_emet::escape;

/// The two letters that stand in for vowels.
const VOWEL_LETTERS: [char; 2] = ['ו', 'י'];

/// Below this many letters a word has no spellings, and is not one.
pub const LEAST_LETTERS: usize = 3;

/// Above this many a typed word is a compound or a mistake.
const MOST_LETTERS: usize = 12;

/// A word as the rule sees it: the letters that stay, and what is written
/// between each one and the next.
#[derive(Debug, PartialEq, Eq)]
struct Frame {
    /// The first letter, the last, and every one between that is not `ו` or `י`.
    fixed: Vec<char>,
    /// `gaps[i]` is the vowel letters between `fixed[i]` and `fixed[i + 1]`.
    gaps: Vec<String>,
}

fn frame(word: &str) -> Option<Frame> {
    let letters: Vec<char> = word.chars().collect();
    if letters.len() < LEAST_LETTERS || !letters.iter().all(|c| is_hebrew_letter(*c)) {
        return None;
    }
    let last = letters.len() - 1;
    let mut fixed = Vec::new();
    let mut gaps: Vec<String> = Vec::new();
    let mut gap = String::new();
    for (i, letter) in letters.iter().enumerate() {
        if i != 0 && i != last && VOWEL_LETTERS.contains(letter) {
            gap.push(*letter);
            continue;
        }
        if i != 0 {
            gaps.push(std::mem::take(&mut gap));
        }
        fixed.push(*letter);
    }
    Some(Frame { fixed, gaps })
}

/// Whether this is a word the rule applies to at all.
#[must_use]
pub fn has_spellings(word: &str) -> bool {
    word.chars().count() <= MOST_LETTERS && frame(word).is_some()
}

/// Whether `short` can be made from `long` by leaving letters out.
fn is_within(short: &str, long: &str) -> bool {
    let mut wanted = short.chars().peekable();
    for c in long.chars() {
        if wanted.peek() == Some(&c) {
            wanted.next();
        }
    }
    wanted.peek().is_none()
}

/// Whether `found` may stand where the typed word has `typed` between two
/// letters: any of the typed ones left out, or one more written in.
fn fits(typed: &str, found: &str) -> bool {
    is_within(found, typed)
        || (found.chars().count() == typed.chars().count() + 1 && is_within(typed, found))
}

/// Everything [`fits`] allows for one gap, written out, the empty one aside.
fn fillers(typed: &str) -> Vec<String> {
    let letters: Vec<char> = typed.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut keep = |candidate: String| {
        if !candidate.is_empty() && !out.contains(&candidate) {
            out.push(candidate);
        }
    };
    // Any of them left out: every subset, in order.
    for mask in 0..(1u32 << letters.len()) {
        keep(
            letters
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, c)| *c)
                .collect(),
        );
    }
    // One more written in: either letter, at every place.
    for at in 0..=letters.len() {
        for extra in VOWEL_LETTERS {
            let mut candidate = letters.clone();
            candidate.insert(at, extra);
            keep(candidate.into_iter().collect());
        }
    }
    out
}

/// The pattern for every spelling of a typed word — the word itself among
/// them — or nothing, for a word the rule does not apply to.
#[must_use]
pub fn pattern(word: &str) -> Option<String> {
    if !has_spellings(word) {
        return None;
    }
    let frame = frame(word)?;
    // With only a first and a last letter fixed, an empty middle is a word of
    // two letters, and that is not a spelling of anything (`LEAST_LETTERS`).
    let may_be_empty = if frame.fixed.len() >= LEAST_LETTERS {
        "?"
    } else {
        ""
    };
    let mut out = String::new();
    for (i, letter) in frame.fixed.iter().enumerate() {
        out.push_str(&escape(&letter.to_string()));
        if let Some(gap) = frame.gaps.get(i) {
            let every: Vec<String> = fillers(gap).iter().map(|f| escape(f)).collect();
            out.push_str(&format!("(?:{}){may_be_empty}", every.join("|")));
        }
    }
    Some(out)
}

/// Whether `indexed` is a spelling of the typed `word` — the word itself
/// included.
///
/// The rule [`pattern`] encodes, in Rust: a highlight has to agree with the
/// search exactly, and a regex cannot be asked.
#[must_use]
pub fn respells(word: &str, indexed: &str) -> bool {
    if !has_spellings(word) {
        return false;
    }
    let (Some(typed), Some(found)) = (frame(word), frame(indexed)) else {
        return false;
    };
    typed.fixed == found.fixed
        && typed
            .gaps
            .iter()
            .zip(&found.gaps)
            .all(|(typed, found)| fits(typed, found))
}

/// Whether some run of letters inside `indexed` is a spelling of `word` —
/// what the rule means under *contains*.
#[must_use]
pub fn is_held(word: &str, indexed: &str) -> bool {
    let starts: Vec<usize> = indexed
        .char_indices()
        .map(|(at, _)| at)
        .chain([indexed.len()])
        .collect();
    starts.iter().enumerate().any(|(i, from)| {
        starts[i + 1..]
            .iter()
            .any(|to| respells(word, &indexed[*from..*to]))
    })
}

/// The typed word with every `ו` and `י` between its first letter and its last
/// taken out — what the rule means under *these letters, in order*, where a
/// letter written in is already allowed and only the ones typed are in the way.
///
/// Nothing, when there are none to take or too little would be left.
#[must_use]
pub fn leanest(word: &str) -> Option<String> {
    if !has_spellings(word) {
        return None;
    }
    let frame = frame(word)?;
    let lean: String = frame.fixed.iter().collect();
    (lean != word && frame.fixed.len() >= LEAST_LETTERS).then_some(lean)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn a_word_is_its_fixed_letters_and_what_is_between_them() {
        let seen = frame("קידושינ").unwrap();
        assert_eq!(seen.fixed, ['ק', 'ד', 'ש', 'נ']);
        assert_eq!(seen.gaps, ["י", "ו", "י"]);
        // The ends stay, whatever they are.
        let seen = frame("ויומו").unwrap();
        assert_eq!(seen.fixed, ['ו', 'מ', 'ו']);
        assert_eq!(seen.gaps, ["יו", ""]);
    }

    #[test]
    fn any_of_its_own_may_be_left_out_and_one_more_written_in() {
        assert!(respells("דבר", "דיבור"), "one more in each of two places");
        assert!(respells("דיבור", "דבר"), "both left out");
        assert!(respells("קידושינ", "קדשינ"));
        assert!(respells("דוד", "דויד"), "one beside one that is there");
        assert!(respells("דויד", "דוד"));
        assert!(respells("כונה", "כוונה"), "a doubled one");
        assert!(respells("כהנ", "כהנ"), "the word is a spelling of itself");
        // Two more in one place is not one more.
        assert!(!respells("כנה", "כוונה"));
    }

    #[test]
    fn one_is_never_turned_into_the_other() {
        assert!(!respells("עיר", "עור"));
        assert!(!respells("עור", "עיר"));
    }

    #[test]
    fn the_first_and_the_last_letter_are_not_touched() {
        assert!(!respells("אמר", "ואמר"), "a leading ו is a prefix");
        assert!(!respells("רבו", "רב"), "a last ו is an ending");
        assert!(!respells("דבר", "דברי"));
        assert!(!respells("דבר", "דבמ"), "another letter is another word");
    }

    #[test]
    fn a_word_of_two_letters_is_neither_end_of_it() {
        assert!(!respells("יומ", "ימ"));
        assert!(!respells("ימ", "יומ"));
        assert!(!has_spellings("ימ"));
        assert!(!has_spellings("שו\"ע"), "an abbreviation is not respelled");
        assert!(!has_spellings("abc"));
        assert!(pattern("ימ").is_none());
    }

    #[test]
    fn the_pattern_writes_out_exactly_what_the_rule_allows() {
        // Every string of ו and י up to three long, against every gap a word
        // can have: the list the pattern is built from and the rule the
        // highlight asks have to be the same set.
        let mut every: Vec<String> = vec![String::new()];
        for length in 1..=3 {
            let shorter: Vec<String> = every
                .iter()
                .filter(|s| s.chars().count() == length - 1)
                .cloned()
                .collect();
            for base in shorter {
                for letter in VOWEL_LETTERS {
                    every.push(format!("{base}{letter}"));
                }
            }
        }
        for typed in every.iter().filter(|s| s.chars().count() <= 2) {
            let listed = fillers(typed);
            for found in &every {
                let allowed = found.is_empty() || listed.contains(found);
                assert_eq!(
                    allowed,
                    fits(typed, found),
                    "typed {typed:?}, found {found:?}"
                );
            }
        }
    }

    #[test]
    fn the_pattern_is_the_fixed_letters_with_a_choice_between_each() {
        assert_eq!(pattern("כהנ").unwrap(), "כ(?:ו|י)?ה(?:ו|י)?נ");
        assert_eq!(
            pattern("עיר").unwrap(),
            "ע(?:י|וי|יי|יו)ר",
            "itself, or one more beside it — never ו alone, and never absent, \
             which would be a word of two letters"
        );
    }

    #[test]
    fn inside_a_longer_word_and_with_its_own_taken_out() {
        assert!(is_held("דבר", "בדיבורו"));
        assert!(is_held("דבר", "דבר"));
        assert!(!is_held("דבר", "בדבמו"));
        assert_eq!(leanest("דיבור").as_deref(), Some("דבר"));
        assert_eq!(leanest("דבר"), None, "nothing to take");
        assert_eq!(leanest("יומ"), None, "two letters would be left");
    }
}
