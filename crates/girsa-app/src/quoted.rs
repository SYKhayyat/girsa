//! The sources a line names in its own words, as places the graph holds (#45).
//!
//! A commentary says where it is quoting from: a title and numbers, usually in
//! brackets, in the middle of the line. Until this file those words were ink.
//! The link graph knew the same thing as a row in a panel, and nothing joined
//! the two, so a reader who wanted the place the words name had to find its
//! row among the forty beside it.
//!
//! # Why this is not linkify run over the corpus
//!
//! [`crate::linkify`] is three narrow rules over a string, and
//! [`crate::view::Line::of`] keeps it off every sefer the corpus ships, on
//! purpose: the graph is the stronger statement, and a second set of links
//! read off the words would lie beside it with nothing to tell them apart.
//! That rule stands. Nothing here makes a link. The words are read by those
//! same three rules, and a citation is kept **only when a link of this line
//! already lands in the place it names**. What comes back is that link, put on
//! the words that say it. A citation the graph does not hold is left as ink.
//!
//! # Where it leads, and why that is not always where the words say
//!
//! The words spell an address. The graph holds a place, under the name it had
//! when the row was written, and [`crate::links`] already knows where that
//! place is now: upstream may have put a se'if above it, folded it into its
//! neighbour or deleted it. The two are matched as they stood when the row was
//! written, and the answer is where the place is today. So a quoted se'if
//! that was pushed one down is followed, and the answer says it moved, because
//! the address in the words is now somebody else's. A quoted se'if that was
//! deleted is still listed, says so, and opens nothing.
//!
//! Read by address instead, the first of those opens words nobody quoted, and
//! nothing on the page says so.
//!
//! # More than one place
//!
//! A line that cites a whole siman, or a daf, can have links into several
//! places inside it. All of them are listed under the one citation, in the
//! order the panel lists them, and none is chosen (BUILDER.md rule 6).

use girsa_corpus::segment::SegmentId;
use girsa_link::{Anchor, EdgeType};
use girsa_ref::{Lexicon, Ref};

use crate::links::Link;
use crate::shelf::Shelf;

/// One citation in a line's words that the graph stands behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quoted {
    /// Where the citation sits, in **characters** of the text that was read.
    pub from: usize,
    pub to: usize,
    /// Those characters.
    pub words: String,
    /// What the words say, as a ref: the sefer and the address they spell.
    pub says: String,
    /// The places links of this line hold inside that address. Never empty.
    pub places: Vec<Place>,
}

/// A place the graph holds for a citation, as it stands today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The link, by the name the repair layer knows it by.
    pub edge: String,
    /// What the link claims, after the reader's layer.
    pub kind: EdgeType,
    /// Where the quoted words are now. For a place that is gone, the name it
    /// had, which nothing can be opened at.
    pub at: SegmentId,
    /// How the place is cited today. The sefer alone for one that is gone.
    pub said: String,
    /// The corpus deleted the place.
    pub gone: bool,
    /// The place is no longer at the address the words spell.
    pub moved: bool,
}

impl Place {
    /// The segment to open, where there is one.
    #[must_use]
    pub fn opens(&self) -> Option<&SegmentId> {
        (!self.gone).then_some(&self.at)
    }
}

/// The citations in `drawn` that a link of this line stands behind.
///
/// `drawn` is the line with its markup out, which is the text a reader sees
/// and the one offsets are counted in everywhere else
/// ([`crate::display::Shown`]). `links` are the links on the same line, as
/// [`crate::touching`] gives them.
#[must_use]
pub fn in_the_words(shelf: &Shelf, lexicon: &Lexicon, drawn: &str, links: &[Link]) -> Vec<Quoted> {
    if links.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for cited in crate::linkify(lexicon, &unbracketed(drawn)) {
        let Ok(reference) = cited.reference.parse::<Ref>() else {
            continue;
        };
        let slug = reference.work_slug();
        // A chelek named in words is the slug the ids carry, as `Open::at`
        // reads it.
        let address = shelf.sections(&slug).slugged(reference.from());
        let spelled: Vec<&str> = address
            .levels()
            .iter()
            .map(|level| level.as_str())
            .collect();

        let mut places: Vec<Place> = Vec::new();
        for link in links {
            // A link the reader rejected is not a statement any more.
            if link.repaired.rejected {
                continue;
            }
            let stored = stored_far_end(link);
            if stored.from.work() != slug || !inside(stored.from.path(), &spelled) {
                continue;
            }
            // Two rows of the export for one pair of places are one place.
            let at = link.other.from.to_string();
            if places.iter().any(|place| place.at.to_string() == at) {
                continue;
            }
            places.push(Place {
                edge: girsa_link::repair::name_of(
                    link.repaired
                        .shipped
                        .as_ref()
                        .unwrap_or(&link.repaired.edge),
                ),
                kind: link.repaired.edge.edge_type,
                at: link.other.from.clone(),
                said: link.said(),
                gone: link.gone,
                moved: !link.gone && !inside(link.other.from.path(), &spelled),
            });
        }
        if places.is_empty() {
            continue;
        }
        // The comma after a mekor is the sentence's. The resolver reads past
        // it, so it comes back inside the range.
        let mut words: String = drawn
            .chars()
            .skip(cited.from)
            .take(cited.to - cited.from)
            .collect();
        while words.ends_with(',') {
            words.pop();
        }
        out.push(Quoted {
            from: cited.from,
            to: cited.from + words.chars().count(),
            words,
            says: cited.reference,
            places,
        });
    }
    out
}

/// The far end of a link under the name its row was written with.
///
/// [`Link::other`] is where that end is now. The words of the line were set
/// when the old name was the address, so the old name is what they are held
/// against.
fn stored_far_end(link: &Link) -> &Anchor {
    if link.outgoing {
        &link.repaired.edge.to
    } else {
        &link.repaired.edge.from
    }
}

/// Whether a place's path lies inside the address a citation spells.
fn inside(path: &[String], spelled: &[&str]) -> bool {
    !spelled.is_empty()
        && path.len() >= spelled.len()
        && path.iter().zip(spelled).all(|(have, want)| have == want)
}

/// The same text with every bracket a space.
///
/// A mekor in a commentary is nearly always in brackets, and [`crate::linkify`]
/// reads words between spaces, so `(Berakhot 2a)` would be two words neither
/// of which is a title or a number. One character for one, so every offset
/// still counts into the text that was given.
fn unbracketed(drawn: &str) -> String {
    drawn
        .chars()
        .map(|c| {
            if matches!(c, '(' | ')' | '[' | ']' | '{' | '}') {
                ' '
            } else {
                c
            }
        })
        .collect()
}
