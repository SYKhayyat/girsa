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
//! | spellings | `קידושין` → `קדשין` | `דבר` → `דיבור` (one pattern, [`crate::spellings`]) |
//! | gershayim | `שו"ע` → `שוע` | `רמבם` → any term spelling it with them |
//! | abbreviations | `שו"ע` → `שולחן ערוך` | and back, the table is symmetric |
//!
//! # Three rungs meet on one word
//!
//! A word wears its prefixes, its spelling and its ending at once —
//! `והכוהנים` is `כהן` with all three. So the three rungs that say what may be
//! put *on* or *in* the typed word are **one** alternative ([`Rule::Shaped`]):
//! the word, in any of its spellings, behind prefixes, in front of an ending,
//! whichever of those the applied rungs allow. Three alternatives would reach
//! `הכהן`, `כוהן` and `כהנים` and miss the word that is all of them, which
//! nobody could predict from three chips.
//!
//! It is also what keeps a phrase askable. Every alternative at a position
//! multiplies the exact searches a phrase costs ([`MOST_EXACT_QUERIES`]), and
//! when each spelling was an alternative of its own a word of four letters was
//! eight of them: four words under Smart were 8⁴ and refused, whatever they
//! were.
//!
//! What is taken *off* the typed word stays a word of its own — a peeled stem
//! is a guess (`משה` is not `מ` + `שה`), and putting prefixes and endings back
//! on a guess compounds it. A typed word's own prefix and own ending do come
//! off together, `ובספרים` → `ספר`; nothing is then put on what is left.
//!
//! # An alternative can be more than one word
//!
//! `שו"ע` expands to `שולחן ערוך`, which is two words. So a position in a query
//! is not *a word or a word* but *a word or a run of words*, and the widened
//! query is built from the runs rather than from a rewritten query string. In a
//! proximity search that means a cross product, and a cross product means a
//! ceiling — see [`MOST_EXACT_QUERIES`].

use girsa_hebrew::{variants_with, VariantKind, PREFIX_LETTERS};

use crate::torat_emet::{escape, matches_under, pattern_for, Match, Query, Together};
use crate::{endings, spellings};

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
            // Not `kind.label()`, which for this one is *other forms* — the
            // shared crate's word, and right there, where it is the only
            // widening a reader is offered. On this ladder it is one rung of
            // six, and *other forms* is what the Smart sentence calls all of
            // them together: *"2 match other forms (other forms, other
            // endings)"* opened its own list by repeating its heading. The
            // rung puts prefixes on and takes them off, beside the one that
            // does the same with endings.
            Self::Forms(VariantKind::PrefixPeeled) => "other prefixes",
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
    /// Any term that is this word with what the applied rungs allow put on it
    /// or in it — see [`Shape`].
    Shaped(String, Shape),
    /// Any term that holds a spelling of this word somewhere inside it — the
    /// spellings rung under *contains*.
    Holds(String),
    /// Any term that is this word with geresh or gershayim written into it.
    Punctuated(String),
    /// Any term that is this word with one mistake in it — a letter for one
    /// that sounds like it, or two neighbours the wrong way round. Not a rung
    /// and never reached from one: it is what [`crate::Mode::Mistyped`] asks
    /// ([`Widening::forgiving`]), and it is here because a highlight asks the
    /// same enum whichever mode drew it.
    Mistyped(String),
    /// Any term these letters appear in, in this order, with others between —
    /// the `~קדש` rule (`Match::Letters`), offered as a rung.
    Skeleton(String),
}

/// What may be put on a typed word, or in it: one flag for each of the three
/// rungs that meet on a word.
///
/// With one flag set this is that rung alone, and the typed word itself does
/// not answer it — a prefix at least, an ending at least. With
/// [`Shape::spellings`] set the typed word does answer, because it is one of
/// its own spellings; that changes nothing a reader sees, since the typed
/// word is always the first alternative beside this one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shape {
    /// One to [`MOST_STACKED_PREFIXES`] prefix letters in front.
    pub prefixes: bool,
    /// One ending of [`crate::endings::ENDINGS`] behind.
    pub endings: bool,
    /// Any spelling [`crate::spellings`] allows, in the middle.
    pub spellings: bool,
}

impl Shape {
    /// Whether any rung asked for anything.
    #[must_use]
    pub const fn is_any(self) -> bool {
        self.prefixes || self.endings || self.spellings
    }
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

    /// Any term that is `word` in the given [`Shape`].
    ///
    /// The pattern is the three parts in the order they are written: prefixes,
    /// the word or its spellings, an ending. How many of each is the only
    /// thing that varies, and [`Form::matches`] reads the same three flags.
    fn shaped(word: &str, shape: Shape) -> Self {
        let letters: String = PREFIX_LETTERS
            .iter()
            .map(|c| escape(&c.to_string()))
            .collect();
        let stack = |least: usize| format!("[{letters}]{{{least},{MOST_STACKED_PREFIXES}}}");
        let ending = endings::alternation();
        let plain = escape(word);
        let pattern = match (
            shape.spellings.then(|| spellings::pattern(word)).flatten(),
            shape.prefixes,
            shape.endings,
        ) {
            // Any spelling answers, the typed one among them, so nothing in
            // front and nothing behind is allowed too.
            (Some(core), true, true) => format!("{}{core}{ending}?", stack(0)),
            (Some(core), true, false) => format!("{}{core}", stack(0)),
            (Some(core), false, true) => format!("{core}{ending}?"),
            (Some(core), false, false) => core,
            // Without the spellings the typed word must not answer: that is the
            // typed form's own match. A prefix at least, or an ending at least.
            (None, true, true) => {
                format!("(?:{}{plain}{ending}?|{plain}{ending})", stack(1))
            }
            (None, true, false) => format!("{}{plain}", stack(1)),
            (None, false, _) => format!("{plain}{ending}"),
        };
        // The ellipses sit where the letters go: in right-to-left the leading
        // one renders on the side a prefix is written on, the trailing one on
        // the side of an ending.
        let mut shown = String::new();
        if shape.prefixes {
            shown.push('…');
        }
        shown.push_str(word);
        if shape.endings {
            shown.push('…');
        }
        if shape.spellings {
            shown.push_str(" in any spelling");
        }
        Self {
            pattern,
            regex: true,
            rule: Rule::Shaped(word.to_string(), shape),
            shown,
        }
    }

    /// Any term holding a spelling of `word` — the spellings rung under
    /// *contains*.
    fn holding(word: &str, core: &str) -> Self {
        Self {
            pattern: format!(".*{core}.*"),
            regex: true,
            rule: Rule::Holds(word.to_string()),
            shown: format!("{word} in any spelling"),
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
            Rule::Shaped(word, shape) => is_shaped(word, *shape, indexed),
            Rule::Holds(word) => spellings::is_held(word, indexed),
            Rule::Punctuated(word) => bare(indexed) == bare(word),
            Rule::Mistyped(word) => crate::mistyped::is_one_mistake(word, indexed),
            Rule::Skeleton(word) => matches_under(Match::Letters, word, indexed),
        }
    }
}

/// Whether `indexed` is `word` in this [`Shape`] — [`Form::shaped`]'s pattern,
/// in Rust.
fn is_shaped(word: &str, shape: Shape, indexed: &str) -> bool {
    let deepest = if shape.prefixes {
        MOST_STACKED_PREFIXES
    } else {
        0
    };
    // Walk in through the prefixes a letter at a time and ask at each depth,
    // because the word can start at more than one of them: `בבא` is `בב` + `א`
    // and it is `ב` + `בא`.
    let mut rest = indexed;
    for stacked in 0..=deepest {
        // And at each depth, with no ending and with every ending the rest
        // could be said to have.
        let mut cores = vec![(rest, false)];
        if shape.endings {
            cores.extend(
                endings::ENDINGS
                    .iter()
                    .filter_map(|ending| rest.strip_suffix(ending))
                    .map(|core| (core, true)),
            );
        }
        for (core, ended) in cores {
            let is_the_word = if shape.spellings {
                spellings::respells(word, core)
            } else {
                core == word && (stacked > 0 || ended)
            };
            if is_the_word {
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

        // What the applied rungs allow to be put on this word or in it — one
        // alternative for the three of them, added by whichever comes first
        // on the ladder. See "Three rungs meet on one word" above.
        let peeling = self.rungs.contains(&Rung::Forms(VariantKind::PrefixPeeled));
        let shape = Shape {
            prefixes: peeling,
            endings: self.rungs.contains(&Rung::Endings) && endings::inflects(word),
            spellings: self.rungs.contains(&Rung::Forms(VariantKind::KtivSwapped))
                && spellings::has_spellings(word),
        };
        let mut shaped = (matching == Match::Word && shape.is_any())
            .then(|| Alternative::single(Form::shaped(word, shape)));

        for rung in &self.rungs {
            match rung {
                Rung::Forms(VariantKind::KtivSwapped) => {
                    // Under `Match::Word` the spellings are in the shape.
                    // Under the other two they are what that operator makes
                    // of the same rule.
                    match matching {
                        Match::Word => {}
                        Match::Contains => {
                            if let Some(core) = spellings::pattern(word) {
                                push(Alternative::single(Form::holding(word, &core)));
                            }
                        }
                        Match::Letters => {
                            if let Some(lean) = spellings::leanest(word) {
                                push(Alternative::of(matching, std::slice::from_ref(&lean)));
                            }
                        }
                    }
                }
                Rung::Forms(kind) => {
                    for form in variants_with(word, &[*kind]).forms_of_kind(*kind) {
                        let words: Vec<String> = girsa_hebrew::normalize(form)
                            .split_whitespace()
                            .map(str::to_string)
                            .collect();
                        if !words.is_empty() {
                            push(Alternative::of(matching, &words));
                        }
                    }
                    // The other direction — a longer word on the page from a
                    // shorter one typed. Only under `Match::Word`: `contains`
                    // and `letters` already reach inside longer words, so
                    // adding it would be a chip that changes nothing, and an
                    // inert chip is a lie about what the engine can do.
                    if *kind == VariantKind::GershayimDropped
                        && matching == Match::Word
                        && !word.contains('"')
                        && !word.contains('\'')
                    {
                        push(Alternative::single(Form::punctuated(word)));
                    }
                }
                Rung::Endings => {
                    for stem in endings::taken_off(word) {
                        push(Alternative::of(matching, std::slice::from_ref(&stem)));
                    }
                    // The word's own prefix and its own ending, both off.
                    if peeling {
                        for peeled in girsa_hebrew::peelings(word) {
                            for stem in endings::taken_off(&peeled) {
                                push(Alternative::of(matching, std::slice::from_ref(&stem)));
                            }
                        }
                    }
                }
                _ => continue,
            }
            // Reached only by a rung that widens the word itself, and the
            // three that share the shape are the first three of those on the
            // ladder — so it lands with the first of them that was applied.
            if let Some(shaped) = shaped.take() {
                push(shaped);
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
    /// The words as typed, each allowed **one mistake** — what
    /// [`crate::Mode::Mistyped`] runs.
    ///
    /// Built here and not by [`Widened`], because it is not the ladder: no
    /// rung is applied, none can be combined with it, and `applied` is empty.
    /// It is the same shape — a typed word first, and one more thing it may be
    /// answered by — so the index builds it, counts it and marks it by the
    /// code that does those for a rung.
    ///
    /// One pattern for all of a word's mistakes, so a position is two
    /// alternatives however long the word is.
    #[must_use]
    pub fn forgiving(base: &Query) -> Self {
        let positions = base
            .plan()
            .words
            .iter()
            .map(|word| {
                let mut alternatives =
                    vec![Alternative::of(Match::Word, std::slice::from_ref(word))];
                let mistakes = crate::mistyped::mistakes(word);
                if !mistakes.is_empty() {
                    let every: Vec<String> = mistakes.iter().map(|m| escape(m)).collect();
                    alternatives.push(Alternative::single(Form {
                        pattern: format!("(?:{})", every.join("|")),
                        regex: true,
                        rule: Rule::Mistyped(word.clone()),
                        shown: format!("{word} with one letter mistaken"),
                    }));
                }
                Position {
                    typed: word.clone(),
                    alternatives,
                }
            })
            .collect();
        Self {
            applied: Vec::new(),
            positions,
            together: base.shape(),
            matching: Match::Word,
            base: base.shape(),
        }
    }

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
pub struct Unpriced {
    pub rung: Rung,
    /// By name as well as in a sentence, for the reader that is not a
    /// terminal: see [`crate::refusal::Why`].
    pub why: crate::refusal::Refusal,
}

/// Everything the ladder has to say about one literal query.
#[derive(Debug, Clone, Default)]
pub struct Offers {
    /// The rungs worth showing, in ladder order, each with a count above zero.
    pub offers: Vec<Offer>,
    /// The rungs that could not be priced.
    pub refused: Vec<Unpriced>,
    /// The rungs spec.md §9.6 names that are not built (§9.4).
    pub deferred: Vec<Rung>,
    /// What [`crate::Mode::Mistyped`] would find for these words — **not a
    /// rung**, and beside them for one reason: a misspelled word is a zero in
    /// the literal mode and a zero on every rung, and a row of offers that
    /// said nothing about it would leave the reader at the bare zero §9.6 is
    /// named against, with nothing on screen to say a mode for it exists.
    ///
    /// Priced like a rung — before the click, by the query the click runs —
    /// and taken differently: it sets the mode. `None` when it was not asked,
    /// which is whenever the literal search found something or the reader is
    /// not asking for whole words; `Err` when it could not be counted.
    pub mistyped: Option<Result<usize, crate::refusal::Refusal>>,
}

impl Offers {
    /// Whether there is anything at all to show the reader.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.offers.is_empty()
            && self.refused.is_empty()
            && matches!(self.mistyped, None | Some(Ok(0)))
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

    const PREFIXES: Shape = Shape {
        prefixes: true,
        endings: false,
        spellings: false,
    };
    const ENDINGS: Shape = Shape {
        prefixes: false,
        endings: true,
        spellings: false,
    };
    const BOTH: Shape = Shape {
        prefixes: true,
        endings: true,
        spellings: false,
    };
    const ALL_THREE: Shape = Shape {
        prefixes: true,
        endings: true,
        spellings: true,
    };

    #[test]
    fn the_prefix_rule_and_the_prefix_pattern_agree() {
        // The regex goes to tantivy and the rule does the highlighting. If they
        // disagree, a hit is marked on a word that did not match it.
        let form = Form::shaped("מלכ", PREFIXES);
        assert_eq!(form.pattern, "[והבכלמשד]{1,4}מלכ");
        assert!(form.matches(Match::Word, "וכשהמלכ"));
        assert!(form.matches(Match::Word, "המלכ"));
        assert!(!form.matches(Match::Word, "מלכ"), "one prefix at least");
        assert!(!form.matches(Match::Word, "אמלכ"), "א is not a prefix");
        assert!(
            !form.matches(Match::Word, "והוכשהמלכ"),
            "five is past the stack"
        );
        assert!(!form.matches(Match::Word, "המלכימ"), "and no ending");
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
        let form = Form::shaped("כתב", ENDINGS);
        assert!(form.pattern.starts_with("כתב(?:"));
        assert!(form.matches(Match::Word, "כתבו"));
        assert!(form.matches(Match::Word, "כתבתי"));
        assert!(!form.matches(Match::Word, "כתב"), "one ending at least");
        assert!(!form.matches(Match::Word, "שכתבו"), "nothing in front");
        assert!(!form.matches(Match::Word, "כתבר"), "ר is not an ending");
    }

    #[test]
    fn a_prefix_or_an_ending_or_both_and_never_neither() {
        let form = Form::shaped("כתב", BOTH);
        assert!(form.matches(Match::Word, "שכתב"), "a prefix");
        assert!(form.matches(Match::Word, "כתבו"), "an ending");
        assert!(form.matches(Match::Word, "וכשכתבתי"), "both");
        assert!(
            !form.matches(Match::Word, "כתב"),
            "the bare word is the typed form's"
        );
        assert!(!form.matches(Match::Word, "נכתבו"), "נ is not a prefix");
        assert!(!form.matches(Match::Word, "שכתבר"), "ר is not an ending");
        assert!(!form.matches(Match::Word, "שכותב"), "and no other spelling");
        assert!(
            !form.matches(Match::Word, "והוכשכתב"),
            "five is past the stack"
        );
        // The word can begin at more than one depth, and the rule has to try
        // each: `בבא` is `בב` + `א` as well as `ב` + `בא`.
        assert!(Form::shaped("בב", BOTH).matches(Match::Word, "בבא"));
        assert!(Form::shaped("בא", BOTH).matches(Match::Word, "בבא"));
    }

    #[test]
    fn with_the_spellings_the_word_is_any_of_them_in_the_same_places() {
        let form = Form::shaped("כהנ", ALL_THREE);
        assert!(form.matches(Match::Word, "והכוהנימ"), "all three");
        assert!(form.matches(Match::Word, "כוהנ"), "a spelling alone");
        assert!(form.matches(Match::Word, "הכהנ"), "a prefix alone");
        assert!(form.matches(Match::Word, "כהנימ"), "an ending alone");
        assert!(
            form.matches(Match::Word, "כהנ"),
            "the typed word is one of its own spellings"
        );
        assert!(!form.matches(Match::Word, "אכוהנ"), "א is not a prefix");
        assert!(!form.matches(Match::Word, "כהמ"), "another letter");
    }

    #[test]
    fn the_three_rungs_that_meet_on_a_word_are_one_alternative() {
        let shapes = |rungs: &[Rung]| -> Vec<Shape> {
            Widened::new(Query::new("כתב"), rungs.iter().copied())
                .widening()
                .positions[0]
                .alternatives
                .iter()
                .flat_map(|a| a.forms.iter())
                .filter_map(|f| match &f.rule {
                    Rule::Shaped(_, shape) => Some(*shape),
                    _ => None,
                })
                .collect()
        };
        let prefixes = Rung::Forms(VariantKind::PrefixPeeled);
        let spellings = Rung::Forms(VariantKind::KtivSwapped);
        assert_eq!(shapes(&[prefixes]), [PREFIXES]);
        assert_eq!(shapes(&[Rung::Endings]), [ENDINGS]);
        assert_eq!(shapes(&[prefixes, Rung::Endings]), [BOTH]);
        assert_eq!(
            shapes(&[prefixes, Rung::Endings, spellings]),
            [ALL_THREE],
            "three rungs, one alternative"
        );
        assert!(shapes(&[Rung::Skeleton, Rung::Proximity]).is_empty());
    }

    #[test]
    fn a_word_endings_do_not_go_on_keeps_its_prefix_alternative() {
        // `שו"ע` under all three: it has no endings and no spellings, so the
        // prefix rung is what it was — `בשו"ע` is still reached.
        let all = Widened::new(
            Query::new("שו\"ע"),
            [
                Rung::Forms(VariantKind::PrefixPeeled),
                Rung::Endings,
                Rung::Forms(VariantKind::KtivSwapped),
            ],
        )
        .widening();
        assert!(all.positions[0]
            .alternatives
            .iter()
            .any(|a| a.forms[0].rule == Rule::Shaped("שו\"ע".to_string(), PREFIXES)));
    }

    #[test]
    fn a_words_own_prefix_and_own_ending_come_off_together() {
        let both = Widened::new(
            Query::new("ובספרים"),
            [Rung::Forms(VariantKind::PrefixPeeled), Rung::Endings],
        )
        .widening();
        let shown: Vec<&str> = both.positions[0]
            .alternatives
            .iter()
            .map(|a| a.shown.as_str())
            .collect();
        for wanted in ["בספרימ", "ספרימ", "ובספר", "בספר", "ספר"] {
            assert!(shown.contains(&wanted), "{wanted} is not among {shown:?}");
        }
        // And nothing under the floor: `פרימ` is peeled, `פר` is not offered.
        assert!(!shown.contains(&"פר"), "{shown:?}");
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
