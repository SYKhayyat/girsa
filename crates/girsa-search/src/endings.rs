//! The letters a word wears behind it — offered, never baked in (issue #17).
//!
//! `כתבו` is `כתב` + `ו`, `ספרים` is `ספר` + `ים`, and a reader who types the
//! bare word in a mode that says *the forms are handled for you* means to find
//! both. The ladder could reach letters in front of a word (`girsa_hebrew`'s
//! prefix rung) and had nothing for letters behind it.
//!
//! # This is a table, and it is not morphology
//!
//! spec.md §9.4 stands: there is no rabbinic-Hebrew-and-Aramaic analyser here
//! and this does not pretend to be one. It does not know that `כתב` is a verb,
//! that `אב` takes `ות` and not `ים`, or that the `ת` of `שבת` is part of the
//! word. It knows a closed list of endings and asks the index for *this word,
//! whole, followed by one of them* — so `שב` with endings does reach `שבת`, the
//! way `משה` with its prefixes peeled reaches `שה`. What keeps that from being
//! a wildcard is structural, the same three floors the prefix rung stands on:
//!
//! - **The word is whole.** An ending is put on the typed word, never on a
//!   piece of it and never on letters around it: `חי` does not match inside
//!   `אחיו`.
//! - **An ending of one letter is never taken off** ([`SHORTEST_TAKEN_OFF`]).
//!   Putting `ו` on `כתב` asks for one more word; taking the last letter off
//!   every word that ends in `ה ו י כ מ נ ת` makes `שבת` into `שב`, `שלום`
//!   into `שלו` and `היום` into `היו`.
//! - **What is left is at least three letters** ([`LEAST_LEFT`]). `עלינו`
//!   really is `על` + `ינו`, and the two-letter words are the particles —
//!   `על`, `אל`, `של`, `כל` — which are a tenth of any page.
//!
//! The two directions are deliberately unequal. Putting an ending *on* is
//! allowed from two letters up, because `אב`, `בן` and `יד` are words a
//! reader types and `אבות`, `בנים` and `ידיו` are what they are looking for.
//!
//! # Where the table comes from
//!
//! Written out from the grammar — the paradigms any primer prints — and from
//! nowhere else. Otzaria ships an expansion table and it was not read: that
//! code is under a personal-use licence and these crates are MIT OR Apache-2.0
//! (BUILDER.md T7).
//!
//! Every ending is in the **normal form** the index holds, so a final letter
//! is written as its medial: `ימ` is `ים`, `כ` is `ך`, `ינ` is `ין`.

use girsa_hebrew::is_hebrew_letter;

use crate::torat_emet::escape;

/// Every ending the rung knows, in the index's normal form.
///
/// Grouped by what the ending says, not sorted: the groups are how a person
/// checks the table against a paradigm. An ending that two groups share is
/// written once, under the first.
pub const ENDINGS: [&str; 50] = [
    // How many, and of which gender: תורה, כותבת, ספרי, ספרים, אומרין,
    // אבות, ידיים, מלכויות.
    "ה",
    "ת",
    "י",
    "ימ",
    "ינ",
    "ות",
    "יימ",
    "יות",
    // Whose, on one of a thing: ספרך, ספרו, ספרנו, ספרכם, ספרכן, ספרם,
    // ספרן, אביהו, אביהם, אביהן. (`י` and `ה` are above.) The same letters
    // are the past tense's *we* and *they*, and whom a verb is done to.
    "כ",
    "ו",
    "נו",
    "כמ",
    "כנ",
    "מ",
    "נ",
    "הו",
    "המ",
    "הנ",
    // Whose, on several: דבריך, דבריו, דבריה, דברינו, דבריכם, דבריכן,
    // דבריהם, דבריהן.
    "יכ",
    "יו",
    "יה",
    "ינו",
    "יכמ",
    "יכנ",
    "יהמ",
    "יהנ",
    // Whose, on a plural in ות: אבותי, אבותיך, אבותיו, אבותיה, אבותינו,
    // אבותיכם, אבותיכן, אבותיהם, אבותיהן, אבותם, אבותן.
    "ותי",
    "ותיכ",
    "ותיו",
    "ותיה",
    "ותינו",
    "ותיכמ",
    "ותיכנ",
    "ותיהמ",
    "ותיהנ",
    "ותמ",
    "ותנ",
    // Who did it: כתבתי, כתבתם, כתבתן, תכתובנה — and to me, שמרני.
    // (`ת`, `נו`, `ו` and `ה` are above.)
    "תי",
    "תמ",
    "תנ",
    "נה",
    "ני",
    // The Gemara's own: מלכא, מלכיא, אמרית, אמרינן, אמינא, אבוהון, תרוייהו,
    // אבוכון. (`י`, `ינ` and `יה` are above.)
    "א",
    "יא",
    "ית",
    "יננ",
    "נא",
    "הונ",
    "יהו",
    "כונ",
];

/// Below this many letters, an ending is put on and never taken off.
pub const SHORTEST_TAKEN_OFF: usize = 2;

/// Below this many letters, what an ending leaves behind is a particle.
pub const LEAST_LEFT: usize = 3;

/// Below this many letters, a typed word is not given endings at all.
const LEAST_TO_PUT_ON: usize = 2;

/// Whether this is a word endings go on: Hebrew letters and nothing else.
///
/// `שו"ע` is an abbreviation and does not inflect; a word of one letter with
/// an ending is every two-letter word that starts with it.
#[must_use]
pub fn inflects(word: &str) -> bool {
    word.chars().count() >= LEAST_TO_PUT_ON && word.chars().all(is_hebrew_letter)
}

/// Whether `indexed` is `word` followed by exactly one ending of the table.
///
/// The rule the pattern of [`alternation`] encodes, in Rust — a highlight has
/// to agree with the search exactly, and a regex cannot be asked.
#[must_use]
pub fn is_put_on(word: &str, indexed: &str) -> bool {
    indexed
        .strip_prefix(word)
        .is_some_and(|rest| ENDINGS.contains(&rest))
}

/// The typed word with its own ending taken off — every way the table allows.
///
/// Shortest ending first, so the most conservative reading comes first:
/// `אבותינו` gives `אבותי`, then `אבות`. (`אב` is under [`LEAST_LEFT`].)
#[must_use]
pub fn taken_off(word: &str) -> Vec<String> {
    if !inflects(word) {
        return Vec::new();
    }
    let mut found: Vec<(usize, &str)> = Vec::new();
    for ending in ENDINGS {
        let letters = ending.chars().count();
        if letters < SHORTEST_TAKEN_OFF {
            continue;
        }
        let Some(stem) = word.strip_suffix(ending) else {
            continue;
        };
        if stem.chars().count() >= LEAST_LEFT {
            found.push((letters, stem));
        }
    }
    found.sort_by_key(|(letters, _)| *letters);
    found
        .into_iter()
        .map(|(_, stem)| stem.to_string())
        .collect()
}

/// The table as one regex group: any one ending, exactly.
#[must_use]
pub fn alternation() -> String {
    let every: Vec<String> = ENDINGS.iter().map(|ending| escape(ending)).collect();
    format!("(?:{})", every.join("|"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn the_table_is_in_the_form_the_index_holds() {
        // An ending written with a final letter would be asked of an index
        // that folded it away, and would silently match nothing.
        for ending in ENDINGS {
            assert_eq!(
                girsa_hebrew::normalize(ending),
                ending,
                "{ending} is not in its normal form"
            );
            assert!(ending.chars().all(is_hebrew_letter), "{ending}");
        }
    }

    #[test]
    fn no_ending_is_in_the_table_twice() {
        // A repeat is harmless to the search and a lie in the documentation,
        // which states how many there are.
        let mut sorted = ENDINGS.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ENDINGS.len());
    }

    #[test]
    fn the_paradigms_the_table_was_written_from_are_all_in_it() {
        // One word of each kind, inflected the way a primer prints it, final
        // letters folded as the index folds them.
        let paradigms: [(&str, &[&str]); 5] = [
            (
                "ספר",
                &[
                    "ספרי",
                    "ספרכ",
                    "ספרו",
                    "ספרה",
                    "ספרנו",
                    "ספרכמ",
                    "ספרכנ",
                    "ספרמ",
                    "ספרנ",
                    "ספרימ",
                    "ספרינ",
                    "ספריכ",
                    "ספריו",
                    "ספריה",
                    "ספרינו",
                    "ספריכמ",
                    "ספריכנ",
                    "ספריהמ",
                    "ספריהנ",
                ],
            ),
            (
                "אב",
                &[
                    "אבות",
                    "אבותי",
                    "אבותיכ",
                    "אבותיו",
                    "אבותיה",
                    "אבותינו",
                    "אבותיכמ",
                    "אבותיכנ",
                    "אבותיהמ",
                    "אבותיהנ",
                    "אבותמ",
                    "אבותנ",
                    "אביהו",
                    "אביהמ",
                    "אביהנ",
                ],
            ),
            (
                "כתב",
                &[
                    "כתבתי",
                    "כתבת",
                    "כתבה",
                    "כתבנו",
                    "כתבתמ",
                    "כתבתנ",
                    "כתבו",
                    "כתבני",
                    "כתבהו",
                    "כתבנה",
                ],
            ),
            ("יד", &["ידיימ"]),
            (
                "מלכ",
                &[
                    "מלכא",
                    "מלכיא",
                    "מלכות",
                    "מלכיות",
                    "מלכית",
                    "מלכיננ",
                    "מלכנא",
                    "מלכהונ",
                    "מלכייהו",
                    "מלככונ",
                ],
            ),
        ];
        for (word, forms) in paradigms {
            for form in forms {
                // `אביהו` and `מלכייהו` carry a linking `י` the table does not
                // model as part of an ending; they answer `אבי` and `מלכי`.
                let direct = is_put_on(word, form);
                let linked = is_put_on(&format!("{word}י"), form);
                assert!(direct || linked, "{form} is not {word} with an ending");
            }
        }
    }

    #[test]
    fn the_rule_and_the_pattern_say_the_same_thing() {
        // The regex goes to the index and the rule draws the highlight. One
        // ending exactly: not none, not two.
        let group = alternation();
        assert!(group.starts_with("(?:") && group.ends_with(')'));
        assert_eq!(group.matches('|').count(), ENDINGS.len() - 1);
        assert!(is_put_on("כתב", "כתבו"));
        assert!(is_put_on("כתב", "כתבתי"));
        assert!(!is_put_on("כתב", "כתב"), "an ending, not none");
        assert!(!is_put_on("כתב", "נכתבו"), "nothing in front");
        assert!(!is_put_on("כתב", "כתבר"), "ר is not an ending");
        assert!(!is_put_on("חי", "אחיו"));
    }

    #[test]
    fn an_ending_comes_off_shortest_first() {
        assert_eq!(taken_off("ספרימ"), ["ספר"]);
        assert_eq!(taken_off("אבותינו"), ["אבותי", "אבות"]);
        assert_eq!(taken_off("דבריהמ"), ["דברי", "דבר"]);
    }

    #[test]
    fn the_floors_hold() {
        // One letter is never taken off.
        assert!(taken_off("שבת").is_empty());
        assert!(taken_off("שלומ").is_empty());
        assert!(taken_off("תורה").is_empty());
        // What is left is three letters or it is not offered: `עלינו` gives
        // `עלי` and never `על`; `שמימ` gives nothing.
        assert_eq!(taken_off("עלינו"), ["עלי"]);
        assert!(taken_off("שמימ").is_empty());
        // And a word that is not letters has no ending to take.
        assert!(taken_off("ש\"ות").is_empty());
        assert!(!inflects("שו\"ע"));
        assert!(!inflects("א"));
        assert!(inflects("אב"));
    }
}
