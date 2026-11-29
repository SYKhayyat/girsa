//! A concordance: one form, and **every** place the shelf says it.
//!
//! The other half of [`crate::mekoros`], asked upside-down. There the reader has
//! a phrase and wants the places it came from; here they have a word and want
//! every place it is said. Same index, same tokenizer, and the difference is what
//! the answer is allowed to leave out: a mekor may be one candidate, a concordance
//! that silently dropped places would be a concordance of nothing in particular.
//!
//! # What it is not
//!
//! **Not a search.** A search ranks, pages and — when nothing matches — climbs
//! the ladder (W13). A concordance does none of those three:
//!
//! - it **does not rank**, because there is nothing to rank: every hit matched the
//!   same form, so a "best" one would be tantamount to a claim about which verse
//!   matters more;
//! - it **does not hide the rest**, because *list every instance* is the question.
//!   An answer is at most [`AT_MOST`] places, it says how many there are
//!   altogether, and [`Asking::from`] reaches the ones after it — so every place
//!   is listed by walking, and a walk never meets one twice or misses one. What
//!   makes that true is that a stretch is cut out of **reading order** and not out
//!   of the search's ranking (see [`concordance`]);
//! - it **does not widen**. `ויאמר` is in ten thousand places and none of them was
//!   matched by a prefix. An answer of zero here means the form is not in the
//!   shelf, and the reader can take it to the search bar, which is the surface that
//!   guesses.
//!
//! # One form, not a sentence
//!
//! A two-word ask is refused by name rather than quietly turned into a phrase
//! search, because *"every place this word is said"* and *"every place these two
//! words are said together"* are different questions with different counts, and a
//! reader who typed the second one and got the first would never know. `find` and
//! `where_from` are the two commands that answer sentences.
//!
//! # The form as typed and the form as indexed
//!
//! The index holds **normal forms**: nikud off, final letters folded, maqaf a
//! boundary (W11). So a reader who selects `וַיֹּאמֶר` and asks for a concordance is
//! answered about `ויאמר`, and the two are reported separately. That is not pedantry:
//! it is the difference between *this pointed word, these three places* and *this
//! word however it is spelled, these nine hundred*, and it is the same distinction
//! [`crate::mekoros::Found::as_typed`] makes for phrases.
//!
//! # Address order
//!
//! Places come back in [`SegmentId`] order — reading order within a work
//! (`girsa_corpus::segment` says why path order would put siman 10 before siman 9).
//! A reader walking a word through the shelf is going somewhere; ordering by score
//! would have them jump about, and ordering by the index's own insert order would
//! make the list change when the index was rebuilt.

use girsa_corpus::segment::SegmentId;

use crate::bar::{Answer, Bar, Results};
use crate::chips::Chips;
use crate::index::Paging;
use crate::scope::Scope;
use crate::torat_emet::Together;
use crate::Mode;

/// How many places an answer lists when the asker did not name a number.
///
/// Five hundred is a scroll rather than a dump, and it is far above what any word
/// a reader asks a concordance about actually needs: the corpus's common words
/// (`את`, `ויאמר`) run to the tens of thousands, which is not a list anybody reads
/// — and it is exactly those words whose count is the interesting part. The total
/// travels beside the places so the count is never lost to the bound.
pub const AT_MOST: usize = 500;

/// What the asker will accept in an answer.
#[derive(Debug, Clone, Default)]
pub struct Asking {
    /// Where to look, when it is not the whole shelf.
    ///
    /// The pane's concordance and the shelf-wide one are the same question with
    /// one chip different (spec.md §9.8), and this is that chip.
    pub scope: Option<Scope>,
    /// How many places to list. Zero means [`AT_MOST`].
    pub at_most: usize,
    /// How many places, in reading order, come before the first one listed.
    ///
    /// Zero is the start. The answer to *and the rest?* is the same ask again
    /// from [`Found::next`], and the stretches laid end to end are every place
    /// once.
    pub from: usize,
}

impl Asking {
    /// The bound this ask resolves to.
    #[must_use]
    pub fn bound(&self) -> usize {
        if self.at_most == 0 {
            AT_MOST
        } else {
            self.at_most
        }
    }
}

/// One place the form is said.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Place {
    /// The permanent name — what a landing opens and what a citation carries.
    pub id: SegmentId,
    pub work: String,
    /// What the shelf calls this sefer, so a list of forty places can say which
    /// seforim they are in without the window holding a catalogue of its own.
    pub he_title: String,
    /// The words around the match, the match in `[brackets]` — one renderer,
    /// [`crate::snippet::of`], windowed on the match (see its own note for why
    /// there is only one).
    pub shown: String,
    /// How long the whole segment is, so `shown` is a window into something sized.
    pub characters: usize,
    /// Where the form sits in the segment **as printed**: byte spans, the same
    /// currency [`crate::bar::Marker::marks`] speaks.
    ///
    /// Not derived from `shown`: that string has brackets added and characters
    /// dropped, so offsets into it are offsets into a rendering and not into the
    /// sefer. These are the marks `Marker` produced, which are what the pane
    /// highlights when it lands — the acceptance of #48 is that a concordance hit
    /// is never a bare jump to a verse with no position.
    pub marks: Vec<(usize, usize)>,
    /// The segment as printed — what [`Place::marks`] are offsets into.
    ///
    /// For a caller that **draws** the place rather than printing it. `shown`
    /// is a rendering: brackets added, a window cut by characters. A window
    /// that wants the match in a run of its own cannot get that back out of
    /// the string — the corpus is full of square brackets that are not marks —
    /// and a second cut of the same segment made somewhere else would be a
    /// second answer to *which words are these*. So the text rides along and
    /// the marks stay true of it.
    ///
    /// Not serialized: a program reading the answer has `shown`, and five
    /// hundred whole segments is not what it asked for.
    #[serde(skip)]
    pub text: String,
}

/// What the shelf has to say about a form.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Found {
    /// The form as the reader wrote it.
    pub form: String,
    /// The form the index was asked about: the normalized one.
    pub indexed: String,
    /// Every place it is said, not only the ones listed.
    pub total: usize,
    /// How many seforim the **total** is spread over — counted over the whole
    /// result set, not over the places listed.
    ///
    /// It came from the listed places first, and on the real shelf that said
    /// *975 places in 5 seforim* while listing five of them: the bound was
    /// recomputing a fact about a set it had cut. The facet column already counts
    /// per sefer over everything (`Results::facets`, built from the same query the
    /// hits came from), so the number is taken from there.
    pub seforim: usize,
    /// How many places, in reading order, come before the first one in
    /// [`Found::places`] — [`Asking::from`], handed back.
    pub from: usize,
    /// How many places are in [`Found::places`].
    pub shown: usize,
    /// The places, in reading order: the `shown` of them that follow the first
    /// `from`, with none left out between.
    pub places: Vec<Place>,
}

impl Found {
    /// Whether the list is shorter than the count — the one thing a bounded list
    /// must never be quiet about.
    #[must_use]
    pub fn is_cut(&self) -> bool {
        self.shown < self.total
    }

    /// Where the stretch after this one starts, when there is one.
    ///
    /// `None` at the end, and also when a stretch came back empty short of the
    /// count — an index that changed under the walk — because a caller told to
    /// ask again from the same place would ask forever.
    #[must_use]
    pub fn next(&self) -> Option<usize> {
        let after = self.from + self.shown;
        (self.shown > 0 && after < self.total).then_some(after)
    }

    /// Whether the reader typed the form the index holds.
    ///
    /// `false` when nikud, a final letter or gershayim were folded away, which is
    /// the difference between *these places* and *these places, for that word*.
    #[must_use]
    pub fn as_typed(&self) -> bool {
        self.form == self.indexed
    }

    /// The count, in the language this crate's sentences are written in.
    ///
    /// The window has its own words (`say.ts`); this is for the two callers that
    /// print: `girsa-index concordance` and whatever comes next.
    #[must_use]
    pub fn describe(&self) -> String {
        if self.total == 0 {
            return if self.as_typed() {
                "אין בשום ספר".to_string()
            } else {
                format!("אין בשום ספר בצורה ״{}״", self.indexed)
            };
        }
        let where_ = if self.total == 1 {
            "במקום אחד".to_string()
        } else {
            format!("ב־{} מקומות", self.total)
        };
        let seforim = match self.seforim {
            0 => String::new(),
            1 => "בספר אחד".to_string(),
            n => format!("ב־{n} ספרים"),
        };
        let mut said = if seforim.is_empty() {
            where_
        } else {
            format!("{where_} {seforim}")
        };
        if !self.as_typed() {
            said.push_str(&format!(" — לפי ״{}״", self.indexed));
        }
        if self.is_cut() {
            if self.from == 0 {
                said.push_str(&format!(" (מוצגים {})", self.shown));
            } else if self.shown == 1 {
                // Which place, counted from one the way a reader counts.
                said.push_str(&format!(" (מוצג {})", self.from + 1));
            } else {
                // Which stretch, the same way.
                said.push_str(&format!(
                    " (מוצגים {}–{})",
                    self.from + 1,
                    self.from + self.shown
                ));
            }
        }
        said
    }
}

/// Why what was asked is not a form.
///
/// A type and not a sentence, because two callers have to tell these apart
/// without reading Hebrew prose: a terminal prints the sentence, and the window
/// looks its own up by name (`girsa_app::trouble`) — *you have not highlighted
/// anything* and *that is a phrase* send a reader to two different places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotAForm {
    /// Nothing was asked: no words, or nothing but marks and punctuation.
    Nothing,
    /// A phrase. This many words, where a form is one.
    Words(usize),
}

impl std::fmt::Display for NotAForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Nothing => f.write_str("אין מה לחפש — קונקורדנציה היא מילה אחת"),
            Self::Words(words) => write!(
                f,
                "קונקורדנציה היא מילה אחת, וזו {words} מילים — לביטוי יש `find` ו־`where-from`"
            ),
        }
    }
}

/// The one form these words are, as the index holds it.
///
/// **The words, not the string.** The split is the same rule the index was
/// built under, so `בית־המקדש` is two words here for the same reason it is two
/// terms in the index. Words whose token count is not one are a phrase, and
/// phrases have their own two commands.
///
/// Its own function because the question is asked before there is an index to
/// ask: the page marks every place a form stands in the sefer in front of the
/// reader (`girsa_app::inside::said`), which needs no index at all, and it has
/// to be the same form the list beside it was asked about.
///
/// # Errors
///
/// [`NotAForm`], saying which way it is not one.
pub fn one_form(asked: &str) -> Result<String, NotAForm> {
    // Counted by walking and not by collecting — `prohibitions.test.mjs` has the
    // rule and `tokenizer.rs` the reason: a span rule that collects its words is a
    // span rule that allocates one string per token of a 1.27M-character segment.
    // Nothing here needs the words themselves, only how many there are.
    let mut words = 0usize;
    girsa_hebrew::for_each_token(asked, |word, _from, _to| {
        if !word.is_empty() {
            words += 1;
        }
    });
    match words {
        0 => Err(NotAForm::Nothing),
        1 => Ok(girsa_hebrew::normalize(asked)),
        more => Err(NotAForm::Words(more)),
    }
}

/// Every place the shelf says this form — a stretch of them, in reading order.
///
/// # Why a stretch is cut by sefer and not by the search's pages
///
/// The first version of this took its bound off the bar's pages and sorted
/// what came back. The bar's pages are **ranked**, so that was the five hundred
/// highest-scoring places put in reading order: a list with holes in it under a
/// header that said *does not rank*, and no way to the places it had left out.
/// Asked for two of five places it listed the first and the fifth.
///
/// Reading order is the sefer's slug and then the place's ordinal
/// ([`SegmentId`]'s `Ord`), and the index can sort neither — the id is stored,
/// not a column. What it can do is count per sefer over the whole set, which
/// the facets already ask for. So the seforim are walked in order by their
/// counts, the ones that fall wholly before the stretch are stepped over
/// without being read, and only a sefer the stretch runs through has its places
/// fetched — all of them, sorted, and then cut. What that costs follows the
/// seforim on the page being drawn and not the word's count on the shelf.
///
/// # Errors
///
/// If the form is empty, or is more than one word — a concordance is a form, and
/// the sentence says which two commands answer sentences instead.
pub fn concordance(bar: &Bar, form: &str, asking: Asking) -> Result<Found, String> {
    let form = form.trim();
    let indexed = one_form(form).map_err(|not| not.to_string())?;

    let scope = asking.scope.clone().unwrap_or_else(Scope::everything);
    // The whole set, counted: how many places, and how many in each sefer. One
    // hit is asked for and thrown away; the counts are what this is for.
    let counted = said_in(bar, form, &scope, 1)?;
    let total = counted.total;
    // Over the whole set, from the facet column — see `Found::seforim` for
    // what it said when this was counted from the places listed.
    let seforim = counted.facets.sefer.len();
    // Slug order is `SegmentId`'s order across works, so walking the seforim
    // this way and each sefer's places by id is walking the ids in order.
    let mut by_sefer: Vec<(&str, usize)> = counted
        .facets
        .sefer
        .iter()
        .map(|row| (row.key.as_str(), row.count))
        .collect();
    by_sefer.sort_unstable();

    let from = asking.from.min(total);
    let until = from.saturating_add(asking.bound()).min(total);
    let mut places: Vec<Place> = Vec::with_capacity(until - from);
    // How many places are in the seforim already walked past.
    let mut before = 0usize;
    for (slug, count) in by_sefer {
        if before >= until {
            break;
        }
        let after = before + count;
        if after > from {
            let here = every_place_in(bar, form, &scope, slug, count)?;
            // In this sefer's own numbering. Clamped to what came back: a
            // sefer that answered short of its count is an index that moved
            // under the walk, and a stretch that is short is the honest
            // answer to that — never an index out of range.
            let first = from.saturating_sub(before).min(here.len());
            let last = (until - before).min(here.len());
            places.extend(here.into_iter().take(last).skip(first));
        }
        before = after;
    }

    Ok(Found {
        form: form.to_string(),
        indexed,
        total,
        seforim,
        from,
        shown: places.len(),
        places,
    })
}

/// One ask of the bar for this form: the literal mode, one token, this scope.
fn said_in(bar: &Bar, form: &str, scope: &Scope, size: usize) -> Result<Box<Results>, String> {
    let chips = Chips {
        mode: Mode::ToratEmet,
        // One token, so *all of them anywhere* and *all of them in order* are the
        // same query; phrase keeps this function from acquiring a second meaning
        // the day a token stops being one token.
        together: Together::Phrase,
        scope: scope.clone(),
        ..Chips::default()
    };
    match bar.ask(
        form,
        &chips,
        Paging { from: 0, size },
        &girsa_ref::resolve::Context::default(),
    ) {
        Answer::Segments { results, .. } => Ok(results),
        Answer::Refused(why) => Err(why.said),
        // A citation or an instrument answer cannot come back from these
        // chips; carrying them as "nothing" would be a lie about the form.
        other => Err(format!("{other:?}")),
    }
}

/// Every place one sefer says the form, in reading order.
///
/// All of them and not a page of them, because the order wanted is the sefer's
/// and the bar's is its own: the first `n` in reading order can only be cut
/// out of the whole of a sefer's places, sorted. `count` is how many the
/// facets said there are, which is the size to ask for.
fn every_place_in(
    bar: &Bar,
    form: &str,
    scope: &Scope,
    slug: &str,
    count: usize,
) -> Result<Vec<Place>, String> {
    // This sefer and nothing else. The slug came out of the counts taken under
    // `scope`, so the seforim it names are already agreed to; what has to be
    // carried over is the part of a scope that is about a **place** and not a
    // sefer — which links touch it.
    let mut here = Scope::everything().only([slug.to_string()], slug);
    for kind in scope.link_types() {
        here = here.linked(*kind);
    }
    for kind in scope.excluded_link_types() {
        here = here.unlinked(*kind);
    }
    let results = said_in(bar, form, &here, count.max(1))?;
    let title = bar
        .catalogue()
        .facts(slug)
        .map_or_else(|| slug.to_string(), |facts| facts.title.clone());
    let mut places: Vec<Place> = results
        .hits
        .iter()
        .map(|hit| {
            let marks = results.marker.marks(hit);
            Place {
                id: hit.id.clone(),
                work: hit.id.work().to_string(),
                he_title: title.clone(),
                shown: crate::snippet::of(&hit.text, &marks).text,
                characters: hit.text.chars().count(),
                marks,
                text: hit.text.clone(),
            }
        })
        .collect();
    // Reading order, not the index's ranking.
    places.sort_by(|a, b| a.id.cmp(&b.id));
    places.dedup_by(|a, b| a.id == b.id);
    Ok(places)
}
