//! Smart mode (BUILDER.md W13, spec.md §9.3, §9.6).
//!
//! The opt-in mode: *type words, and prefixes, male/chaser and abbreviations
//! are handled for you*, and so are the endings a word takes. It is the one
//! place in this engine where a query is
//! widened without being asked each time — and that is allowed for exactly one
//! reason, which is that **widening is the mode's declared purpose and it
//! always reports itself**. Take away the report and Smart becomes Sefaria's
//! analyzer, which over-stems and does not say so; spec.md §9 names that as a
//! failure mode not to reproduce.
//!
//! # Why the widening happens on the first search and not after a zero
//!
//! spec.md §9.6's table says Smart *auto-relaxes on zero results*, and §9.4
//! shows Smart reporting *"43 results — 12 match other forms of כתב"* — a
//! result set that is **not** zero and has variant matches in it. Both are true
//! at once because the ladder has two kinds of rung:
//!
//! - the **form** rungs are what the mode *is*, so they are applied from the
//!   start. That is what "handled for you" means: the reader never has to
//!   notice that the page spells it `כוהן`.
//! - the **proximity** rung changes the shape of the question rather than the
//!   spelling of a word, so it is held back and climbed only when everything
//!   else came to nothing.
//!
//! [`Answered`] carries both numbers — what the literal query alone would have
//! found, and what the widened one did — so the difference between them can be
//! shown, and [`Answered::literal`] is the query the *[exact form only]* button
//! re-runs. The undo is a query, not a flag.
//!
//! # Where Smart refuses
//!
//! A widening that would take more exact searches than the ceiling allows is an
//! error, not a quietly narrowed search (see [`crate::ladder::MOST_EXACT_QUERIES`]).
//! Smart could fall back to fewer rungs and say nothing; it does not, because a
//! mode whose contract is *it tells you what it did* cannot have a path where
//! it does less than it said.

use girsa_hebrew::VariantKind;

use crate::index::{Found, IndexError, Paging, SearchIndex};
use crate::ladder::{Rung, Widened};
use crate::scope::Scope;
use crate::torat_emet::Query;

/// A query in Smart mode.
#[derive(Debug, Clone)]
pub struct Smart {
    base: Query,
}

impl Smart {
    /// Take a literal query into Smart mode.
    #[must_use]
    pub fn new(base: Query) -> Self {
        Self { base }
    }

    /// The rungs Smart applies before it runs at all — the mode's own meaning.
    ///
    /// Every form rung of the ladder, in ladder order. Deliberately *not*
    /// [`Rung::Proximity`]: widening from a phrase to a whole passage is a
    /// different question, not a different spelling, and it is climbed only
    /// after the rest found nothing.
    #[must_use]
    pub fn baseline() -> Vec<Rung> {
        vec![
            Rung::Forms(VariantKind::PrefixPeeled),
            Rung::Endings,
            Rung::Forms(VariantKind::KtivSwapped),
            Rung::Forms(VariantKind::GershayimDropped),
            Rung::Forms(VariantKind::AbbreviationExpanded),
        ]
    }

    /// The literal query underneath.
    #[must_use]
    pub fn literal(&self) -> &Query {
        &self.base
    }

    /// Run it: widen, and if that still found nothing, climb the last rung.
    ///
    /// # Errors
    ///
    /// As [`SearchIndex::search_widened`] — including
    /// [`IndexError::TooManyForms`], which is raised rather than worked around.
    pub fn run(&self, index: &SearchIndex) -> Result<Answered, IndexError> {
        self.run_in(index, &Scope::everything(), Paging::first())
    }

    /// The same, confined to a scope and one page deep.
    ///
    /// # Errors
    ///
    /// As [`Smart::run`].
    pub fn run_in(
        &self,
        index: &SearchIndex,
        scope: &Scope,
        paging: Paging,
    ) -> Result<Answered, IndexError> {
        // Prepared once per query actually run, and carried out with the
        // results. `Answered::widened` says the facets must be counted *"over
        // the search that ran rather than over one built afterwards to look
        // like it"*, and `Bar::smartly` was building one afterwards to look
        // like it, off that very field.
        let mut prepared = index.prepare(&self.base, scope)?;
        let exact = index.found_with(&prepared, self.base.plan(), None, paging)?;
        let exact_total = exact.total;

        let mut climbed: Vec<Rung> = Vec::new();
        let mut widened = Widened::new(self.base.clone(), Self::baseline());
        if !widened.widening().changes_anything() {
            // Nothing on the shelf of transformations applies to these words.
            // Saying "other forms" of a query that has none would be a report
            // of work that did not happen.
            return Ok(Answered {
                found: exact,
                applied: Vec::new(),
                exact_total,
                literal: self.base.clone(),
                climbed: Self::baseline(),
                widened,
                prepared,
            });
        }
        climbed.extend(widened.rungs().iter().copied());
        prepared = index.prepare_widened(&widened, scope)?;
        let mut found = index.found_with(
            &prepared,
            widened.literal().plan(),
            Some(widened.widening()),
            paging,
        )?;

        if found.total == 0 {
            let with_proximity = Widened::new(
                self.base.clone(),
                Self::baseline().into_iter().chain([Rung::Proximity]),
            );
            // Only if it is a rung at all: a query that is already *all these
            // words, anywhere in the segment* has nothing left to widen, and
            // claiming otherwise would be announcing a change that was not
            // made.
            if with_proximity.widening().together != widened.widening().together {
                climbed.push(Rung::Proximity);
                widened = with_proximity;
                prepared = index.prepare_widened(&widened, scope)?;
                found = index.found_with(
                    &prepared,
                    widened.literal().plan(),
                    Some(widened.widening()),
                    paging,
                )?;
            }
        }

        Ok(Answered {
            applied: widened.rungs().to_vec(),
            found,
            exact_total,
            literal: self.base.clone(),
            climbed,
            widened,
            prepared,
        })
    }
}

/// What Smart mode found, and what it did to the query to find it.
#[derive(Debug)]
pub struct Answered {
    /// The results, with [`Found::widening`] saying what was run.
    pub found: Found,
    /// The rungs that were applied, in ladder order.
    pub applied: Vec<Rung>,
    /// How many the literal query alone would have found.
    pub exact_total: usize,
    /// The query the *[exact form only]* button re-runs — the one-click undo.
    pub literal: Query,
    /// Every rung reached for, in order, including ones that changed nothing.
    /// What the mode *tried*, as against what it managed.
    pub climbed: Vec<Rung>,
    /// The widened query itself — for the announcement and the undo button.
    pub widened: Widened,
    /// **The query that ran**, so the facets are counted over it rather than
    /// over one built afterwards to look like it.
    ///
    /// That sentence was on `widened` above, and `Bar::smartly` was reading
    /// `widened` and calling `prepare_widened` on it — building one afterwards
    /// to look like it, off the field whose comment forbade doing so. Two
    /// builds of the same query is two chances for a facet column not to add up
    /// to the header above it, which is what [`crate::index::Prepared`]'s own
    /// note says this type exists to prevent.
    pub prepared: crate::index::Prepared,
}

impl Answered {
    /// How many hits are there only because the query was widened.
    ///
    /// Cannot go negative: the typed form is always the first alternative at
    /// every position and the proximity rung only ever loosens, so the widened
    /// result set contains the literal one. The saturating subtraction is
    /// belt-and-braces against a future rung that forgets it.
    #[must_use]
    pub fn from_other_forms(&self) -> usize {
        self.found.total.saturating_sub(self.exact_total)
    }

    /// The line the result header shows — what the mode did, in words.
    ///
    /// spec.md §9.4's shape: *"43 results — 12 match other forms of כתב"*.
    #[must_use]
    pub fn announcement(&self) -> String {
        let applied: Vec<&str> = self.applied.iter().map(|r| r.label()).collect();
        let tried: Vec<&str> = self.climbed.iter().map(|r| r.label()).collect();
        announce(self.found.total, self.exact_total, &applied, &tried)
    }
}

/// The sentence, from the four things it is made of.
///
/// Free so that [`crate::bar::Note::said`] says exactly this from the same
/// four after they have crossed a wire as numbers and names.
#[must_use]
pub fn announce(total: usize, exact: usize, applied: &[&str], tried: &[&str]) -> String {
    if total == 0 {
        return if tried.is_empty() {
            "no results".to_string()
        } else {
            format!("no results, and none after {}", tried.join(", "))
        };
    }
    // Cannot go negative — see `Answered::from_other_forms`.
    let extra = total.saturating_sub(exact);
    if extra == 0 {
        return counted(total);
    }
    let verb = if extra == 1 { "matches" } else { "match" };
    format!(
        "{} — {extra} {verb} other forms ({})",
        counted(total),
        applied.join(", ")
    )
}

/// *1 result*, *2 results* — how many, for a sentence that opens with it.
///
/// One place, because two sentences open this way and both said *1 results*.
pub(crate) fn counted(total: usize) -> String {
    if total == 1 {
        "1 result".to_string()
    } else {
        format!("{total} results")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_is_a_result_and_one_of_them_matches() {
        assert_eq!(announce(1, 1, &[], &[]), "1 result");
        assert_eq!(
            announce(1, 0, &["other endings"], &[]),
            "1 result — 1 matches other forms (other endings)"
        );
        assert_eq!(
            announce(2, 1, &["other endings"], &[]),
            "2 results — 1 matches other forms (other endings)"
        );
        assert_eq!(
            announce(43, 31, &["other endings", "other spellings"], &[]),
            "43 results — 12 match other forms (other endings, other spellings)"
        );
        assert_eq!(announce(0, 0, &[], &[]), "no results");
    }

    #[test]
    fn no_rung_is_called_what_the_sentence_calls_all_of_them() {
        // *"… match other forms (other forms, other endings)"* — the list
        // opened by repeating its own heading, because the prefix rung's chip
        // carried the words the sentence uses for everything the ladder adds.
        let mut seen = Vec::new();
        for rung in crate::ladder::Rung::ALL {
            let label = rung.label();
            assert_ne!(label, "other forms", "{rung:?}");
            assert!(!seen.contains(&label), "two rungs are called {label:?}");
            seen.push(label);
        }
    }
}
