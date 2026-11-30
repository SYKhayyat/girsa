//! tantivy indices, the six search modes, and the relaxation ladder.
//!
//! The governing constraint is not "make it powerful" — it is that **the engine
//! never changes your query without you knowing** (spec.md §9). Torat Emet, the
//! literal mode, is the default; widening is offered with counts, and only
//! auto-applied in Smart mode where widening is the declared purpose.
//!
//! W11 built the index and the tokenizer under it, W12 the literal mode and
//! W13 the ladder and Smart mode. The remaining modes, the chips and the facets
//! are W14.

pub mod bar;
// Indexing one work, which is what a full build does 7,189 times and what your
// writing needs done once. It was the body of `girsa-index`'s loop, so the only
// way to index a note you had just written was to re-read Shas.
pub mod building;
pub mod chips;
pub mod citation;
// Your corrections, applied at build time. It lived in `girsa-index` while it
// was three lines of the build loop, which meant the one claim worth asserting
// — a typo you fixed is findable by the word — could only be tested by running
// a binary.
pub mod concordance;
pub mod corrected;
// The endings a word takes, as a table (#17). Here and not in `girsa-hebrew`
// because that crate is shared with Ksav and versioned with it.
pub mod endings;
pub mod facets;
pub mod index;
pub mod instruments;
pub mod ladder;
pub mod mekoros;
// One mistaken letter in a word, forgiven — the sixth mode (#17). A mode and
// not a rung: the ladder widens a word that is right.
pub mod mistyped;
// The per-gap proximity query. Tantivy's phrase slop is a summed budget, which
// cannot say *each pair within X words*; this is the query that can.
pub mod proximity;
// Why the engine would not answer, by name — so that a reader which is not a
// terminal can say it in its own words.
pub mod refusal;
pub mod regex_mode;
pub mod scope;
// One snippet renderer, windowed on the match (B16). There were two, and the
// wrong one answered *where is this from*.
pub mod smart;
pub mod snippet;
// Full and lean spelling as one pattern (#17): every `ו` and `י` inside a word
// at once, where `girsa-hebrew`'s rung moves one.
pub mod spellings;
pub mod tokenizer;
pub mod torat_emet;

/// The six modes of spec.md §9.3. The selector is always visible, and the
/// default is the literal one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Completely literal. Nothing stemmed, expanded or guessed.
    #[default]
    ToratEmet,
    /// Opt-in widening: prefixes, endings, ktiv male/chaser, abbreviations.
    Smart,
    /// Full power, no hand-holding.
    Regex,
    /// Type a mareh makom, jump.
    Citation,
    /// Gematria, notarikon, atbash, dilug.
    Instruments,
    /// The words as typed, each forgiven one mistake: a letter for one that
    /// sounds like it, or two neighbours the wrong way round. Opt-in, like
    /// Smart, and for the opposite case — Smart widens a word that is right.
    Mistyped,
}

// The words are Rust's own `Debug` spellings, because that is what the chip
// row has always sent — `format!("{mode:?}")` — and what the window sends back.
// Written down here instead, so the wire format is a list rather than a
// derive nobody thinks of as a wire format.
girsa_corpus::spelled!(Mode {
    ToratEmet => "ToratEmet",
    Smart => "Smart",
    Regex => "Regex",
    Citation => "Citation",
    Instruments => "Instruments",
    Mistyped => "Mistyped",
});

impl Mode {
    /// Whether this mode may widen a query on its own initiative.
    ///
    /// Only Smart may, and even there it announces the change and offers a
    /// one-click undo. Everywhere else a widening is *offered* with a count
    /// computed up front, and applied only when clicked (spec.md §9.6).
    ///
    /// `Mistyped` looks past what was typed too, and reports it the same way,
    /// but it never touches the ladder: it does not climb a rung and is not
    /// offered one, so this is false for it.
    #[must_use]
    pub const fn may_auto_relax(self) -> bool {
        matches!(self, Self::Smart)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_mode_is_literal() {
        assert_eq!(Mode::default(), Mode::ToratEmet);
    }

    #[test]
    fn only_smart_mode_may_widen_a_query_by_itself() {
        for mode in [
            Mode::ToratEmet,
            Mode::Regex,
            Mode::Citation,
            Mode::Instruments,
            Mode::Mistyped,
        ] {
            assert!(!mode.may_auto_relax(), "{mode:?} must not auto-relax");
        }
        assert!(Mode::Smart.may_auto_relax());
    }
}
