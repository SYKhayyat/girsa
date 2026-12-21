//! Where the column beside you goes when you move.
//!
//! This is the whole of BUILDER.md W9's acceptance — *scrolling the Gemara
//! moves the Rashi column to the matching ref* — and it is one question asked
//! over and over: **given a segment of one sefer, which segments of the other
//! one sit against it?**
//!
//! # Three answers, and the third is the important one
//!
//! ```text
//! Place::At(ids)   there, and here is exactly where
//! Place::NoPlace   these two are related and this line has nothing beside it
//! Place::Unrelated nothing joins these two seforim; the column does not move
//! ```
//!
//! Rashi does not comment on every line. A pane that slid to the *nearest*
//! comment would show a reader Rashi on a different line, with the header still
//! naming the line they are on and nothing anywhere saying it had moved. That
//! is BUILDER.md rule 6 — a guess presented as a place — in the one spot a
//! reader would never think to check, so [`Place::NoPlace`] exists and the
//! column stays where it is.
//!
//! # What counts as related
//!
//! Only two things, and neither is a resemblance:
//!
//! 1. **The corpus declares it.** Sefaria's schema for `Rashi on Berakhot`
//!    carries `base_text_titles: [Berakhot]`; 5,436 works say this about
//!    themselves. Once it is declared, the addresses line up by construction —
//!    `Rashi on Berakhot 2a:1:3` is the third comment on `Berakhot 2a:1`, the
//!    base text's address with a level added — and reading that off is reading,
//!    not guessing.
//! 2. **W8 imported an edge** between two of their segments.
//!
//! Two seforim with neither are left alone even though half the corpus is
//! addressed `1:1` and would line up beautifully.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use girsa_corpus::segment::SegmentId;
use girsa_link::store;

use crate::shelf::{address_of, Open};
use girsa_corpus::taxonomy::{self, Stands};

/// What relates two open seforim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    /// The corpus declares one a commentary on the other, and the addresses of
    /// the commentary extend the addresses of its base.
    Declared {
        /// Whether the *following* pane is the commentary. The addresses run
        /// the other way when it is the base text.
        follower_is_commentary: bool,
    },
    /// No declaration, but edges join their segments.
    Linked,
    /// Nothing joins them.
    Unrelated,
}

impl Relation {
    #[must_use]
    pub const fn is_declared(self) -> bool {
        matches!(self, Self::Declared { .. })
    }

    #[must_use]
    pub const fn is_linked(self) -> bool {
        matches!(self, Self::Linked)
    }

    /// Whether the two panes can follow each other at all.
    #[must_use]
    pub const fn can_follow(self) -> bool {
        !matches!(self, Self::Unrelated)
    }
}

/// Where the follower pane belongs.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "ids")]
pub enum Place {
    /// The segments that sit against the leader's, in reading order.
    At(Vec<SegmentId>),
    /// Related, and nothing here. The column stays where it is and says so.
    NoPlace,
    /// Nothing relates the two seforim.
    Unrelated,
}

impl Place {
    /// The first segment to scroll to, if there is one.
    #[must_use]
    pub fn first(&self) -> Option<&SegmentId> {
        match self {
            Self::At(ids) => ids.first(),
            _ => None,
        }
    }

    #[must_use]
    pub fn is_somewhere(&self) -> bool {
        matches!(self, Self::At(ids) if !ids.is_empty())
    }
}

/// What joining two seforim costs, worked out once.
///
/// # Why this is its own type
///
/// [`Beside`] borrows the two `Open`s, which makes it exactly as short-lived as
/// the question being asked — and its doc said *"built once per pair of open
/// panes"* while `moved` in the shell built one **per scroll event**, reading
/// both works' whole shards each time. Berakhot's is 3.4 MB and 21,065 rows.
///
/// A borrowing type cannot be cached, so the part worth caching is separated
/// out: this holds no borrows and depends on nothing that changes while two
/// panes stay open. The corpus shards are the only input, and those move on a
/// re-import.
#[derive(Debug, Clone)]
pub struct Joined {
    how: How,
}

/// The two ways one sefer can be placed against another.
///
/// # The second one was written out by hand in the shell
///
/// `app/src-tauri/src/lib.rs` computed `Place::At`/`NoPlace`/`Unrelated` for a
/// scan itself, in the scroll handler, and **synthesised
/// `Relation::Declared { follower_is_commentary: false }` out of nothing** — a
/// complete parallel implementation of W9's placement rule, with
/// `Beside::between` reached only in the `else` beneath it. A scan open beside a
/// Gemara is exactly the case W9 was accepted on, and it never touched the
/// tested path.
///
/// Both cases are the same rule and W25 says so in as many words: *"a column
/// follows another only when something says the two are the same sefer."* For a
/// text that something is `commentary_on` or an edge; for a photograph it is the
/// reader typing `--of bavli/berakhot`. What differs is where the answer is
/// looked up, which is what this enum is.
#[derive(Debug, Clone)]
enum How {
    /// Declarations and edges — one text against another.
    Text {
        relation: Relation,
        /// Leader segment → follower segments, for whatever edges join the two.
        /// Held even when the relation is declared: an edge is a fact somebody
        /// recorded, and a declared commentary that also has edges should use
        /// them where the addresses have nothing.
        edges: HashMap<SegmentId, Vec<SegmentId>>,
    },
    /// A photograph of the sefer beside it (W25).
    Scan {
        scan: girsa_scan::Scan,
        /// Whether the reader has said this is a scan **of the leader**. A scan
        /// of something else is `Unrelated`, and a scan of the leader that does
        /// not carry this daf is `NoPlace` — which is the distinction W9 built
        /// those two variants for.
        of_leader: bool,
    },
}

impl Joined {
    /// Read the two works' shards and work out how they are joined.
    ///
    /// **The expensive one.** Hold the answer for as long as both panes are on
    /// the same seforim.
    #[must_use]
    pub fn between(leader: &Open, follower: &Open, root: &Path) -> Self {
        let edges = edges_between(root, leader, follower);
        // `taxonomy::settled`, the same predicate `Shelf::companions` and
        // `mefarshim::Marks::of` ask. This asked a narrower one — the
        // `commentary_on` field in either direction — so a mefaresh the corpus
        // places by its shelf, which is most of Otzaria's and the Beit Yosef on
        // the Tur, came back `Linked` rather than `Declared` and the column
        // never fell back to lining up by address. It followed edges or nothing.
        //
        // How many edges join the two is the count `settled` wants for the one
        // case the shelf refuses to guess at, and it is already in hand.
        let joining = edges.values().map(Vec::len).sum::<usize>();
        // And whether the two keep the same order is countable from the same
        // edges — `taxonomy::Keeping`, which is the second thing `settled`
        // refuses to guess at. No cache is needed here: this function already
        // holds every edge joining the two, which is exactly what
        // `girsa-companions` writes down for the menus that do not.
        let (by_leader, by_follower) = keeping(&edges);
        let declared = match taxonomy::settled(&follower.work, &leader.work, joining, by_follower) {
            Stands::On | Stands::Alongside => Some(true),
            _ => match taxonomy::settled(&leader.work, &follower.work, joining, by_leader) {
                Stands::On | Stands::Alongside => Some(false),
                _ => None,
            },
        };

        let relation = match declared {
            Some(follower_is_commentary) => Relation::Declared {
                follower_is_commentary,
            },
            None if edges.is_empty() => Relation::Unrelated,
            None => Relation::Linked,
        };
        Self {
            how: How::Text { relation, edges },
        }
    }

    /// A scan placed against the sefer it is a scan of (W25).
    ///
    /// Cheap — a scan's paging is an anchor list, not a shard — so there is
    /// nothing to hold, and it is here rather than in the shell so that *which
    /// `Place`* and *which `Relation`* are decided in the one place W9's
    /// acceptance test points at.
    #[must_use]
    pub fn over_scan(scan: girsa_scan::Scan, leader_slug: &str) -> Self {
        let of_leader = scan.paging().of() == Some(leader_slug);
        Self {
            how: How::Scan { scan, of_leader },
        }
    }

    #[must_use]
    pub fn relation(&self) -> Relation {
        match &self.how {
            How::Text { relation, .. } => *relation,
            // A scan the reader has declared is a scan of this sefer is
            // declared-related, and it is **not** a commentary: it is the same
            // words, photographed.
            How::Scan {
                of_leader: true, ..
            } => Relation::Declared {
                follower_is_commentary: false,
            },
            How::Scan {
                of_leader: false, ..
            } => Relation::Unrelated,
        }
    }
}

/// One sefer placed against another, ready to answer the question repeatedly.
///
/// Built once per pair of open panes — see [`Joined`], which is the half of it
/// that can outlive one question and is what makes that sentence true.
#[derive(Debug)]
pub struct Beside<'a> {
    /// The sefer being placed. Borrowed rather than copied: it holds a
    /// masechta's worth of text and this lives exactly as long as the question
    /// being asked of it.
    follower: &'a Open,
    joined: std::borrow::Cow<'a, Joined>,
}

impl<'a> Beside<'a> {
    /// Work out how the follower relates to the leader, and load what it takes
    /// to answer [`Beside::place`].
    ///
    /// `root` is the corpus root; the link shards are read from under it. A
    /// shard that will not read costs the edges and not the relation — a
    /// declared commentary still lines up by address.
    #[must_use]
    pub fn between(leader: &Open, follower: &'a Open, root: &Path) -> Self {
        Self {
            follower,
            joined: std::borrow::Cow::Owned(Joined::between(leader, follower, root)),
        }
    }

    /// The same, over a [`Joined`] somebody is already holding.
    ///
    /// What a scroll handler wants: the shards were read when the pair was
    /// opened and nothing about them has changed since.
    #[must_use]
    pub fn over(follower: &'a Open, joined: &'a Joined) -> Self {
        Self {
            follower,
            joined: std::borrow::Cow::Borrowed(joined),
        }
    }

    #[must_use]
    pub fn relation(&self) -> Relation {
        self.joined.relation()
    }

    /// The page of a scan the leader's line is printed on, if the follower is
    /// one and carries it.
    ///
    /// `None` for a text, which has pages nobody photographed.
    #[must_use]
    pub fn page(&self, at: &SegmentId) -> Option<usize> {
        match &self.joined.how {
            How::Text { .. } => None,
            // `of_leader` and not just `scanning::beside`'s own check. That one
            // asks whether the scan is of the work *this segment* belongs to,
            // which is the same question only because `at` is always a segment
            // of the leader — a thing that is true of every caller and is not
            // written down anywhere. Asking about the pair we were joined for
            // is the question actually being answered.
            How::Scan {
                of_leader: false, ..
            } => None,
            How::Scan { scan, .. } => crate::scanning::beside(scan, at),
        }
    }

    /// Where the follower goes when the leader is at `at`.
    #[must_use]
    pub fn place(&self, at: &SegmentId) -> Place {
        let follower = self.follower;
        if let How::Scan { of_leader, .. } = &self.joined.how {
            // W25's rule, which is W9's rule: a column follows another only
            // when something says the two are the same sefer. For a photograph
            // that something is the reader typing `--of bavli/berakhot`.
            if !of_leader {
                return Place::Unrelated;
            }
            return match self
                .page(at)
                .and_then(|p| crate::scanning::page_id(follower, p))
            {
                Some(id) => Place::At(vec![id]),
                // It is a scan of this sefer and does not carry this daf — a
                // scan of one masechta open beside another volume of it.
                // *Related, and nothing here*, which is the sentence W9 wrote
                // `NoPlace` for.
                None => Place::NoPlace,
            };
        }
        let How::Text { relation, .. } = &self.joined.how else {
            return Place::Unrelated;
        };
        match *relation {
            Relation::Unrelated => Place::Unrelated,
            Relation::Linked => self.by_edge(at),
            Relation::Declared {
                follower_is_commentary,
            } => {
                let found = if follower_is_commentary {
                    // The commentary's address is the base text's with levels
                    // added, so everything under it is what sits here.
                    follower.at(&address_of(at))
                } else {
                    // Reading the commentary, following the sefer it is on:
                    // drop the levels the commentary added until an address the
                    // base text actually has is reached. `2a:1:3` → `2a:1`.
                    // Dropping stops at the first hit rather than continuing to
                    // `2a`, which would put the base pane on the top of the daf
                    // every time.
                    let mut levels: Vec<_> = address_of(at).levels().to_vec();
                    loop {
                        let hit = follower.at(&girsa_ref::Address::new(levels.clone()));
                        if !hit.is_empty() {
                            break hit;
                        }
                        if levels.pop().is_none() {
                            break Vec::new();
                        }
                    }
                };
                if found.is_empty() {
                    // Declared, and the addresses have nothing here. An edge is
                    // still a fact somebody recorded — but only the ones the
                    // addresses can also live with, and this is the whole of
                    // finding 4. See [`Beside::by_agreeing_edge`].
                    return self.by_agreeing_edge(at, follower_is_commentary);
                }
                Place::At(found)
            }
        }
    }

    fn by_edge(&self, at: &SegmentId) -> Place {
        let How::Text { edges, .. } = &self.joined.how else {
            return Place::Unrelated;
        };
        match edges.get(at) {
            Some(ids) if !ids.is_empty() => Place::At(ids.clone()),
            _ => Place::NoPlace,
        }
    }

    /// The edges from this line that the two seforim's **addresses** can also
    /// live with.
    ///
    /// # The Ramban fifteen chapters away, saying it was following
    ///
    /// The fallback above it used to be [`Beside::by_edge`] — any edge joining
    /// the two works at this segment, scrolled to `ids[0]`. Sefaria's graph
    /// includes *this Rashi elsewhere quotes that pasuk*, which is a fact and is
    /// not this reader's question:
    ///
    /// ```text
    /// base at Bereishis 12:12  → Rashi column told to go to rashi-on-genesis/35:18:2
    /// base at Bereishis 12:5   → Ramban column told to go to ramban-on-genesis/2:3:1
    ///                            (the answer had three ids; the first one was wrong)
    /// ```
    ///
    /// Live, that is a reader in Lech Lecha with a chavrusa's Ramban open at
    /// Vayishlach and a header saying `גלילה עם בראשית` under it. Which is the
    /// exact failure this module's own header says [`Place::NoPlace`] exists to
    /// prevent — *a guess presented as a place*, BUILDER.md rule 6 — arriving
    /// through the fallback rather than through the lookup.
    ///
    /// # What agreeing means, and why it is not a distance
    ///
    /// A declared commentary's address **extends** its base's: `Rashi on
    /// Berakhot 2a:1:3` is the third comment on `Berakhot 2a:1`. So the shorter
    /// of the two addresses has to be a prefix of the longer one, and the longer
    /// one has to be the commentary's. `[12,12]` against `[35,18,2]` compares
    /// `[12,12]` with `[35,18]` and they are not the same perek.
    ///
    /// **And when the length is the wrong way round, there is nothing to
    /// disagree about.** A mefaresh Sefaria never described — the 978
    /// Otzaria-only works, numbered `1..N` against a Gemara addressed `2a:3` —
    /// is not addressed in its base's scheme at all, and comparing the two would
    /// be comparing a comment number with a daf. Those still place by edge,
    /// which is the only fact there is about them. This is why the test is the
    /// shape of the two addresses rather than a distance between them: a
    /// distance would need the two to be in one vocabulary to mean anything, and
    /// half of these pairs are not.
    fn by_agreeing_edge(&self, at: &SegmentId, follower_is_commentary: bool) -> Place {
        let How::Text { edges, .. } = &self.joined.how else {
            return Place::Unrelated;
        };
        let Some(ids) = edges.get(at) else {
            return Place::NoPlace;
        };
        let here = address_of(at);
        // Filtered rather than taken or dropped whole: the Ramban answer above
        // had three ids and the wrong one was first, so an edge that does place
        // this line is still worth having when it arrives beside two that do
        // not.
        let kept: Vec<SegmentId> = ids
            .iter()
            .filter(|id| addresses_agree(&here, &address_of(id), follower_is_commentary))
            .cloned()
            .collect();
        if kept.is_empty() {
            Place::NoPlace
        } else {
            Place::At(kept)
        }
    }
}

/// Whether a commentary's address and its base's can be the same place.
///
/// The shorter address must be a prefix of the longer one, and the longer one
/// must be the commentary's — which is what *the commentary's address extends
/// its base's* means, written down. When the lengths run the other way the two
/// are not addressed in one scheme and this says so by agreeing: see
/// [`Beside::by_agreeing_edge`].
fn addresses_agree(
    leader: &girsa_ref::Address,
    follower: &girsa_ref::Address,
    follower_is_commentary: bool,
) -> bool {
    let (deeper, shallower) = if follower_is_commentary {
        (follower.levels(), leader.levels())
    } else {
        (leader.levels(), follower.levels())
    };
    if deeper.len() < shallower.len() {
        return true;
    }
    deeper.iter().zip(shallower).all(|(a, b)| a == b)
}

/// How much of each other's order the two works keep, from the edges in hand.
///
/// `(the leader's side, the follower's side)`. Two answers and not one, because
/// [`taxonomy::Keeping`] counts *this sefer's* simanim and the two works have
/// different numbers of them — the Tur's four chalakim against one chelek of the
/// Shulchan Arukh — so a share taken from one end is not the share from the
/// other. `settled` asks about its first argument, and gets that end's count.
fn keeping(edges: &HashMap<SegmentId, Vec<SegmentId>>) -> (taxonomy::Keeping, taxonomy::Keeping) {
    // Per **siman**, not per edge: a mefaresh with forty comments in one siman
    // is one siman agreeing, and counting the comments would let a single busy
    // siman outvote the whole rest of the sefer.
    let mut leader: BTreeMap<u32, bool> = BTreeMap::new();
    let mut follower: BTreeMap<u32, bool> = BTreeMap::new();
    for (at, theirs) in edges {
        let Some(mine) = taxonomy::kept_number(&at.address()) else {
            continue;
        };
        for there in theirs {
            let Some(there) = taxonomy::kept_number(&there.address()) else {
                continue;
            };
            let same = mine == there;
            *leader.entry(mine).or_default() |= same;
            *follower.entry(there).or_default() |= same;
        }
    }
    let tally = |seen: &BTreeMap<u32, bool>| taxonomy::Keeping {
        joined: seen.len(),
        same: seen.values().filter(|same| **same).count(),
    };
    (tally(&leader), tally(&follower))
}

/// Every edge joining the two works, in both directions, as leader → follower.
///
/// spec.md §8.2 stores an edge once, in the direction it was written, so both
/// shards are read: `Rashi on X` points at `X`, and a sefer that quotes it
/// points the other way. Neither shard is a superset of the other.
fn edges_between(
    root: &Path,
    leader: &Open,
    follower: &Open,
) -> HashMap<SegmentId, Vec<SegmentId>> {
    let mut out: HashMap<SegmentId, Vec<SegmentId>> = HashMap::new();
    for slug in [leader.slug(), follower.slug()] {
        let Ok(edges) = store::read_back(root, slug) else {
            continue;
        };
        for edge in edges {
            // An endpoint can be a run of segments (`Rashi on Berakhot 2a`
            // covers a daf), so both ends are expanded to the segments they
            // actually name before being joined.
            let (from, to) = (&edge.from, &edge.to);
            for (near, far) in [(from, to), (to, from)] {
                if near.from.work() != leader.slug() || far.from.work() != follower.slug() {
                    continue;
                }
                let far_ids = expand(far, follower);
                if far_ids.is_empty() {
                    continue;
                }
                for id in expand(near, leader) {
                    out.entry(id).or_default().extend(far_ids.iter().cloned());
                }
            }
        }
    }
    for ids in out.values_mut() {
        ids.sort();
        ids.dedup();
    }
    out
}

/// The segments an anchor names, in reading order.
///
/// Through [`store::span_of`], which is the one implementation of *which
/// segments does this endpoint cover* — the indexer asks it too, to work out
/// which kinds of link touch a segment (spec.md §9.8). Two answers that drifted
/// would put a commentary beside a line the graph does not join it to in one
/// place and count it in the other.
fn expand(anchor: &girsa_link::Anchor, work: &Open) -> Vec<SegmentId> {
    let Some(range) = girsa_link::touching::span_of(anchor, |id| work.position_of(id)) else {
        return Vec::new();
    };
    work.segments
        .get(range)
        .map(|run| run.iter().map(|s| s.id.clone()).collect())
        .unwrap_or_default()
}

/// Which panes beside a leader have a corresponding place at `at`, and where.
///
/// The one algorithm behind both **scrolling** (`moved`, the panes that follow
/// this one) and **clicking** (`pick`, every pane in the tab, #106). A move is
/// a pure question about open panes and their join; the shell only decides
/// which pane ids it is asking about. That keeps the two behaviours from
/// drifting: a click cannot gain a different fallback or scan page count from
/// a scroll.
pub fn moves_beside(
    open: &crate::held::Held<std::sync::Arc<Open>>,
    scans: &std::collections::HashMap<String, girsa_scan::Scan>,
    joined: &std::collections::HashMap<(String, String), Joined>,
    leader_slug: &str,
    at: &SegmentId,
    wanted: &[(crate::workspace::PaneId, String)],
) -> Vec<crate::view::Move> {
    let mut moves: Vec<crate::view::Move> = Vec::new();
    for (id, slug) in wanted {
        let Some(follower) = open.peek(slug) else {
            continue;
        };
        if let Some(scan) = scans.get(slug) {
            let joined = Joined::over_scan(scan.clone(), leader_slug);
            let beside = Beside::over(follower, &joined);
            moves.push(crate::view::Move {
                pane: *id,
                place: beside.place(at),
                relation: beside.relation(),
                page: beside.page(at),
            });
            continue;
        }
        let Some(built) = joined.get(&(leader_slug.to_string(), slug.clone())) else {
            continue;
        };
        let beside = Beside::over(follower, built);
        moves.push(crate::view::Move {
            pane: *id,
            place: beside.place(at),
            relation: beside.relation(),
            page: None,
        });
    }
    moves
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::shelf::tests::open;
    use girsa_corpus::work::{BaseText, Mapping};

    /// Berakhot 2a, three lines, and a Rashi on two of them.
    fn gemara() -> Open {
        open(
            "bavli/berakhot",
            &[&["2a", "1"], &["2a", "2"], &["2a", "3"], &["2b", "1"]],
        )
    }

    fn rashi() -> Open {
        let mut rashi = open(
            "bavli/rashi-on-berakhot",
            &[
                &["2a", "1", "1"],
                &["2a", "1", "2"],
                &["2a", "3", "1"],
                &["2b", "1", "1"],
            ],
        );
        rashi.work.commentary_on = vec![BaseText {
            slug: "bavli/berakhot".into(),
            mapping: Mapping::ManyToOne,
        }];
        rashi
    }

    fn nowhere() -> &'static Path {
        Path::new("no-such-corpus")
    }

    fn place(beside: &Beside, at: &str) -> Place {
        beside.place(&at.parse().expect("a segment id"))
    }

    #[test]
    fn the_commentary_column_lands_on_every_comment_on_the_line() {
        let (gemara, rashi) = (gemara(), rashi());
        let beside = Beside::between(&gemara, &rashi, nowhere());
        assert_eq!(
            beside.relation(),
            Relation::Declared {
                follower_is_commentary: true
            }
        );

        let at = place(&beside, "girsa:bavli/berakhot/2a:1#1");
        assert_eq!(
            at,
            Place::At(vec![
                "girsa:bavli/rashi-on-berakhot/2a:1:1#1".parse().unwrap(),
                "girsa:bavli/rashi-on-berakhot/2a:1:2#2".parse().unwrap(),
            ]),
            "both comments on the line, in order"
        );
    }

    #[test]
    fn a_line_with_no_comment_on_it_says_so_rather_than_moving_to_the_nearest() {
        // The whole reason `NoPlace` exists. Line 2a:2 has no Rashi; the
        // nearest comment is on 2a:3, and showing it here would be showing a
        // reader the wrong Rashi with the header naming the right line.
        let (gemara, rashi) = (gemara(), rashi());
        let beside = Beside::between(&gemara, &rashi, nowhere());
        assert_eq!(
            place(&beside, "girsa:bavli/berakhot/2a:2#2"),
            Place::NoPlace
        );
    }

    #[test]
    fn reading_the_commentary_moves_the_gemara_to_the_line_it_is_on() {
        // The same pair, followed the other way — which is what happens when
        // you put your cursor in the Rashi column and scroll it.
        let (gemara, rashi) = (gemara(), rashi());
        let beside = Beside::between(&rashi, &gemara, nowhere());
        assert_eq!(
            beside.relation(),
            Relation::Declared {
                follower_is_commentary: false
            }
        );
        assert_eq!(
            place(&beside, "girsa:bavli/rashi-on-berakhot/2a:1:2#2"),
            Place::At(vec!["girsa:bavli/berakhot/2a:1#1".parse().unwrap()]),
        );
    }

    #[test]
    fn the_base_pane_does_not_jump_to_the_top_of_the_daf() {
        // Dropping levels to find the base text's address has to stop at the
        // first address that exists. `2a:3:1` → `2a:3`; carrying on to `2a`
        // would answer every comment on the daf with the first line of it, and
        // the pane would look stuck.
        let (gemara, rashi) = (gemara(), rashi());
        let beside = Beside::between(&rashi, &gemara, nowhere());
        assert_eq!(
            place(&beside, "girsa:bavli/rashi-on-berakhot/2a:3:1#3"),
            Place::At(vec!["girsa:bavli/berakhot/2a:3#3".parse().unwrap()]),
        );
    }

    #[test]
    fn two_seforim_that_merely_share_an_address_shape_are_left_alone() {
        // Both are addressed `2a:1`. Nothing declares them related and no edge
        // joins them, so the panes do not move each other — even though the
        // lookup would succeed and look perfect.
        let gemara = gemara();
        let other = open("bavli/shabbat", &[&["2a", "1"], &["2a", "2"]]);
        let beside = Beside::between(&gemara, &other, nowhere());
        assert_eq!(beside.relation(), Relation::Unrelated);
        assert_eq!(
            place(&beside, "girsa:bavli/berakhot/2a:1#1"),
            Place::Unrelated
        );
    }

    #[test]
    fn an_edge_places_a_pane_the_addresses_cannot() {
        // The 978 Otzaria-only works have no schema and so declare nothing.
        // What relates them to anything is the edges W8 imported, and an
        // address correspondence between them and anything else would be
        // invented.
        let dir = std::env::temp_dir().join("girsa-app-beside-edges");
        let _ = std::fs::remove_dir_all(&dir);

        let gemara = gemara();
        let acharon = open("קרן-אורה-על-ברכות", &[&["1"], &["2"]]);
        let mut writer = store::Writer::default();
        writer.push(&girsa_link::Edge {
            from: girsa_link::Anchor::point("girsa:קרן-אורה-על-ברכות/2#2".parse().unwrap()),
            to: girsa_link::Anchor::point("girsa:bavli/berakhot/2a:3#3".parse().unwrap()),
            edge_type: girsa_link::EdgeType::CommentsOn,
            method: girsa_link::Method::OtzariaSeed,
            direction: girsa_link::Direction::NotRecorded,
            source_label: "commentary".into(),
        });
        writer.flush(&dir).expect("writes");

        let beside = Beside::between(&gemara, &acharon, &dir);
        assert_eq!(beside.relation(), Relation::Linked);
        assert_eq!(
            place(&beside, "girsa:bavli/berakhot/2a:3#3"),
            Place::At(vec!["girsa:קרן-אורה-על-ברכות/2#2".parse().unwrap()]),
        );
        // And a line the edge says nothing about stays a `NoPlace`.
        assert_eq!(
            place(&beside, "girsa:bavli/berakhot/2a:1#1"),
            Place::NoPlace
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── finding 4 · a column that jumped fifteen chapters and said it was
    //    following ───────────────────────────────────────────────────────────

    /// Bereishis, two perakim apart, and a Rashi that has nothing on 12:12.
    fn chumash() -> (Open, Open) {
        let base = open(
            "genesis",
            &[&["12", "5"], &["12", "12"], &["35", "18"], &["1", "1"]],
        );
        let mut rashi = open(
            "rashi-on-genesis",
            &[&["1", "1", "1"], &["35", "18", "2"], &["12", "5", "1"]],
        );
        rashi.work.commentary_on = vec![BaseText {
            slug: "genesis".into(),
            mapping: Mapping::ManyToOne,
        }];
        (base, rashi)
    }

    /// An edge from one work to another, written into a fresh shard directory.
    fn shard_with(dir: &Path, edges: &[(&str, &str)]) {
        let _ = std::fs::remove_dir_all(dir);
        let mut writer = store::Writer::default();
        for (from, to) in edges {
            writer.push(&girsa_link::Edge {
                from: girsa_link::Anchor::point(from.parse().expect("a segment id")),
                to: girsa_link::Anchor::point(to.parse().expect("a segment id")),
                edge_type: girsa_link::EdgeType::Quotes,
                method: girsa_link::Method::OtzariaSeed,
                direction: girsa_link::Direction::NotRecorded,
                source_label: "quotation".into(),
            });
        }
        writer.flush(dir).expect("writes");
    }

    #[test]
    fn an_edge_from_another_perek_does_not_place_a_declared_commentary() {
        // Sefaria's graph includes *this Rashi elsewhere quotes that pasuk*.
        // Read as a place, it puts the chavrusa's column in Vayishlach while
        // the reader is in Lech Lecha, with the header saying it is following.
        //
        // Before the fix this asserts `At([rashi-on-genesis/35:18:2])`.
        let dir = std::env::temp_dir().join("girsa-app-beside-far-edge");
        shard_with(
            &dir,
            &[("girsa:rashi-on-genesis/35:18:2#2", "girsa:genesis/12:12#2")],
        );

        let (base, rashi) = chumash();
        let beside = Beside::between(&base, &rashi, &dir);
        assert_eq!(
            beside.relation(),
            Relation::Declared {
                follower_is_commentary: true
            }
        );
        assert_eq!(
            place(&beside, "girsa:genesis/12:12#2"),
            Place::NoPlace,
            "Rashi wrote nothing on 12:12, and an edge from perek 35 is not this line"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn three_edges_in_three_other_perakim_are_three_wrong_answers() {
        // The Ramban answer measured in the audit had three ids and the wrong
        // one was first, which is why `ids[0]` was the shape of the bug rather
        // than its cause: the whole list was mentions. They are filtered rather
        // than taken or dropped whole — one real placement arriving beside two
        // that are not should survive the company it came in — and here none of
        // the three is a placement, so the honest answer is `אין כאן`.
        let dir = std::env::temp_dir().join("girsa-app-beside-mixed-edges");
        let base = open("genesis", &[&["12", "5"], &["12", "12"], &["35", "18"]]);
        let mut ramban = open(
            "ramban-on-genesis",
            &[&["2", "3", "1"], &["27", "41", "1"], &["35", "18", "1"]],
        );
        ramban.work.commentary_on = vec![BaseText {
            slug: "genesis".into(),
            mapping: Mapping::ManyToOne,
        }];
        shard_with(
            &dir,
            &[
                ("girsa:ramban-on-genesis/2:3:1#1", "girsa:genesis/12:5#1"),
                ("girsa:ramban-on-genesis/27:41:1#2", "girsa:genesis/12:5#1"),
                ("girsa:ramban-on-genesis/35:18:1#3", "girsa:genesis/12:5#1"),
            ],
        );

        let beside = Beside::between(&base, &ramban, &dir);
        assert_eq!(
            place(&beside, "girsa:genesis/12:5#1"),
            Place::NoPlace,
            "the Ramban wrote nothing on 12:5, and perakim 2, 27 and 35 are not it"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_mefaresh_not_addressed_in_its_bases_scheme_still_places_by_edge() {
        // The 978 Otzaria-only works are numbered `1..N` against a Gemara
        // addressed `2a:3`. Comparing those two would be comparing a comment
        // number with a daf, so there is nothing for the addresses to disagree
        // about and the edge is the only fact there is. Declared here — a
        // commentary shelf with enough edges settles as `Stands::On` — so it
        // takes the same path as Rashi and must not be cut by it.
        let dir = std::env::temp_dir().join("girsa-app-beside-flat-mefaresh");
        shard_with(
            &dir,
            &[("girsa:korban-netanel/7#2", "girsa:bavli/berakhot/2a:3#3")],
        );

        let gemara = gemara();
        let mut flat = open("korban-netanel", &[&["6"], &["7"], &["8"]]);
        flat.work.commentary_on = vec![BaseText {
            slug: "bavli/berakhot".into(),
            mapping: Mapping::ManyToOne,
        }];
        let beside = Beside::between(&gemara, &flat, &dir);
        assert_eq!(
            beside.relation(),
            Relation::Declared {
                follower_is_commentary: true
            }
        );
        assert_eq!(
            place(&beside, "girsa:bavli/berakhot/2a:3#3"),
            Place::At(vec!["girsa:korban-netanel/7#2".parse().unwrap()]),
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_agreement_rule_is_a_shape_and_not_a_distance() {
        use girsa_ref::Address;
        let a = |raw: &str| Address::parse(raw).expect("an address");

        // The commentary extends its base: `12:12` → `12:12:1`.
        assert!(addresses_agree(&a("12:12"), &a("12:12:1"), true));
        // …and a different perek does not, however near it looks.
        assert!(!addresses_agree(&a("12:12"), &a("12:13:1"), true));
        assert!(!addresses_agree(&a("12:12"), &a("35:18:2"), true));
        // Followed the other way — reading the commentary, the base moves.
        assert!(addresses_agree(&a("12:12:1"), &a("12:12"), false));
        assert!(!addresses_agree(&a("12:12:1"), &a("35:18"), false));
        // The length the wrong way round: not one scheme, nothing to disagree
        // about, and the edge stands.
        assert!(addresses_agree(&a("2a:3"), &a("7"), true));
        assert!(addresses_agree(&a("7"), &a("2a:3"), false));
    }
}
