//! The relaxation ladder (BUILDER.md W13, spec.md §9.6).
//!
//! Zero results is a bug in the interface, not an answer. But the default mode
//! is the literal one, so the engine **offers** the next step instead of taking
//! it:
//!
//! > *No results for `טרף`.*
//! > *`[try other forms — 7]` `[expand abbreviations — 2]` `[widen to same passage — 19]`*
//!
//! The counts are computed **before** the reader clicks, which is what makes
//! the offer informative on its own: you learn there are seven other forms
//! without leaving the literal mode. One click applies it, and the header then
//! says what changed, reversibly.
//!
//! # The rungs are data, not four call sites that agree today
//!
//! [`Rung::ALL`] is the ladder of §9.6 in order — drop nikud, other forms,
//! root, expand abbreviations, widen proximity. Smart mode climbs it in that
//! order and the offers come back in it, from the one list, so the two cannot
//! drift apart.
//!
//! Two rungs are on the ladder without being offers, and both would be a
//! silent gap if they were simply missing:
//!
//! - **Nikud** is [`Standing::Climbed`] — every mode strips it at index time,
//!   with no toggle (§9.1). Offering it would be offering to do something that
//!   is already done.
//! - **Root** is [`Standing::Deferred`] — §9.4 investigated the candidates and
//!   rejected all of them, because there is no rabbinic-Hebrew-and-Aramaic
//!   analyser to build it on. It is named so a reader is told the rung exists
//!   and is not built, rather than reading a missing chip as *nothing down that
//!   road*.
//!
//! One rung is on the ladder because the engine already owns its match:
//! **Skeleton** offers the `~` rule ([`Match::Letters`]) — the word's own
//! letters, in order, with others between — as the cheap, conservative half of
//! what the root rung was named for. An inflected sibling like `קידוש` answers
//! `קדש`. It is not morphology (§9.4 stands), and it is the one form rung
//! Smart does not apply: the loosest of them, offered when the reader asks
//! rather than folded into the mode that handles everything.
//!
//! # Which direction a rung widens in
//!
//! This is the part that looks done and is not. §9.2's table reads *you type
//! `שבת`, the page says `וּבַשַּׁבָּת`* — the corpus word is the **longer** one, and
//! the index holds it unwidened on purpose (W11). So a rung cannot simply swap
//! the typed word for another word; it has to reach words the typed one is
//! inside of. Each rung therefore offers both directions where they differ:
//!
//! | Rung | Typed long, page short | Typed short, page long |
//! |---|---|---|
//! | prefixes | `ובשבת` → peel to `שבת` | `שבת` → any term `[והבכלמשד]{1,4}שבת` |
//! | endings | `ספרים` → `ספר` | `ספר` → `ספר` and one ending of [`crate::endings::ENDINGS`] |
//! | ktiv | `כוהן` → `כהן` | `כהן` → `כוהן` (both from the same table) |
//! | gershayim | `שו"ע` → `שוע` | `רמבם` → any term spelling it with them |
//! | abbreviations | `שו"ע` → `שולחן ערוך` | and back, the table is symmetric |
//!
//! # Two rungs that meet on one word
//!
//! A word can wear a prefix and an ending at once — `בספרו`, `שכתבתי`. So
//! where the prefix rung and the endings rung are both applied they are
//! **one** alternative, `…ספר…`, which is the typed word behind prefixes, in
//! front of an ending, or both. Two alternatives would reach `בספר` and
//! `ספרו` and miss `בספרו`, which nobody could predict from the two chips.
//! And each alternative at a position multiplies the exact searches a phrase
//! costs ([`MOST_EXACT_QUERIES`]), so one for the pair leaves a widened
//! phrase costing what it did with the prefixes alone.
//!
//! That is the only pair that composes. `כהן` under prefixes and spellings
//! reaches `הכהן` and `כוהן` and not `הכוהן`, and a typed word's own prefix
//! and own ending are each taken off but not both — `ובספרים` reaches `ספרים`
//! and `ובספר`, not `ספר`.
//!
//! # An alternative can be more than one word
//!
//! `שו"ע` expands to `שולחן ערוך`, which is two words. So a position in a query
//! is not *a word or a word* but *a word or a run of words*, and the widened
//! query is built from the runs rather than from a rewritten query string. In a
//! proximity search that means a cross product, and a cross product means a
//! ceiling — see [`MOST_EXACT_QUERIES`].

use girsa_hebrew::{variants_with, VariantKind, PREFIX_LETTERS};

use crate::endings;
use crate::torat_emet::{escape, matches_under, pattern_for, Match, Query, Together};

/// How many prefix letters may be stacked in front of a typed word.
///
/// `וכשהמלך` is four, and four is what the corpus actually stacks. The bound
/// exists because an unbounded `[והבכלמשד]*` in front of a two-letter word is a
/// wildcard, and a wildcard is the opposite of a rung a reader can predict.
pub const MOST_STACKED_PREFIXES: usize = 4;

/// How many exact searches one widened query may be worth.
///
/// Order-free proximity is already the union over orderings (W12); widening
/// multiplies that by the combinations of the words' forms. Past this the query
/// is **refused**, not sampled — running some of the combinations and calling
/// the result an answer is precisely what this mode exists not to do.
pub const MOST_EXACT_QUERIES: usize = 1024;

/// One rung of the relaxation ladder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rung {
    /// Nikud and te'amim off. Climbed at index time, in every mode (§9.1).
    Nikud,
    /// Other surface forms of the same word — one rung per transformation, so
    /// the reader can take the one they meant.
    Forms(VariantKind),
    /// The same word with an **ending** — `כתב` → `כתבו`, `ספר` → `ספרים` —
    /// and a typed word with its own ending taken off, `ספרים` → `ספר`.
    ///
    /// A closed table and three floors ([`crate::endings`]), not morphology
    /// (§9.4 stands). It is not a `Forms(VariantKind)` because that list is
    /// `girsa-hebrew`'s, shared with Ksav, and a rung that only a search
    /// engine asks for is not a reason to break a shared crate's version.
    Endings,
    /// The word as a **consonant skeleton** — its letters, in this order, with
    /// others between (`Match::Letters`, the `~` rule). The cheap, conservative
    /// half of what the root rung was named for (§9.4): not morphology, but a
    /// containment match the engine already owns, so an inflected sibling like
    /// `קידוש` answers `קדש`. The one form rung that is **offered, never
    /// applied by Smart**: it reaches far looser than the variant table does,
    /// and a mode that applies every form rung would flood a phrase with it.
    Skeleton,
    /// Every form of a root. Named by §9.6, deferred by §9.4.
    Root,
    /// From a phrase or a proximity to the whole passage.
    Proximity,
}

impl Rung {
    /// Every rung, in the order spec.md §9.6 sets out.
    ///
    /// `Endings` sits beside the prefixes — the two things put *on* a word,
    /// before anything done to its letters. `Skeleton` sits with the other
    /// form rungs, after the respellings and before the root: it is still
    /// *what spelling counts as this word*, just the loosest of them.
    ///
    /// Note where abbreviations sit: **after** the root rung, not with the
    /// other form rungs. That is the spec's order and it is deliberate —
    /// expanding `שו"ע` into `שולחן ערוך` changes what the query is *about*
    /// far more than respelling a word does.
    pub const ALL: [Self; 9] = [
        Self::Nikud,
        Self::Forms(VariantKind::PrefixPeeled),
        Self::Endings,
        Self::Forms(VariantKind::KtivSwapped),
        Self::Forms(VariantKind::GershayimDropped),
        Self::Skeleton,
        Self::Root,
        Self::Forms(VariantKind::AbbreviationExpanded),
        Self::Proximity,
    ];

    /// Whether this rung can be offered, and if not, why not.
    #[must_use]
    pub const fn standing(self) -> Standing {
        match self {
            Self::Nikud => Standing::Climbed,
            Self::Endings | Self::Skeleton | Self::Forms(_) | Self::Proximity => Standing::Ready,
            Self::Root => Standing::Deferred(
                "there is no rabbinic-Hebrew-and-Aramaic morphological analyser to build it on \
                 (spec.md §9.4)",
            ),
        }
    }

    /// How this rung is named on its chip.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Nikud => "drop nikud",
            Self::Forms(kind) => kind.label(),
            Self::Endings => "other endings",
            Self::Skeleton => "its letters, in order",
            Self::Root => "match the root",
            Self::Proximity => "widen to the same passage",
        }
    }

    /// The name this rung travels under — on a command line, and between the
    /// window and the engine.
    ///
    /// One naming, in one place. A chip that said `prefixes` while the flag
    /// that applied it was called something else would be two vocabularies for
    /// one ladder, and the second one to be edited would quietly stop matching.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nikud => "nikud",
            Self::Forms(VariantKind::PrefixPeeled) => "prefixes",
            Self::Forms(VariantKind::KtivSwapped) => "spellings",
            Self::Forms(VariantKind::GershayimDropped) => "gershayim",
            Self::Forms(VariantKind::AbbreviationExpanded) => "abbreviations",
            Self::Endings => "endings",
            Self::Skeleton => "skeleton",
            Self::Root => "root",
            Self::Proximity => "proximity",
        }
    }

    /// A rung by that name, or nothing. Never a nearest match.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rung| rung.name() == name)
    }

    /// Where this rung sits on the ladder. Used to keep offers in order.
    #[must_use]
    pub fn height(self) -> usize {
        Self::ALL
            .iter()
            .position(|r| *r == self)
            .unwrap_or(usize::MAX)
    }
}

/// Whether a rung is available, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Already climbed, in every mode, before any search runs.
    Climbed,
    /// A rung that can be offered and applied.
    Ready,
    /// On the ladder by name and not built. The reason is shown, not hidden.
    Deferred(&'static str),
}

/// What one alternative word is matched by.
///
/// A rule rather than a bare pattern, because a highlight has to agree with the
/// search exactly and a regex cannot be asked *did you match this word*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    /// This word, under the query's own [`Match`] rule.
    Word(String),
    /// Any term that is this word behind up to [`MOST_STACKED_PREFIXES`]
    /// prefix letters.
    Prefixed(String),
    /// Any term that is this word followed by one ending of
    /// [`crate::endings::ENDINGS`].
    Ended(String),
    /// Any term that is this word behind prefixes, in front of an ending, or
    /// both — what [`Rule::Prefixed`] and [`Rule::Ended`] are when both rungs
    /// are applied. Never the bare word: that is the typed form's own match.
    Affixed(String),
    /// Any term that is this word with geresh or gershayim written into it.
    Punctuated(String),
    /// Any term these letters appear in, in this order, with others between —
    /// the `~קדש` rule (`Match::Letters`), offered as a rung.
    Skeleton(String),
}

/// One word the index may be asked for, and the rule it is asked under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    /// What the index is asked: a term, or a regex over whole terms.
    pub pattern: String,
    /// Whether [`Form::pattern`] is a regex.
    pub regex: bool,
    /// The rule, for highlighting — see [`Rule`].
    pub rule: Rule,
    /// What a reader is shown this form as.
    pub shown: String,
}

impl Form {
    /// A plain word, matched under the query's own rule.
    fn word(matching: Match, word: &str) -> Self {
        Self {
            pattern: pattern_for(matching, word),
            regex: matching != Match::Word,
            rule: Rule::Word(word.to_string()),
            shown: word.to_string(),
        }
    }

    /// Any term that is `word` behind stacked prefixes.
    fn prefixed(word: &str) -> Self {
        let letters: String = PREFIX_LETTERS
            .iter()
            .map(|c| escape(&c.to_string()))
            .collect();
        Self {
            pattern: format!("[{letters}]{{1,{MOST_STACKED_PREFIXES}}}{}", escape(word)),
            regex: true,
            rule: Rule::Prefixed(word.to_string()),
            // The ellipsis leads, so in right-to-left it renders on the side a
            // prefix is actually written on.
            shown: format!("…{word}"),
        }
    }

    /// Any term that is `word` and one ending.
    fn ended(word: &str) -> Self {
        Self {
            pattern: format!("{}{}", escape(word), endings::alternation()),
            regex: true,
            rule: Rule::Ended(word.to_string()),
            // The ellipsis trails, so in right-to-left it renders on the side
            // an ending is written on.
            shown: format!("{word}…"),
        }
    }

    /// Any term that is `word` behind stacked prefixes, in front of an ending,
    /// or both.
    ///
    /// Two branches rather than `prefixes? word ending?`, because that would
    /// also match the bare word and a rule that matches what was typed is a
    /// rule that reports the literal hits as its own.
    fn affixed(word: &str) -> Self {
        let letters: String = PREFIX_LETTERS
            .iter()
            .map(|c| escape(&c.to_string()))
            .collect();
        let word_ = escape(word);
        let ending = endings::alternation();
        Self {
            pattern: format!(
                "(?:[{letters}]{{1,{MOST_STACKED_PREFIXES}}}{word_}{ending}?|{word_}{ending})"
            ),
            regex: true,
            rule: Rule::Affixed(word.to_string()),
            shown: format!("…{word}…"),
        }
    }

    /// Any term that is `word` with gershayim written into it.
    fn punctuated(word: &str) -> Self {
        let mut pattern = String::new();
        for (i, c) in word.chars().enumerate() {
            if i > 0 {
                pattern.push_str("[\"']?");
            }
            pattern.push_str(&escape(&c.to_string()));
        }
        Self {
            pattern,
            regex: true,
            rule: Rule::Punctuated(word.to_string()),
            shown: format!("{word} with gershayim"),
        }
    }

    /// Any term the word's own letters appear in, in this order, with others
    /// between — the consonant skeleton, built by the same rule the `~` chip
    /// matches under, so the offer and the chip cannot drift.
    fn skeleton(word: &str) -> Self {
        Self {
            pattern: pattern_for(Match::Letters, word),
            regex: true,
            rule: Rule::Skeleton(word.to_string()),
            shown: "its letters, in order".to_string(),
        }
    }

    /// Whether an indexed word answers this form.
    #[must_use]
    pub fn matches(&self, matching: Match, indexed: &str) -> bool {
        match &self.rule {
            Rule::Word(word) => matches_under(matching, word, indexed),
            Rule::Prefixed(word) => indexed
                .strip_suffix(word.as_str())
                .is_some_and(is_a_stack_of_prefixes),
            Rule::Ended(word) => endings::is_put_on(word, indexed),
            Rule::Affixed(word) => {
                // Walk in through the prefixes a letter at a time and ask at
                // each depth, because the word can start at more than one of
                // them: `בבא` is `בב` + `א`, and it is `ב` + `בא`.
                let mut rest = indexed;
                for stacked in 0..=MOST_STACKED_PREFIXES {
                    if let Some(behind) = rest.strip_prefix(word.as_str()) {
                        let ended = endings::ENDINGS.contains(&behind);
                        if ended || (stacked > 0 && behind.is_empty()) {
                            return true;
                        }
                    }
                    let mut letters = rest.chars();
                    match letters.next() {
                        Some(c) if PREFIX_LETTERS.contains(&c) => rest = letters.as_str(),
                        _ => break,
                    }
                }
                false
            }
            Rule::Punctuated(word) => bare(indexed) == bare(word),
            Rule::Skeleton(word) => matches_under(Match::Letters, word, indexed),
        }
    }
}

/// Whether these letters are one to [`MOST_STACKED_PREFIXES`] prefix letters.
fn is_a_stack_of_prefixes(front: &str) -> bool {
    let stacked = front.chars().count();
    (1..=MOST_STACKED_PREFIXES).contains(&stacked)
        && front.chars().all(|c| PREFIX_LETTERS.contains(&c))
}

/// A word with its geresh and gershayim taken out.
fn bare(word: &str) -> String {
    word.chars().filter(|c| *c != '\'' && *c != '"').collect()
}

/// One thing a position may be answered by: a word, or a run of words an
/// abbreviation expands into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternative {
    /// One entry for a word, several for an expansion, in order.
    pub forms: Vec<Form>,
    /// What a reader is shown this alternative as.
    pub shown: String,
}

impl Alternative {
    fn of(matching: Match, words: &[String]) -> Self {
        Self {
            forms: words.iter().map(|w| Form::word(matching, w)).collect(),
            shown: words.join(" "),
        }
    }

    fn single(form: Form) -> Self {
        Self {
            shown: form.shown.clone(),
            forms: vec![form],
        }
    }
}

/// One typed word, and everything the applied rungs let it be answered by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    /// The word as typed, with its marks off.
    pub typed: String,
    /// What may answer it. The first is always the typed word itself, so a
    /// widened search can never lose a literal hit.
    pub alternatives: Vec<Alternative>,
}

impl Position {
    /// Whether any rung actually gave this position something new.
    #[must_use]
    pub fn was_widened(&self) -> bool {
        self.alternatives.len() > 1
    }
}

/// A literal query with rungs of the ladder applied to it.
///
/// Holds the literal query untouched, so the widening is always reversible:
/// [`Widened::literal`] is the one-click undo of spec.md §9.6.
#[derive(Debug, Clone)]
pub struct Widened {
    base: Query,
    rungs: Vec<Rung>,
}

impl Widened {
    /// Apply these rungs to this query.
    ///
    /// Rungs that are not [`Standing::Ready`] are dropped, and the rest are put
    /// into ladder order and deduplicated — so a caller cannot produce a
    /// widening whose reported order differs from the order it was built in.
    #[must_use]
    pub fn new(base: Query, rungs: impl IntoIterator<Item = Rung>) -> Self {
        let mut kept: Vec<Rung> = Vec::new();
        for rung in rungs {
            if rung.standing() == Standing::Ready && !kept.contains(&rung) {
                kept.push(rung);
            }
        }
        kept.sort_by_key(|r| r.height());
        Self { base, rungs: kept }
    }

    /// The literal query this was widened from — the undo.
    #[must_use]
    pub fn literal(&self) -> &Query {
        &self.base
    }

    /// The rungs applied, in ladder order.
    #[must_use]
    pub fn rungs(&self) -> &[Rung] {
        &self.rungs
    }

    /// Exactly what the index will be asked.
    #[must_use]
    pub fn widening(&self) -> Widening {
        let plan = self.base.plan();
        let matching = self.base.matching_kind();
        let positions = plan
            .words
            .iter()
            .map(|word| self.position(matching, word))
            .collect();
        let together = if self.rungs.contains(&Rung::Proximity) {
            // One step, to the whole passage: spec.md §9.6's
            // "[widen to same passage — 19]". Half-steps through intermediate
            // distances would be more rungs than the spec has, each one a chip
            // whose difference from the last a reader cannot predict.
            Together::Anywhere
        } else {
            self.base.shape()
        };
        Widening {
            applied: self.rungs.clone(),
            positions,
            together,
            matching,
            base: self.base.shape(),
        }
    }

    /// One typed word, widened.
    fn position(&self, matching: Match, word: &str) -> Position {
        let mut alternatives = vec![Alternative::of(
            matching,
            std::slice::from_ref(&word.to_string()),
        )];
        let mut push = |alternative: Alternative| {
            if !alternatives.iter().any(|a| a.forms == alternative.forms) {
                alternatives.push(alternative);
            }
        };

        // Whether the typed word is one endings go on, and whether they are to
        // be: read once, because the prefix rung needs to know too.
        let ends = self.rungs.contains(&Rung::Endings) && endings::inflects(word);

        for rung in &self.rungs {
            let kind = match rung {
                Rung::Forms(kind) => kind,
                Rung::Endings => {
                    for stem in endings::taken_off(word) {
                        push(Alternative::of(matching, std::slice::from_ref(&stem)));
                    }
                    // Putting one on, under `Match::Word` only — the same
                    // ruling as the prefixes below. And only where the prefix
                    // rung has not already carried it: see `Form::affixed`.
                    if ends
                        && matching == Match::Word
                        && !self.rungs.contains(&Rung::Forms(VariantKind::PrefixPeeled))
                    {
                        push(Alternative::single(Form::ended(word)));
                    }
                    continue;
                }
                _ => continue,
            };
            for form in variants_with(word, &[*kind]).forms_of_kind(*kind) {
                let words: Vec<String> = girsa_hebrew::normalize(form)
                    .split_whitespace()
                    .map(str::to_string)
                    .collect();
                if !words.is_empty() {
                    push(Alternative::of(matching, &words));
                }
            }

            // The other direction — reaching a longer word on the page from a
            // shorter one typed. Only under `Match::Word`: `contains` and
            // `letters` already reach inside longer words, so adding these
            // would be a chip that changes nothing, and an inert chip is a lie
            // about what the engine can do.
            if matching != Match::Word {
                continue;
            }
            match kind {
                VariantKind::PrefixPeeled if ends => {
                    push(Alternative::single(Form::affixed(word)));
                }
                VariantKind::PrefixPeeled => push(Alternative::single(Form::prefixed(word))),
                VariantKind::GershayimDropped if !word.contains('"') && !word.contains('\'') => {
                    push(Alternative::single(Form::punctuated(word)));
                }
                _ => {}
            }
        }

        // The consonant skeleton: the word's own letters, in order, with others
        // between — the `~` rule offered as a rung. Only where the query's own
        // rule does not already go there: a `Letters` query *is* the skeleton,
        // so a rung that offers it would be an inert chip under it. It is the
        // loosest of the form rungs, so it is deliberately not in Smart's
        // baseline — see [`Rung::Skeleton`].
        if matching != Match::Letters && self.rungs.contains(&Rung::Skeleton) {
            push(Alternative::single(Form::skeleton(word)));
        }

        Position {
            typed: word.to_string(),
            alternatives,
        }
    }
}

/// What a widened search actually ran — the header's source of truth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Widening {
    /// The rungs applied, in ladder order.
    pub applied: Vec<Rung>,
    /// One per typed word.
    pub positions: Vec<Position>,
    /// How the words relate, after any proximity rung.
    pub together: Together,
    /// How each word is matched. Unchanged by the ladder.
    pub matching: Match,
    /// How the words related *before* any proximity rung, so the header can say
    /// what changed rather than only what is.
    pub base: Together,
}

impl Widening {
    /// Whether this widening asks for anything the literal query did not.
    ///
    /// A rung that changes nothing must not be shown, applied or counted: the
    /// reader would click it, see the same results, and learn that the chips
    /// are decoration.
    #[must_use]
    pub fn changes_anything(&self) -> bool {
        self.together != self.base || self.positions.iter().any(Position::was_widened)
    }

    /// How many forms were added beyond the words as typed.
    #[must_use]
    pub fn added_forms(&self) -> usize {
        self.positions
            .iter()
            .map(|p| p.alternatives.len().saturating_sub(1))
            .sum()
    }

    /// Whether an indexed word is one of the forms this widening asked for.
    #[must_use]
    pub fn matches_word(&self, indexed: &str) -> bool {
        self.positions.iter().any(|position| {
            position
                .alternatives
                .iter()
                .any(|alt| alt.forms.iter().any(|f| f.matches(self.matching, indexed)))
        })
    }

    /// A line a result header can show: what was searched for, and what was
    /// done to the query to get there.
    #[must_use]
    pub fn describe(&self) -> String {
        let words: Vec<String> = self
            .positions
            .iter()
            .map(|position| {
                let others: Vec<&str> = position
                    .alternatives
                    .iter()
                    .skip(1)
                    .map(|a| a.shown.as_str())
                    .collect();
                if others.is_empty() {
                    position.typed.clone()
                } else {
                    format!("{} (or {})", position.typed, others.join(", "))
                }
            })
            .collect();
        let where_ = match self.together {
            Together::Anywhere => "anywhere in a segment".to_string(),
            Together::Phrase => "one after the other".to_string(),
            Together::Near { words } => format!("within {words} words of each other"),
        };
        let how: Vec<&str> = self.applied.iter().map(|r| r.label()).collect();
        if how.is_empty() {
            format!("{}, {where_}", words.join(" "))
        } else {
            format!("{}, {where_} — {}", words.join(" "), how.join(", "))
        }
    }
}

/// One rung, priced before the click.
#[derive(Debug, Clone)]
pub struct Offer {
    pub rung: Rung,
    /// How the chip is named.
    pub label: &'static str,
    /// How many results clicking would show. Computed up front, from the same
    /// query clicking would run, so the promise and the result cannot disagree.
    pub count: usize,
    /// What clicking runs.
    pub widened: Widened,
}

/// A rung whose count could not be worked out, and why.
///
/// Named rather than dropped: a missing chip reads as *there is nothing down
/// that road*, which is a different statement from *this could not be checked*.
#[derive(Debug, Clone)]
pub struct Refusal {
    pub rung: Rung,
    pub why: String,
}

/// Everything the ladder has to say about one literal query.
#[derive(Debug, Clone, Default)]
pub struct Offers {
    /// The rungs worth showing, in ladder order, each with a count above zero.
    pub offers: Vec<Offer>,
    /// The rungs that could not be priced.
    pub refused: Vec<Refusal>,
    /// The rungs spec.md §9.6 names that are not built (§9.4).
    pub deferred: Vec<Rung>,
}

impl Offers {
    /// Whether there is anything at all to show the reader.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.offers.is_empty() && self.refused.is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn the_typed_word_is_always_the_first_alternative() {
        // The invariant that makes every rung a widening rather than a swap.
        for typed in ["שבת", "כהנ", "שו\"ע", "מלכ"] {
            let widened = Widened::new(Query::new(typed), Rung::ALL);
            for position in widened.widening().positions {
                assert_eq!(position.alternatives[0].shown, position.typed);
            }
        }
    }

    #[test]
    fn a_query_with_no_rungs_applied_is_still_the_literal_query() {
        // The sibling W13 created and has to close. Before this order, W12's
        // `Plan` *was* what the index was built from, and asserting
        // `plan.patterns == plan.words` proved the literal mode literal. The
        // builder now works from a `Widening`, so that assertion proves nothing
        // unless the two agree — a widening with no rungs has to be the plan,
        // exactly, or W12's promise is being checked against a document rather
        // than against the query that ran.
        for typed in ["מלך", "שו\"ע", "מֵאֵימָתַי קוֹרִין", "יתגבר כארי"]
        {
            for matching in [Match::Word, Match::Contains, Match::Letters] {
                for together in [
                    Together::Anywhere,
                    Together::Phrase,
                    Together::Near { words: 2 },
                ] {
                    let query = Query::new(typed).matching(matching).together(together);
                    let plan = query.plan();
                    let wide = Widened::new(query, []).widening();
                    assert_eq!(wide.together, plan.together);
                    assert_eq!(wide.matching, plan.matching);
                    assert_eq!(wide.positions.len(), plan.words.len());
                    assert!(!wide.changes_anything());
                    for (position, (word, pattern)) in wide
                        .positions
                        .iter()
                        .zip(plan.words.iter().zip(plan.patterns.iter()))
                    {
                        assert_eq!(position.typed, *word);
                        assert_eq!(position.alternatives.len(), 1);
                        assert_eq!(position.alternatives[0].forms.len(), 1);
                        assert_eq!(position.alternatives[0].forms[0].pattern, *pattern);
                    }
                }
            }
        }
    }

    #[test]
    fn a_rung_that_is_not_ready_cannot_be_applied() {
        let widened = Widened::new(Query::new("שבת"), [Rung::Nikud, Rung::Root]);
        assert!(widened.rungs().is_empty());
    }

    #[test]
    fn rungs_come_out_in_ladder_order_however_they_went_in() {
        let widened = Widened::new(
            Query::new("שבת"),
            [
                Rung::Proximity,
                Rung::Forms(VariantKind::AbbreviationExpanded),
                Rung::Forms(VariantKind::PrefixPeeled),
            ],
        );
        assert_eq!(
            widened.rungs(),
            [
                Rung::Forms(VariantKind::PrefixPeeled),
                Rung::Forms(VariantKind::AbbreviationExpanded),
                Rung::Proximity,
            ]
        );
    }

    #[test]
    fn the_prefix_rule_and_the_prefix_pattern_agree() {
        // The regex goes to tantivy and the rule does the highlighting. If they
        // disagree, a hit is marked on a word that did not match it.
        let form = Form::prefixed("מלכ");
        assert!(form.matches(Match::Word, "וכשהמלכ"));
        assert!(form.matches(Match::Word, "המלכ"));
        assert!(!form.matches(Match::Word, "מלכ"), "one prefix at least");
        assert!(!form.matches(Match::Word, "אמלכ"), "א is not a prefix");
        assert!(
            !form.matches(Match::Word, "והוכשהמלכ"),
            "five is past the stack"
        );
    }

    #[test]
    fn the_gershayim_rule_reaches_the_spelling_with_them_in() {
        let form = Form::punctuated("רמבמ");
        assert!(form.matches(Match::Word, "רמב\"מ"));
        assert!(!form.matches(Match::Word, "רמבמא"));
    }

    #[test]
    fn the_skeleton_rule_and_the_skeleton_pattern_agree() {
        // The regex goes to tantivy and the rule does the highlighting. If they
        // disagree, a hit is marked on a word that did not match it.
        let form = Form::skeleton("קדש");
        assert_eq!(form.pattern, ".*ק.*ד.*ש.*");
        assert!(
            form.matches(Match::Word, "קידוש"),
            "a letter between is fine"
        );
        assert!(form.matches(Match::Word, "קודש"));
        assert!(
            !form.matches(Match::Word, "שוקד"),
            "the letters must stay in order"
        );
        assert!(
            !form.matches(Match::Word, "קש"),
            "a missing letter is missing"
        );
    }

    #[test]
    fn the_skeleton_rung_widens_a_word_but_not_a_letters_query() {
        // Under the word rule the skeleton is a real widening; under `Letters`
        // the query already *is* the skeleton, and an inert chip is a lie about
        // what the engine can do — the same ruling as the prefix rung's
        // other-direction half.
        let widened = Widened::new(Query::new("קדש"), [Rung::Skeleton]);
        assert!(widened.widening().changes_anything());
        assert_eq!(widened.widening().added_forms(), 1);

        let inert = Widened::new(Query::new("קדש").matching(Match::Letters), [Rung::Skeleton]);
        assert!(!inert.widening().changes_anything());
    }

    #[test]
    fn the_ending_rule_and_the_ending_pattern_agree() {
        let form = Form::ended("כתב");
        assert!(form.pattern.starts_with("כתב(?:"));
        assert!(form.matches(Match::Word, "כתבו"));
        assert!(form.matches(Match::Word, "כתבתי"));
        assert!(!form.matches(Match::Word, "כתב"), "one ending at least");
        assert!(!form.matches(Match::Word, "שכתבו"), "nothing in front");
        assert!(!form.matches(Match::Word, "כתבר"), "ר is not an ending");
    }

    #[test]
    fn the_affixed_rule_is_a_prefix_or_an_ending_or_both_and_never_neither() {
        let form = Form::affixed("כתב");
        assert!(form.matches(Match::Word, "שכתב"), "a prefix");
        assert!(form.matches(Match::Word, "כתבו"), "an ending");
        assert!(form.matches(Match::Word, "וכשכתבתי"), "both");
        assert!(
            !form.matches(Match::Word, "כתב"),
            "the bare word is the typed form's"
        );
        assert!(!form.matches(Match::Word, "נכתבו"), "נ is not a prefix");
        assert!(!form.matches(Match::Word, "שכתבר"), "ר is not an ending");
        assert!(
            !form.matches(Match::Word, "והוכשכתב"),
            "five is past the stack"
        );
        // The word can begin at more than one depth, and the rule has to try
        // each: `בבא` is `בב` + `א` as well as `ב` + `בא`.
        assert!(Form::affixed("בב").matches(Match::Word, "בבא"));
        assert!(Form::affixed("בא").matches(Match::Word, "בבא"));
    }

    #[test]
    fn prefixes_and_endings_applied_together_are_one_alternative() {
        let both = Widened::new(
            Query::new("כתב"),
            [Rung::Forms(VariantKind::PrefixPeeled), Rung::Endings],
        )
        .widening();
        let rules: Vec<&Rule> = both.positions[0]
            .alternatives
            .iter()
            .flat_map(|a| a.forms.iter().map(|f| &f.rule))
            .collect();
        assert!(rules.iter().any(|r| matches!(r, Rule::Affixed(_))));
        assert!(
            !rules
                .iter()
                .any(|r| matches!(r, Rule::Prefixed(_) | Rule::Ended(_))),
            "the two halves were added beside the whole: {rules:?}"
        );

        // Alone, each is itself.
        let alone = Widened::new(Query::new("כתב"), [Rung::Endings]).widening();
        assert!(alone.positions[0]
            .alternatives
            .iter()
            .any(|a| matches!(a.forms[0].rule, Rule::Ended(_))));
    }

    #[test]
    fn a_word_endings_do_not_go_on_keeps_its_prefix_alternative() {
        // `שו"ע` under both rungs: no endings, so the prefix rung is what it
        // was — `בשו"ע` is still reached.
        let both = Widened::new(
            Query::new("שו\"ע"),
            [Rung::Forms(VariantKind::PrefixPeeled), Rung::Endings],
        )
        .widening();
        assert!(both.positions[0]
            .alternatives
            .iter()
            .any(|a| matches!(a.forms[0].rule, Rule::Prefixed(_))));
    }

    #[test]
    fn a_widening_that_adds_nothing_says_so() {
        // `אמת` starts with no prefix letter, is three plain letters, and is in
        // no abbreviation table. Every form rung leaves it alone.
        let widened = Widened::new(
            Query::new("אמת").matching(Match::Contains),
            [Rung::Forms(VariantKind::PrefixPeeled)],
        );
        assert!(!widened.widening().changes_anything());
    }
}
