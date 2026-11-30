//! The words at the far end of links, for every sefer one panel names.
//!
//! # One request for a panel, not one for each sefer in it (#14)
//!
//! A chain panel draws its hops first and asks for their words afterwards. A
//! walk that reaches nine seforim could ask nine times, once for each;
//! [`across`] is the same answer to one request that names all nine.
//!
//! What one request saves is requests. It cannot save reads: each sefer still
//! has to be opened, once, and [`across`] calls its `open` exactly once for
//! every sefer it is handed. Both numbers are held by
//! `tests/the_words_of_a_chain_are_one_request.rs`, over every walk the fixture
//! shelf has.
//!
//! # Why the loop is here and not in the shell
//!
//! The shell decides nothing, and which places are left out of an answer is a
//! decision. It is also what makes the claim above checkable: the shell hands
//! [`across`] a closure that takes a sefer out of the window's cache, a test
//! hands it one that reads the fixture shelf, and the loop between them is the
//! same loop.

use std::borrow::Borrow;

use girsa_cite::CiteStyle;
use girsa_corpus::segment::SegmentId;

use crate::display;
use crate::session::Pointing;
use crate::shelf::Open;
use crate::shemos::Shemos;
use crate::view::WordsRow;

/// The reader's settings a quoted line depends on.
///
/// Read out of the session once for a request, so every sefer in one answer is
/// drawn the same way even if a setting changes while the seforim are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Drawn {
    pub pointing: Pointing,
    pub shemos: Shemos,
    pub cite: CiteStyle,
}

/// What one sefer says at each of these places, in the order they were asked.
///
/// A place that will not parse, or that this sefer does not have, is left out
/// rather than answered with an empty quote: it is a fact about the link, and
/// the links panel is where a bad link is repaired.
#[must_use]
pub fn in_sefer(sefer: &Open, ats: &[String], drawn: Drawn) -> Vec<WordsRow> {
    let mut out = Vec::with_capacity(ats.len());
    for at in ats {
        let Ok(id) = at.parse::<SegmentId>() else {
            continue;
        };
        let Some(nth) = sefer.position_of(&id) else {
            continue;
        };
        let Some(segment) = sefer.segments.get(nth) else {
            continue;
        };
        let said = crate::shemos::written(&segment.text, drawn.shemos);
        let shown = display::Shown::of(&said, drawn.pointing).text().to_string();
        out.push(WordsRow {
            at: at.clone(),
            opening: crate::enough::first_words(&shown),
            said: shown,
            address: crate::sending::printed_address_in(
                &sefer.work,
                Some(sefer.sections()),
                &segment.id,
                drawn.cite,
            ),
        });
    }
    out
}

/// The same for several seforim at once: each sefer's answer, one after
/// another, in the order the seforim were asked.
///
/// `open` is called once for each entry of `asked` and never again. A sefer it
/// cannot produce is left out and the rest are still answered, because a panel
/// with one unreadable sefer in it should lose that sefer's words and no one
/// else's.
///
/// The answer is exactly what [`in_sefer`] gives for each entry, so asking for
/// nine seforim together and asking for them one at a time cannot differ.
#[must_use]
pub fn across<S: Borrow<Open>>(
    asked: &[(String, Vec<String>)],
    mut open: impl FnMut(&str) -> Option<S>,
    drawn: Drawn,
) -> Vec<WordsRow> {
    let mut out = Vec::with_capacity(asked.iter().map(|(_, ats)| ats.len()).sum());
    for (work, ats) in asked {
        let Some(sefer) = open(work) else {
            continue;
        };
        out.extend(in_sefer(sefer.borrow(), ats, drawn));
    }
    out
}
