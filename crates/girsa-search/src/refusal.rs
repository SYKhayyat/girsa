//! A refusal, with a name on it.
//!
//! Everything this engine declines to do, it declines in a sentence that says
//! what to type instead. The sentence is for a terminal. [`Why`] is for every
//! other reader — the window, which has its own language and its own words —
//! so that what it shows is decided by which refusal this is and not by
//! whether it can recognise some English.

use crate::instruments::InstrumentError;
use crate::regex_mode;

/// Why the bar would not answer, **by name**.
///
/// The names are for a reader that is not a terminal. A refusal was a
/// `String` — the sentence, in English, and nothing with it — and the window
/// has its own language and could do one thing with a sentence it did not
/// write: show *the action failed* and put the advice on a hover. That is the
/// right thing to do with an error nobody here owns and the wrong one for
/// these, every one of which is this engine declining on purpose and saying
/// what to type instead (FINDINGS.md F15). The same shape as [`Note`], on the
/// refusing side.
///
/// One name for each thing a reader would do differently about, which is why
/// Smart's ceiling and Mistyped's are two: *take one rung at a time* is advice
/// for a mode that has rungs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Why {
    /// A chip was set and nothing was asked.
    NothingAsked,
    /// Letters that match more words than a phrase can hold.
    TooBroad,
    /// More words than there are orderings to check them in.
    TooManyWords,
    /// Every form of every word is more exact searches than the ceiling.
    TooManyForms,
    /// The same ceiling, reached by forgiving a letter in each word.
    TooManyMistakes,
    /// More patterns than the regex mode runs at once.
    TooManyPatterns,
    /// One pattern longer than the mode compiles.
    PatternTooLong,
    /// A pattern with nikud in it, against an index that has none.
    PatternHasMarks,
    /// A pattern with a final letter in it, against an index that folds them.
    PatternHasFinal,
    /// A pattern anchored with `^` or `$`, which a whole-word match implies.
    PatternAnchored,
    /// Patterns *near* each other, which the mode does not have.
    PatternNear,
    /// Not a regular expression: the compiler would not take it.
    PatternWillNotCompile,
    /// A gematria of something that is not Hebrew letters.
    NotLetters,
    /// A dilug or a notarikon over more of the shelf than can be read.
    NeedsASefer,
    /// A skip longer than any sefer.
    SkipTooLong,
    /// A skip of zero.
    SkipZero,
    /// A skip range that runs backwards.
    SkipBackwards,
    /// A citation, and no lexicon to resolve it against.
    NoLexicon,
    /// Not a refusal this engine decided on: the index would not read, a file
    /// was not there. Whatever said so is quoted, and there is no better name
    /// for it than that.
    Failed,
}

impl Why {
    /// The name this refusal travels under, to a reader that words it itself.
    ///
    /// `None` for [`Why::Failed`], which is not a decision of this engine's
    /// and has no sentence but the one it came with.
    ///
    /// A `match`, so that a refusal added to the enum has to be given a name
    /// here before this compiles; and one arm to a line, because the window's
    /// test reads the names off this function and wants a sentence for each.
    #[must_use]
    #[rustfmt::skip]
    pub const fn name(self) -> Option<&'static str> {
        Some(match self {
            Self::NothingAsked => "nothing-asked",
            Self::TooBroad => "too-broad",
            Self::TooManyWords => "too-many-words",
            Self::TooManyForms => "too-many-forms",
            Self::TooManyMistakes => "too-many-mistakes",
            Self::TooManyPatterns => "too-many-patterns",
            Self::PatternTooLong => "pattern-too-long",
            Self::PatternHasMarks => "pattern-has-marks",
            Self::PatternHasFinal => "pattern-has-final",
            Self::PatternAnchored => "pattern-anchored",
            Self::PatternNear => "pattern-near",
            Self::PatternWillNotCompile => "pattern-will-not-compile",
            Self::NotLetters => "not-letters",
            Self::NeedsASefer => "needs-a-sefer",
            Self::SkipTooLong => "skip-too-long",
            Self::SkipZero => "skip-zero",
            Self::SkipBackwards => "skip-backwards",
            Self::NoLexicon => "no-lexicon",
            Self::Failed => return None,
        })
    }
}

/// A refusal: its name, and the sentence a terminal prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub why: Why,
    /// One renderer's English, as [`Note::said`] is. It displays as this.
    pub said: String,
}

impl Refusal {
    pub(crate) fn new(why: Why, said: impl std::fmt::Display) -> Self {
        Self {
            why,
            said: said.to_string(),
        }
    }

    /// Something broke, and this is what it said.
    pub(crate) fn failed(error: impl std::fmt::Display) -> Self {
        Self::new(Why::Failed, error)
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.said)
    }
}

impl From<crate::index::IndexError> for Refusal {
    fn from(error: crate::index::IndexError) -> Self {
        use crate::index::IndexError;
        let why = match &error {
            IndexError::TooBroad { .. } => Why::TooBroad,
            IndexError::TooManyWords { .. } => Why::TooManyWords,
            IndexError::TooManyForms { .. } => Why::TooManyForms,
            _ => Why::Failed,
        };
        Self::new(why, error)
    }
}

impl From<regex_mode::RegexError> for Refusal {
    fn from(error: regex_mode::RegexError) -> Self {
        use regex_mode::RegexError;
        let why = match &error {
            RegexError::Empty => Why::NothingAsked,
            RegexError::TooManyPatterns { .. } => Why::TooManyPatterns,
            RegexError::PatternTooLong { .. } => Why::PatternTooLong,
            RegexError::Marks { .. } => Why::PatternHasMarks,
            RegexError::FinalLetter { .. } => Why::PatternHasFinal,
            RegexError::Anchored { .. } => Why::PatternAnchored,
            RegexError::NoProximity { .. } => Why::PatternNear,
        };
        Self::new(why, error)
    }
}

impl From<InstrumentError> for Refusal {
    fn from(error: InstrumentError) -> Self {
        let why = match &error {
            InstrumentError::Empty => Why::NothingAsked,
            InstrumentError::NotLetters(_) => Why::NotLetters,
            InstrumentError::SkipTooLong(_) => Why::SkipTooLong,
            InstrumentError::SkipZero => Why::SkipZero,
            InstrumentError::InvertedRange(..) => Why::SkipBackwards,
            // Asked for by no chip: the bar counts the standard way.
            InstrumentError::NoGadol => Why::Failed,
        };
        Self::new(why, error)
    }
}
