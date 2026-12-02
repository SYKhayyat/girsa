//! Two places side by side, because somebody said they are parallel (#47).
//!
//! A parallel is a claim: an edge of kind `parallel-to`, drawn by the reader,
//! retyped by the reader, or shipped under a label that says so. This module
//! reads that claim and nothing else. It never reads the words of either
//! place to decide anything, so two lines that open with the same four words
//! are compared only when the graph says they are parallel.
//!
//! Two questions:
//!
//! * [`at`], the lane: which places are claimed parallel to the one the
//!   reader is on.
//! * [`compare`], the comparison: given two refs, both places as they stand
//!   today and the claim that joins them, or why there is nothing to show.
//!
//! # A comparison is a pair of refs
//!
//! Nothing else is kept, so a comparison can be sent and asked again. Each
//! ref is followed the way the far end of a link is (#45): a place upstream
//! moved is opened where its words are now, and a place upstream deleted
//! refuses, because the se'if standing at its address today is not the one
//! that was compared.
//!
//! # The answer does not depend on the landing index
//!
//! An edge is stored once, in the shard of the work it points from. Standing
//! on one of two places, an edge written from the other one is in the
//! incoming half, which is empty on a shelf whose index was never built. So
//! the graph is asked from both places, and each one's outgoing half is the
//! other one's incoming half. *Nothing joins them* is then true of the graph
//! and not of a cache.
//!
//! The code says `parallels` and `compare`: *desk* is taken by
//! `Session::desks`.

use std::collections::BTreeSet;

use girsa_corpus::segment::SegmentId;
use girsa_corpus::standing::{Moved, Standing};
use girsa_link::repair::Repaired;
use girsa_link::{Anchor, EdgeType};

use crate::links::{touching, Link};
use crate::shelf::Shelf;
use crate::workspace::{Axis, PaneId, Workspace};

/// What is claimed parallel to one place.
#[derive(Debug, Clone)]
pub struct Lane {
    /// One row for each claim, the far end where its words are now. A row
    /// with `gone` set is a claim about a place its sefer no longer has.
    pub parallels: Vec<Link>,
    /// The incoming half could not be read, as [`crate::links::Touching`]
    /// says it: a claim written from the other place may be missing.
    pub incoming_unknown: bool,
    pub incoming_damaged: bool,
}

/// The places somebody has said are parallel to this one.
///
/// A claim the reader rejected is not listed. It is still in the links on the
/// line, marked rejected, where it can be taken back.
#[must_use]
pub fn at(shelf: &Shelf, at: &Standing) -> Lane {
    let found = touching(shelf, shelf.repairs(), at);
    Lane {
        parallels: found.links.into_iter().filter(says_parallel).collect(),
        incoming_unknown: found.incoming_unknown,
        incoming_damaged: found.incoming_damaged,
    }
}

/// One of the two places of a comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Side {
    /// The ref that was given.
    pub asked: SegmentId,
    /// Where its words are today. The first place, when they are in several.
    pub at: SegmentId,
    /// What is printed there, as the shelf reads it.
    pub text: String,
}

impl Side {
    /// Whether the ref was written under a name the place no longer has.
    #[must_use]
    pub fn moved(&self) -> bool {
        self.at != self.asked
    }
}

/// Two places the graph says are parallel, as they stand today.
#[derive(Debug, Clone)]
pub struct Compared {
    pub left: Side,
    pub right: Side,
    /// The claim, after the reader's layer: who made it and how.
    pub claim: Repaired,
}

impl Compared {
    /// The comparison as it would be sent: the two places, by today's names.
    #[must_use]
    pub fn pair(&self) -> (&SegmentId, &SegmentId) {
        (&self.left.at, &self.right.at)
    }

    /// Put the two places in a tab of their own, one column each.
    ///
    /// Neither column follows the other. A parallel is a claim about two
    /// places and says nothing of the lines after them, so a column that
    /// scrolled with its neighbour would be showing a correspondence nobody
    /// claimed.
    pub fn seat(&self, workspace: &mut Workspace) -> Option<(PaneId, PaneId)> {
        let left = workspace.open_tab(self.left.at.work(), Some(self.left.at.clone()));
        let right = workspace.split(left, Axis::Vertical, self.right.at.work(), false)?;
        workspace.moved(right, self.right.at.clone());
        Some((left, right))
    }
}

/// Why two places are not shown side by side.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("{0} is not on this shelf")]
    NotOnShelf(String),
    #[error("{work} will not open: {why}")]
    WillNotOpen { work: String, why: String },
    #[error("{0} names no place in its sefer")]
    NoSuchPlace(SegmentId),
    /// Upstream deleted it. Never the se'if that moved up into its address.
    #[error("{0} is a place its sefer no longer has")]
    Gone(SegmentId),
    /// Both refs lead to the same words today, as two se'ifim upstream folded
    /// into one do.
    #[error("both refs are one place now: {0}")]
    OnePlace(SegmentId),
    #[error("nothing in the graph joins the two places")]
    Unjoined,
    /// Links join them and none says parallel. The kinds are what they do
    /// say, strongest first.
    #[error(
        "the two places are joined as {said}, and nobody has said they are parallel",
        said = spelled(kinds)
    )]
    NotParallel { kinds: Vec<EdgeType> },
    /// Somebody said parallel and the reader said no.
    #[error("the claim that the two places are parallel is rejected in your own layer")]
    Rejected,
}

fn spelled(kinds: &[EdgeType]) -> String {
    kinds
        .iter()
        .map(|kind| kind.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Two places side by side, if the graph says they are parallel.
///
/// # Errors
///
/// Every way there is nothing to show: a ref that names no place or a place
/// that is gone, two refs that are one place, no link between them, links
/// that do not say parallel, or a claim the reader rejected.
pub fn compare(shelf: &Shelf, left: &SegmentId, right: &SegmentId) -> Result<Compared, Refused> {
    let (left, left_stands) = stand(shelf, left)?;
    let (right, right_stands) = stand(shelf, right)?;
    if left.at == right.at {
        return Err(Refused::OnePlace(left.at));
    }

    let mut joining = joined(shelf, &left_stands, &right_stands);
    joining.extend(joined(shelf, &right_stands, &left_stands));

    let claim = joining
        .iter()
        .filter(|link| says_parallel(link))
        .max_by(|a, b| {
            a.repaired
                .confidence()
                .partial_cmp(&b.repaired.confidence())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    if let Some(claim) = claim {
        return Ok(Compared {
            claim: claim.repaired.clone(),
            left,
            right,
        });
    }

    let kinds: BTreeSet<EdgeType> = joining
        .iter()
        .filter(|link| !link.repaired.rejected)
        .map(|link| link.repaired.edge.edge_type)
        .collect();
    if !kinds.is_empty() {
        return Err(Refused::NotParallel {
            kinds: kinds.into_iter().collect(),
        });
    }
    if joining
        .iter()
        .any(|link| link.repaired.edge.edge_type == EdgeType::ParallelTo)
    {
        return Err(Refused::Rejected);
    }
    Err(Refused::Unjoined)
}

fn says_parallel(link: &Link) -> bool {
    link.repaired.edge.edge_type == EdgeType::ParallelTo && !link.repaired.rejected
}

/// The place a ref names today, and every name its words have carried.
fn stand(shelf: &Shelf, asked: &SegmentId) -> Result<(Side, Standing), Refused> {
    let slug = asked.work();
    if shelf.work(slug).is_none() {
        return Err(Refused::NotOnShelf(slug.to_string()));
    }
    let open = shelf.read(slug).map_err(|why| Refused::WillNotOpen {
        work: slug.to_string(),
        why: why.to_string(),
    })?;
    // Under whatever name: a place upstream folded away or cut up is found
    // where its words are, and one it pushed down is found by its ordinal.
    let Some(segment) = open
        .position_of(asked)
        .and_then(|nth| open.segments.get(nth))
    else {
        // Nowhere, for one of two reasons, and only the redirect table knows
        // which: the importer recorded that upstream dropped the place, or
        // nobody ever minted this name.
        return Err(if shelf.moves(slug).of(asked) == Moved::Gone {
            Refused::Gone(asked.clone())
        } else {
            Refused::NoSuchPlace(asked.clone())
        });
    };
    let standing = open.standing(&segment.id);
    Ok((
        Side {
            asked: asked.clone(),
            at: segment.id.clone(),
            text: segment.text.clone(),
        },
        standing,
    ))
}

/// The links on `here` whose other end is `there`.
///
/// The far end is asked the question the near end was: whether the anchor
/// the row was stored with names the words standing there, under any name
/// they have carried. So a row is between these two places by the one rule,
/// at both ends.
fn joined(shelf: &Shelf, here: &Standing, there: &Standing) -> Vec<Link> {
    touching(shelf, shelf.repairs(), here)
        .links
        .into_iter()
        .filter(|link| stored_far(link).names(there))
        .collect()
}

fn stored_far(link: &Link) -> &Anchor {
    if link.outgoing {
        &link.repaired.edge.to
    } else {
        &link.repaired.edge.from
    }
}
