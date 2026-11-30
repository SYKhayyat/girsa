//! A mistyped letter — the sixth mode (issue #17, spec.md §9.3).
//!
//! A reader who is not sure whether it is `כארי` or `כערי` gets a zero in the
//! literal mode, which is right, and a zero from every rung of the ladder,
//! which is also right: the ladder widens a word that was typed correctly, and
//! this one was not. Nothing in the engine could be asked *the word I meant*.
//!
//! # Why it is a mode and not a rung
//!
//! Because the two are different promises. A rung says *the same word, in
//! another form*; this says *another word, one mistake away from yours*.
//! Smart applying it unasked would be the engine deciding you cannot spell,
//! and spec.md §9.3 says the modes must feel different in kind. So it is a
//! mode: the reader says *I may have got a letter wrong*, and the mode does
//! that one thing and reports it.
//!
//! It **is** offered on a literal zero, beside the rungs and priced the same
//! way ([`crate::ladder::Offers::mistyped`]) — a misspelled word is a zero on
//! every rung, and a row of offers silent about it would leave the reader at
//! the bare zero §9.6 exists to prevent. Being offered there does not make it
//! one of them: it combines with none, Smart never applies it, and taking it
//! sets the mode chip rather than widening the query in place.
//!
//! # What a mistake is
//!
//! Exactly two things, and one of them per word:
//!
//! - **a letter for one that sounds like it** — the pairs of [`SOUND_ALIKE`],
//!   which are the ones a person writing from memory actually confuses;
//! - **two neighbours the wrong way round**.
//!
//! Not *any* letter for any other, and not a letter missing or doubled.
//! `tantivy` has a Levenshtein query that would do all of that in a line, and
//! it is not used: one arbitrary substitution in a word of three letters is a
//! third of the dictionary, and a reader cannot predict it. A closed table can
//! be read, and what it will not forgive can be said.
//!
//! Nothing else is forgiven alongside. No prefix is peeled, no ending put on,
//! no `ו` supplied: a mistyped `טורה` finds `תורה` and not `בתורה`. The
//! word the mode found is marked on the page, and typing it right in Smart is
//! the next search.
//!
//! How the words stand together is still the reader's chip. Otzaria's fuzzy
//! mode loosens that as well (a slop of two); here it is a control that is
//! already on screen, and a mode that moved it would be changing two things
//! under one name.

use girsa_hebrew::is_hebrew_letter;

use crate::index::{Found, IndexError, Paging, Prepared, SearchIndex};
use crate::ladder::Widening;
use crate::scope::Scope;
use crate::torat_emet::Query;

/// Letters that are confused because they sound alike, each pair both ways.
///
/// Written from how the language is spoken, final letters as their medials
/// because that is what the index holds.
pub const SOUND_ALIKE: [(char, char); 7] = [
    // Both silent, or as good as.
    ('א', 'ע'),
    // Vet and vav.
    ('ב', 'ו'),
    // Chet and chaf.
    ('ח', 'כ'),
    // Tet and tav.
    ('ט', 'ת'),
    // Kaf and kuf.
    ('כ', 'ק'),
    // Samech and sin.
    ('ס', 'ש'),
    // Samech and the tav an Ashkenazi mouth says as one.
    ('ס', 'ת'),
];

/// Confused only as the **last** letter of a word, where both are silent:
/// `דוגמא` and `דוגמה`, `מלכא` and `מלכה`. In the middle of a word they
/// are two sounds.
pub const SOUND_ALIKE_AT_THE_END: [(char, char); 1] = [('א', 'ה')];

/// Below this many letters a word is not forgiven anything: one letter of two
/// changed is every other word of two letters.
pub const LEAST_LETTERS: usize = 3;

/// What `letter` could have been meant to be, at this place in a word.
fn sounds_like(letter: char, is_last: bool) -> Vec<char> {
    let ends: &[(char, char)] = if is_last {
        &SOUND_ALIKE_AT_THE_END
    } else {
        &[]
    };
    SOUND_ALIKE
        .iter()
        .chain(ends)
        .filter_map(|(a, b)| match letter {
            l if l == *a => Some(*b),
            l if l == *b => Some(*a),
            _ => None,
        })
        .collect()
}

/// Every word that is one mistake away from `word` — never `word` itself.
///
/// Empty for a word under [`LEAST_LETTERS`] and for anything that is not
/// Hebrew letters: an abbreviation is not misspelled this way.
#[must_use]
pub fn mistakes(word: &str) -> Vec<String> {
    let letters: Vec<char> = word.chars().collect();
    if letters.len() < LEAST_LETTERS || !letters.iter().all(|c| is_hebrew_letter(*c)) {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    let mut keep = |candidate: Vec<char>| {
        let candidate: String = candidate.into_iter().collect();
        if candidate != word && !out.contains(&candidate) {
            out.push(candidate);
        }
    };
    let last = letters.len() - 1;
    for (at, letter) in letters.iter().enumerate() {
        for meant in sounds_like(*letter, at == last) {
            let mut candidate = letters.clone();
            candidate[at] = meant;
            keep(candidate);
        }
    }
    for at in 0..last {
        let mut candidate = letters.clone();
        candidate.swap(at, at + 1);
        keep(candidate);
    }
    out
}

/// Whether `indexed` is `word` with one mistake in it.
///
/// The list [`mistakes`] writes into the pattern, asked as a question — the
/// highlight has to agree with the search exactly.
#[must_use]
pub fn is_one_mistake(word: &str, indexed: &str) -> bool {
    mistakes(word).iter().any(|mistake| mistake == indexed)
}

/// A query in the Mistyped mode.
#[derive(Debug, Clone)]
pub struct Mistyped {
    base: Query,
}

impl Mistyped {
    /// Take a literal query into the mode.
    ///
    /// A word here is a whole word whatever the query says: a mistake *inside
    /// a word that contains these letters* is two looseness at once, and the
    /// chip that sets it is not shown under this mode.
    #[must_use]
    pub fn new(base: Query) -> Self {
        Self {
            base: base.matching(crate::torat_emet::Match::Word),
        }
    }

    /// The words as typed — what *[exact form only]* runs.
    #[must_use]
    pub fn literal(&self) -> &Query {
        &self.base
    }

    /// Run it over the whole shelf.
    ///
    /// # Errors
    ///
    /// As [`Mistyped::run_in`].
    pub fn run(&self, index: &SearchIndex) -> Result<Forgiven, IndexError> {
        self.run_in(index, &Scope::everything(), Paging::first())
    }

    /// How many it would find in a scope, without fetching any — the number
    /// beside the offer of this mode on a literal zero
    /// ([`crate::ladder::Offers::mistyped`]).
    ///
    /// # Errors
    ///
    /// As [`Mistyped::run_in`].
    pub fn count_in(&self, index: &SearchIndex, scope: &Scope) -> Result<usize, IndexError> {
        let widening = Widening::forgiving(&self.base);
        if !widening.changes_anything() {
            return Ok(0);
        }
        let prepared = index.prepare_widening(&widening, self.base.max_expansions(), scope)?;
        index.count_of(&prepared)
    }

    /// Run it in a scope, one page deep.
    ///
    /// # Errors
    ///
    /// [`IndexError::TooManyForms`] for words *near* each other when there are
    /// enough of them — every ordering, times each word right or wrong — and
    /// everything a literal search can fail with.
    pub fn run_in(
        &self,
        index: &SearchIndex,
        scope: &Scope,
        paging: Paging,
    ) -> Result<Forgiven, IndexError> {
        let literal = index.prepare(&self.base, scope)?;
        let exact_total = index.count_of(&literal)?;

        let widening = Widening::forgiving(&self.base);
        let forgave = widening.changes_anything();
        let prepared = if forgave {
            index.prepare_widening(&widening, self.base.max_expansions(), scope)?
        } else {
            // Nothing in these words can be forgiven — two letters each, or
            // not Hebrew. The literal query is the whole of the answer and is
            // reported as that, not as a forgiving search that found no more.
            literal
        };
        let found = index.found_with(
            &prepared,
            self.base.plan(),
            forgave.then_some(widening),
            paging,
        )?;
        Ok(Forgiven {
            found,
            exact_total,
            forgave,
            literal: self.base.clone(),
            prepared,
        })
    }
}

/// What the mode found, and how much of it was the words as typed.
#[derive(Debug)]
pub struct Forgiven {
    /// The results. [`Found::widening`] says what each word was allowed to be.
    pub found: Found,
    /// How many the words as typed find by themselves.
    pub exact_total: usize,
    /// Whether any word had a mistake that could be forgiven. False for a
    /// query of two-letter words, where the mode has nothing to do.
    pub forgave: bool,
    /// The words as typed — the one-click undo.
    pub literal: Query,
    /// The query that ran, for the facets to be counted over.
    pub prepared: Prepared,
}

impl Forgiven {
    /// The line a terminal prints.
    #[must_use]
    pub fn announcement(&self) -> String {
        announce(self.found.total, self.exact_total, self.forgave)
    }
}

/// The sentence, from the three things it is made of — free for the reason
/// [`crate::smart::announce`] is.
#[must_use]
pub fn announce(total: usize, exact: usize, forgave: bool) -> String {
    if total == 0 {
        return if forgave {
            "no results, and none with one letter mistaken".to_string()
        } else {
            "no results".to_string()
        };
    }
    let extra = total.saturating_sub(exact);
    let counted = crate::smart::counted(total);
    if extra == 0 {
        return counted;
    }
    format!("{counted} — {extra} with one letter mistaken")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn the_table_is_in_the_form_the_index_holds() {
        // A final letter in a pair would be asked of an index that folded it
        // away, and would never match.
        for (a, b) in SOUND_ALIKE.iter().chain(&SOUND_ALIKE_AT_THE_END) {
            for letter in [*a, *b] {
                let s = letter.to_string();
                assert_eq!(girsa_hebrew::normalize(&s), s, "{letter} is not a medial");
            }
            assert_ne!(a, b);
        }
    }

    #[test]
    fn a_letter_that_sounds_like_another_goes_both_ways() {
        assert!(mistakes("כערי").contains(&"כארי".to_string()));
        assert!(mistakes("כארי").contains(&"כערי".to_string()));
        assert!(
            mistakes("שבס").contains(&"שבת".to_string()),
            "an Ashkenazi ת"
        );
        assert!(mistakes("מכילה").contains(&"מחילה".to_string()));
    }

    #[test]
    fn alef_and_heh_are_one_sound_only_at_the_end() {
        assert!(mistakes("דוגמא").contains(&"דוגמה".to_string()));
        assert!(mistakes("דוגמה").contains(&"דוגמא".to_string()));
        assert!(
            !mistakes("אמר").contains(&"המר".to_string()),
            "alef for heh at the start of a word"
        );
        assert!(
            !mistakes("שאל").contains(&"שהל".to_string()),
            "alef for heh in the middle of a word"
        );
    }

    #[test]
    fn two_neighbours_change_places() {
        let found = mistakes("תמדי");
        assert!(found.contains(&"תמיד".to_string()));
        assert!(found.contains(&"מתדי".to_string()));
        // Not letters two apart.
        assert!(!found.contains(&"דמתי".to_string()));
    }

    #[test]
    fn it_is_one_mistake_and_never_none_or_two() {
        assert!(!mistakes("כארי").contains(&"כארי".to_string()));
        assert!(is_one_mistake("כערי", "כארי"));
        assert!(!is_one_mistake("כארי", "כארי"));
        assert!(!is_one_mistake("קערי", "כארי"), "two letters");
        assert!(!is_one_mistake("כעיר", "כארי"), "a letter and a swap");
        // Two the same, swapped, is the word.
        assert!(!mistakes("ממש").contains(&"ממש".to_string()));
    }

    #[test]
    fn a_short_word_and_an_abbreviation_are_forgiven_nothing() {
        assert!(mistakes("עת").is_empty());
        assert!(mistakes("שו\"ע").is_empty());
        assert!(mistakes("abc").is_empty());
    }

    #[test]
    fn the_sentence_says_what_was_forgiven_and_does_not_invent_it() {
        assert_eq!(
            announce(6, 2, true),
            "6 results — 4 with one letter mistaken"
        );
        assert_eq!(announce(3, 3, true), "3 results");
        assert_eq!(announce(1, 1, true), "1 result");
        assert_eq!(
            announce(1, 0, true),
            "1 result — 1 with one letter mistaken"
        );
        assert_eq!(
            announce(0, 0, true),
            "no results, and none with one letter mistaken"
        );
        assert_eq!(announce(0, 0, false), "no results");
    }
}
