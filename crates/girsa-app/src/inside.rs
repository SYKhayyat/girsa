//! Finding a phrase **inside the sefer in front of you**.
//!
//! # Why this is not the search bar
//!
//! Girsa searches the whole shelf and narrows by facet, and that is a good
//! search. It is not this gesture. A person reading Mishnah Berurah who wants
//! the next place it says `שהחינו` does not want a ranked list of every sefer
//! that says it, filtered back down to the one they are already holding — they
//! want the next one, then the one after that, and the count of how many there
//! are. Ctrl+F, which every application has had for forty years and this one
//! did not.
//!
//! Otzaria has it and Girsa did not, and that was the only axis on which
//! Otzaria was plainly better at *reading*.
//!
//! # Why it is a command and not a `find()` in the window
//!
//! The pane holds a window of lines around where the reader is standing, not
//! the sefer. A find written in the window would search what happens to be
//! loaded — a few hundred lines out of Mishnah Berurah's seventeen thousand —
//! and report *no more matches* while sitting on eleven of them. So the whole
//! sefer is scanned here, where the whole sefer is.
//!
//! # What counts as a match
//!
//! What a person types, against what the page shows, both folded the same way:
//!
//! * **the pointing comes off both sides**, so `שהחינו` finds `שֶׁהֶחֱיָנוּ`.
//!   Berakhot is fully menukad and a find that needed the nikud typed would be
//!   a find nobody could use on it;
//! * **punctuation and gershayim come off**, so `שוע` finds `שו"ע`;
//! * **runs of space collapse**, so a phrase across a line break is still one
//!   phrase.
//!
//! And nothing else. No stemming, no prefix-stripping, no widening — this is
//! Ctrl+F, and spec.md §9's rule about never widening a query silently applies
//! with more force here than anywhere, because a reader watching a highlight
//! move down a page can see exactly what was matched.

use crate::display::Shown;
use crate::session::Pointing;
use crate::shemos::Shemos;
use crate::Open;

/// How many places are reported before the list is cut.
///
/// Cut and **counted**, never silently: a find that stops at 500 and says
/// `500` reads as *that is all of them*, and on a common word in a large sefer
/// it is not.
pub const MOST: usize = 500;

/// One place in this sefer where the phrase is.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Found {
    /// The segment it is in.
    pub id: String,
    /// Which line of the sefer that is, so the pane can go there without
    /// asking a second question.
    pub at: usize,
    /// The address, printed the way the margin prints it.
    pub address: String,
    /// Where the match is in the **drawn** text, in characters.
    ///
    /// The same coordinate the pane highlights in and the same one a copy
    /// counts in — see [`crate::display::Shown`], which is what produced it.
    /// Not an offset into the segment on disk: those differ by every mark and
    /// every tag in the line, which in Berakhot is most of it.
    pub from: usize,
    pub to: usize,
}

/// Everything a find found.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Inside {
    pub places: Vec<Found>,
    /// How many there are, which is not `places.len()` once [`MOST`] has cut
    /// the list — [`find`] cuts it and [`said`] does not.
    pub total: usize,
}

/// What the find bar's scope is called, where the engine says what it searched.
pub const THIS_SEFER: &str = "this sefer";

/// Where the words a search matched are **on the drawn page**.
///
/// # Why the engine does not answer this itself
///
/// > *"the search should be the same as regular girsa search (with all the
/// > options)."*
///
/// It is: the modes, the match, the together and the refusals all come from
/// `girsa_search`, scoped to one sefer. What the engine cannot hand back is an
/// offset the pane can highlight. Its marks are byte ranges into **the text it
/// indexed**, and the pane draws a different string — the reader's corrections
/// applied, the shemos rewritten, as much of the pointing as they asked for.
/// The two differ by every mark, every tag and every shem on the line.
///
/// So the division is: the engine says *which segments, and which words*, and
/// this says *where those words are on the page in front of you*. One idea of
/// what matches, one idea of where things are, and neither one guessing at the
/// other's job.
///
/// Every occurrence of a matched word is reported, which can be more than the
/// engine marked — a word twice in one se'if is two stops for a reader walking
/// with the arrow keys, and it is what every find bar does.
///
/// # Why it does not ask how the shemos are drawn
///
/// It did, and looked for the engine's words in the line as the pane draws
/// it. The engine's word is the sefer's — `אלהים` — and the pane, by default,
/// draws `אלקים`, so a find for a shem came back with its lines and not one
/// place to stop on in any of them. The words are looked for in the line as
/// the sefer has it, for the reason [`said`] gives, and the offsets are still
/// the page's: every one of those substitutions is one letter for one letter.
#[must_use]
pub fn where_marked(
    sefer: &Open,
    hits: &[(girsa_corpus::segment::SegmentId, Vec<String>)],
    pointing: Pointing,
    style: girsa_cite::CiteStyle,
) -> Inside {
    let mut places: Vec<Found> = Vec::new();
    for (id, words) in hits {
        let Some(at) = sefer.position_of(id) else {
            continue;
        };
        let Some(segment) = sefer.segments.get(at) else {
            continue;
        };
        let shown = Shown::of(&segment.text, pointing);
        let folded = fold(shown.text());
        let address = crate::sending::printed_address_in(
            &sefer.work,
            Some(sefer.sections()),
            &segment.id,
            style,
        );
        for word in words {
            let wanted = fold(word).chars;
            if wanted.is_empty() {
                continue;
            }
            for hit in folded.every(&wanted) {
                let (Some(&from), Some(&last)) =
                    (folded.at.get(hit), folded.at.get(hit + wanted.len() - 1))
                else {
                    continue;
                };
                places.push(Found {
                    id: segment.id.to_string(),
                    at,
                    address: address.clone(),
                    from,
                    to: last + 1,
                });
            }
        }
    }
    // **Reading order, and each place once.** The engine answers by rank, which
    // is right for a list you read and wrong for a bar you walk down a page
    // with; and two matched words that overlap in one se'if would otherwise be
    // two stops on the same letters.
    places.sort_unstable_by_key(|place| (place.at, place.from, place.to));
    places.dedup_by(|a, b| a.at == b.at && a.from == b.from && a.to == b.to);
    let total = places.len();
    places.truncate(MOST);
    Inside { places, total }
}

/// Every place in this sefer that says `query`, matched plainly.
///
/// The fold and nothing else — no modes, no widening. Kept because it is what
/// [`where_marked`] is measured against and because a caller with no search
/// index still has a find: `girsa_search` is an index on disk, and a fresh
/// install has none until `girsa-index` has run.
///
/// An empty or all-punctuation query finds nothing rather than everything,
/// which is what a find bar with nothing typed in it should do.
#[must_use]
pub fn find(
    sefer: &Open,
    query: &str,
    pointing: Pointing,
    shemos: Shemos,
    style: girsa_cite::CiteStyle,
) -> Inside {
    let wanted = fold(query).chars;
    if wanted.is_empty() {
        return Inside {
            places: Vec::new(),
            total: 0,
        };
    }
    let mut places = Vec::new();
    let mut total = 0;
    for (at, segment) in sefer.segments.iter().enumerate() {
        // The line exactly as the pane draws it: the shemos as the reader asked
        // for them, then the pointing. A find that searched the text on disk
        // would report an offset the pane cannot highlight.
        let said = crate::shemos::written(&segment.text, shemos);
        let shown = Shown::of(&said, pointing);
        let folded = fold(shown.text());
        // One fact about the segment, not about a hit in it — computed on the
        // first hit that needs it and shared by the rest, which is what
        // [`where_marked`] does outright.
        let mut address = None;
        for hit in folded.every(&wanted) {
            total += 1;
            if places.len() >= MOST {
                continue;
            }
            let (Some(&from), Some(&last)) =
                (folded.at.get(hit), folded.at.get(hit + wanted.len() - 1))
            else {
                continue;
            };
            let printed = address.get_or_insert_with(|| {
                crate::sending::printed_address_in(
                    &sefer.work,
                    Some(sefer.sections()),
                    &segment.id,
                    style,
                )
            });
            places.push(Found {
                id: segment.id.to_string(),
                at,
                address: printed.clone(),
                from,
                to: last + 1,
            });
        }
    }
    Inside { places, total }
}

/// Every place in this sefer that says one **form** — a word, whole, however
/// it is pointed (#48).
///
/// # Why this is not [`find`]
///
/// [`find`] folds both sides to letters and looks for one inside the other,
/// which is what a find bar is for: `אמר` typed at it stops on `ויאמר`, and a
/// reader watching the highlight can see that it did. A concordance is a
/// count, and a count that took in `ויאמר` under `אמר` would be a wrong number
/// that looks like a right one. So this asks the question the index asks —
/// *is this word, as the tokenizer cuts and folds it, that form* — with the
/// tokenizer the index was built by (`girsa_hebrew::for_each_token`), and never
/// looks inside a word.
///
/// `form` is the **normal form**: what `girsa_search::concordance::one_form`
/// hands back, and what the list beside the page was asked about. Anything
/// that is not one normal word matches nothing, because no token is two words.
///
/// # Why it reads the shemos as the sefer has them
///
/// The page may be drawing `אלקים` where the sefer says `אלהים`
/// ([`crate::shemos`]), and the index holds what the sefer says. A scan of the
/// drawn words would mark every place for a form the shelf-wide list then
/// counts at zero. So the words are read as written, and the offsets are still
/// the page's: every one of those substitutions is one letter for one letter —
/// the invariant `shemos` asserts on every shem it knows — so a character
/// offset into the one is the same offset into the other.
///
/// # Why it needs no index
///
/// The same reason [`find`] gives: an index is a thing on disk that a fresh
/// install does not have, and *where is this word on the page I am reading* is
/// a question about a sefer that is already open.
///
/// # Why it is not cut at [`MOST`]
///
/// [`find`] is cut because a bar walks its places one at a time and says how
/// many there are. These are not walked: they are the marks on the page, and a
/// page has no line to say *the marks stop here* on. Cut at five hundred, a
/// reader in the second half of a long sefer was shown a word unlit that the
/// column beside them counted — and a place opened from that column, past the
/// five-hundredth, landed on its line with nothing marked. So every place is
/// handed back; the pane paints only the lines it is holding.
///
/// Measured on a pretend sefer of 20,000 lines that says the word in every
/// one of them, which is past the longest sefer on the shelf: 38 ms for the
/// scan and 2 MB for the answer. A word it says nowhere is 16 ms.
#[must_use]
pub fn said(sefer: &Open, form: &str, pointing: Pointing, style: girsa_cite::CiteStyle) -> Inside {
    let mut places = Vec::new();
    let mut total = 0;
    if form.is_empty() {
        return Inside { places, total };
    }
    for (at, segment) in sefer.segments.iter().enumerate() {
        let shown = Shown::of(&segment.text, pointing);
        let text = shown.text();
        let mut address = None;
        // Bytes to characters, kept in step with the walk: a token's span is in
        // bytes of the drawn text and the pane counts characters, and counting
        // from the start of the line for every match is the second walk
        // `girsa_search::snippet` was written to stop making.
        let (mut byte, mut character) = (0usize, 0usize);
        girsa_hebrew::for_each_token(text, |word, start, end| {
            if word != form {
                return;
            }
            total += 1;
            let (Some(run_up), Some(matched)) = (text.get(byte..start), text.get(start..end))
            else {
                return;
            };
            let from = character + run_up.chars().count();
            let to = from + matched.chars().count();
            (byte, character) = (end, to);
            let printed = address.get_or_insert_with(|| {
                crate::sending::printed_address_in(
                    &sefer.work,
                    Some(sefer.sections()),
                    &segment.id,
                    style,
                )
            });
            places.push(Found {
                id: segment.id.to_string(),
                at,
                address: printed.clone(),
                from,
                to,
            });
        });
    }
    Inside { places, total }
}

/// The words under a highlight, **as the sefer has them**.
///
/// What the reader selected is characters of the page, and the page is a
/// drawing: the pointing they asked for, the shemos rewritten. A concordance
/// asked about the drawn word would be asked about `אלקים`, which the shelf
/// does not say. So the highlight is taken back to the segment — through
/// [`Shown`], the one record of where each drawn character came from — and the
/// words are read there, markup off and pointing on.
///
/// `None` when the segment is not in this sefer or nothing is under the
/// highlight; never the nearest word.
#[must_use]
pub fn written_at(
    sefer: &Open,
    at: &girsa_corpus::segment::SegmentId,
    highlighted: std::ops::Range<usize>,
    pointing: Pointing,
) -> Option<String> {
    let segment = sefer.segments.get(sefer.position_of(at)?)?;
    let span = Shown::of(&segment.text, pointing).base_span(highlighted.start, highlighted.end)?;
    // The span may run across markup — a highlight that starts in a dibur
    // hamatchil and ends outside it — so the slice is drawn once more, which is
    // what takes the tags out of the middle of it.
    let slice: String = segment
        .text
        .chars()
        .skip(span.start)
        .take(span.end - span.start)
        .collect();
    Some(Shown::of(&slice, Pointing::Full).text().to_string())
}

/// A piece of text folded to what a person types, with the way back.
struct Folded {
    /// The folded characters.
    chars: Vec<char>,
    /// Per folded character, which character of the text it came from.
    at: Vec<usize>,
}

impl Folded {
    /// Where `wanted` sits in this, every time, **including overlaps**.
    ///
    /// Overlapping on purpose: `אאא` contains `אא` twice, and a find that
    /// reported one would be under-counting a real thing on the page. It is
    /// also what every editor's find does.
    fn every(&self, wanted: &[char]) -> Vec<usize> {
        if wanted.is_empty() || wanted.len() > self.chars.len() {
            return Vec::new();
        }
        (0..=self.chars.len() - wanted.len())
            .filter(|&at| self.chars[at..at + wanted.len()] == *wanted)
            .collect()
    }
}

/// Fold text the way both sides of a find are folded.
///
/// Marks out, punctuation and gershayim to nothing, runs of space to one
/// space, no leading space. The map back is per character, because that is the
/// only way an offset survives — see the note on `Shown`, which makes the same
/// argument one layer down.
fn fold(text: &str) -> Folded {
    let mut chars = Vec::new();
    let mut at = Vec::new();
    let mut after_a_space = true;
    for (index, ch) in text.chars().enumerate() {
        if girsa_hebrew::is_mark(ch) {
            continue;
        }
        if ch.is_whitespace() {
            if !after_a_space {
                chars.push(' ');
                at.push(index);
                after_a_space = true;
            }
            continue;
        }
        if !ch.is_alphanumeric() {
            // Gershayim, geresh, a comma, a maqaf. A person typing `שוע` means
            // `שו"ע`, and one typing `אתהשמים` does not mean `אֶת־הַשָּׁמַיִם`
            // — so a maqaf folds to nothing here and to a **space** in the
            // index (spec.md §9.1, and the README records why). Two different
            // questions: the index has to keep two words findable apart, and a
            // find bar has to match a phrase somebody is looking at.
            continue;
        }
        chars.push(ch);
        at.push(index);
        after_a_space = false;
    }
    while chars.last() == Some(&' ') {
        chars.pop();
        at.pop();
    }
    Folded { chars, at }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use girsa_cite::CiteStyle;

    fn sefer() -> Open {
        crate::pretend::sefer(
            "s",
            "ספר",
            &["סימן", "סעיף"],
            &[
                "בָּרוּךְ אַתָּה יְיָ אֱלֹהֵינוּ מֶלֶךְ הָעוֹלָם",
                "שֶׁהֶחֱיָנוּ וְקִיְּמָנוּ וְהִגִּיעָנוּ לַזְּמַן הַזֶּה",
                "וכתב בשו\"ע שהחינו על פרי חדש",
                "אין כאן כלום",
            ],
        )
    }

    fn found(query: &str) -> Vec<(usize, usize, usize)> {
        find(
            &sefer(),
            query,
            Pointing::Full,
            Shemos::AsWritten,
            CiteStyle::HebrewFull,
        )
        .places
        .into_iter()
        .map(|p| (p.at, p.from, p.to))
        .collect()
    }

    #[test]
    fn a_phrase_typed_bare_is_found_in_menukad_text() {
        // The whole point. Berakhot is fully menukad and a find that needed
        // `שֶׁהֶחֱיָנוּ` typed with its nikud is a find nobody would use.
        let hits = found("שהחינו");
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].0, 1);
        assert_eq!(hits[1].0, 2);
    }

    #[test]
    fn the_offsets_name_the_words_that_were_matched() {
        let sefer = sefer();
        let hits = find(
            &sefer,
            "שהחינו",
            Pointing::Full,
            Shemos::AsWritten,
            CiteStyle::HebrewFull,
        );
        for place in &hits.places {
            let shown = Shown::of(&sefer.segments[place.at].text, Pointing::Full);
            let words: String = shown
                .text()
                .chars()
                .skip(place.from)
                .take(place.to - place.from)
                .collect();
            // What was highlighted reads back as the word, pointing and all.
            let bare: String = words
                .chars()
                .filter(|c| !girsa_hebrew::is_mark(*c))
                .collect();
            assert_eq!(bare, "שהחינו", "{words}");
        }
    }

    #[test]
    fn gershayim_are_not_something_a_person_has_to_type() {
        assert_eq!(found("שוע").len(), 1);
        assert_eq!(found("שו\"ע").len(), 1);
    }

    #[test]
    fn a_phrase_of_several_words_is_one_match() {
        assert_eq!(found("שהחינו וקימנו").len(), 1);
        // And a phrase that is not there is not rounded to the nearest thing.
        assert!(found("שהחינו ומלכנו").is_empty());
    }

    #[test]
    fn nothing_typed_finds_nothing_rather_than_everything() {
        assert!(found("").is_empty());
        assert!(found("   ").is_empty());
        assert!(found("\"'").is_empty());
    }

    #[test]
    fn the_pointing_a_reader_has_off_does_not_move_the_offsets() {
        // The same words, found in the same lines, whichever way the page is
        // drawn — and the offsets are into **that** drawing, so the pane can
        // highlight what it is holding.
        for pointing in [Pointing::Full, Pointing::Nikud, Pointing::Plain] {
            let hits = find(
                &sefer(),
                "שהחינו",
                pointing,
                Shemos::AsWritten,
                CiteStyle::HebrewFull,
            );
            assert_eq!(hits.total, 2, "{pointing:?}");
            let sefer = sefer();
            for place in &hits.places {
                let shown = Shown::of(&sefer.segments[place.at].text, pointing);
                let words: String = shown
                    .text()
                    .chars()
                    .skip(place.from)
                    .take(place.to - place.from)
                    .collect();
                let bare: String = words
                    .chars()
                    .filter(|c| !girsa_hebrew::is_mark(*c))
                    .collect();
                assert_eq!(bare, "שהחינו", "{pointing:?}");
            }
        }
    }

    #[test]
    fn overlapping_matches_are_all_counted() {
        let sefer = crate::pretend::sefer("s", "ספר", &["סימן", "סעיף"], &["אאאא"]);
        let hits = find(
            &sefer,
            "אא",
            Pointing::Full,
            Shemos::AsWritten,
            CiteStyle::HebrewFull,
        );
        assert_eq!(hits.total, 3);
    }

    #[test]
    fn the_engines_hits_come_back_in_reading_order_and_each_place_once() {
        // The two things `where_marked` does that a `map` would not.
        //
        // **Order.** The engine answers by rank, which is right for a list you
        // read and wrong for a bar you walk down a page with — a reader
        // pressing ↓ expects the next one *below*, not the next best.
        //
        // **Once.** Two matched words that land on the same letters — the
        // engine marks a word and its own prefix, or one word twice in one
        // se'if — would otherwise be two stops that do not move.
        let sefer = sefer();
        let id = |n: usize| sefer.segments[n].id.clone();
        let hits = vec![
            // Deliberately out of order, which is what a ranked answer is.
            (id(2), vec!["שהחינו".to_string()]),
            (id(1), vec!["שהחינו".to_string(), "שהחינו".to_string()]),
        ];
        let found = where_marked(&sefer, &hits, Pointing::Full, CiteStyle::HebrewFull);
        let at: Vec<usize> = found.places.iter().map(|p| p.at).collect();
        assert_eq!(at, [1, 2], "reading order, not rank");
        assert_eq!(found.total, 2, "the same word twice is one place");
        // And the offsets are into the drawn text, exactly as `find`'s are.
        for place in &found.places {
            let shown = Shown::of(&sefer.segments[place.at].text, Pointing::Full);
            let words: String = shown
                .text()
                .chars()
                .skip(place.from)
                .take(place.to - place.from)
                .collect();
            let bare: String = words
                .chars()
                .filter(|c| !girsa_hebrew::is_mark(*c))
                .collect();
            assert_eq!(bare, "שהחינו");
        }
    }

    #[test]
    fn the_engines_word_is_found_on_a_page_that_draws_the_shem_changed() {
        // The engine's word is the sefer's: `אלהים`. The page, by default,
        // draws `אלקים`. Looking for the one in the other found the segment
        // and landed on nothing — the bar said how many lines there were and
        // had no place to stop on in any of them (FINDINGS.md F6).
        let sefer = words();
        let hits = vec![(sefer.segments[0].id.clone(), vec!["אלהים".to_string()])];
        let found = where_marked(&sefer, &hits, Pointing::Full, CiteStyle::HebrewFull);
        assert_eq!(found.total, 1);
        // The place is the same place however the page draws the shem — one
        // letter for one letter — and what is lit there is the word as drawn.
        let place = &found.places[0];
        for (shemos, drawn) in [(Shemos::AsWritten, "אלהים"), (Shemos::Changed, "אלקים")]
        {
            let lit: String = Shown::of(
                &crate::shemos::written(&sefer.segments[place.at].text, shemos),
                Pointing::Full,
            )
            .text()
            .chars()
            .skip(place.from)
            .take(place.to - place.from)
            .filter(|c| !girsa_hebrew::is_mark(*c))
            .collect();
            assert_eq!(lit, drawn, "{shemos:?}");
        }
    }

    #[test]
    fn a_hit_on_a_segment_this_sefer_does_not_have_is_left_out() {
        // The engine answers out of an index, and an index is built from a
        // corpus that may have moved under it. A place that is not here is
        // dropped rather than reported at position zero, which is where a
        // `unwrap_or_default` would have put it.
        let sefer = sefer();
        let elsewhere = girsa_corpus::segment::SegmentId::new(
            "s",
            vec!["99".into(), "9".into()],
            girsa_corpus::segment::Ordinal::root(99),
        );
        let found = where_marked(
            &sefer,
            &[(elsewhere, vec!["שהחינו".to_string()])],
            Pointing::Full,
            CiteStyle::HebrewFull,
        );
        assert_eq!(found.total, 0);
    }

    #[test]
    fn a_cut_list_still_reports_how_many_there_are() {
        // The rule the whole of §9.6 turns on: a list that stops must say it
        // stopped. Here that is the difference between *there are 500* and
        // *there are 500 shown*.
        let many: Vec<String> = (0..MOST + 20).map(|_| "מילה".to_string()).collect();
        let lines: Vec<&str> = many.iter().map(String::as_str).collect();
        let sefer = crate::pretend::sefer("s", "ספר", &["סימן", "סעיף"], &lines);
        let hits = find(
            &sefer,
            "מילה",
            Pointing::Full,
            Shemos::AsWritten,
            CiteStyle::HebrewFull,
        );
        assert_eq!(hits.places.len(), MOST);
        assert_eq!(hits.total, MOST + 20);
    }

    // --- one form, whole, and every place it stands (#48) --------------------

    fn words() -> Open {
        crate::pretend::sefer(
            "w",
            "ספר",
            &["סימן", "סעיף"],
            &[
                "וַיֹּאמֶר אֱלֹהִים יְהִי אוֹר וַיְהִי אוֹר",
                "אמר רבי אמר ויאמר לו",
                "<b>אור</b> לארבעה עשר בודקין את החמץ לאור הנר",
                "כי־אור הוא",
            ],
        )
    }

    fn places(typed: &str, pointing: Pointing) -> Vec<(usize, usize, usize)> {
        said(
            &words(),
            &girsa_hebrew::normalize(typed),
            pointing,
            CiteStyle::HebrewFull,
        )
        .places
        .into_iter()
        .map(|p| (p.at, p.from, p.to))
        .collect()
    }

    /// What the page shows at a place, drawn the way the pane draws it.
    fn drawn_at(sefer: &Open, at: usize, from: usize, to: usize, pointing: Pointing) -> String {
        let text = crate::shemos::written(&sefer.segments[at].text, Shemos::default());
        Shown::of(&text, pointing)
            .text()
            .chars()
            .skip(from)
            .take(to - from)
            .collect()
    }

    #[test]
    fn a_word_inside_another_word_is_not_that_word() {
        // The difference between this and the find bar, in one line of text:
        // `אמר רבי אמר ויאמר לו`. A find stops three times and a concordance
        // counts two, because `ויאמר` is a different form with a count of its own.
        let whole: Vec<usize> = places("אמר", Pointing::Full)
            .into_iter()
            .map(|p| p.0)
            .collect();
        assert_eq!(whole, [1, 1]);
        let inside = find(
            &words(),
            "אמר",
            Pointing::Full,
            Shemos::AsWritten,
            CiteStyle::HebrewFull,
        );
        assert_eq!(inside.total, 4, "the find bar, by contrast, looks inside");
        // And a prefix is not peeled: `לאור` is not `אור`.
        let light: Vec<usize> = places("אור", Pointing::Full)
            .into_iter()
            .map(|p| p.0)
            .collect();
        assert_eq!(light, [0, 0, 2, 3]);
    }

    #[test]
    fn a_form_is_found_however_the_page_points_it() {
        // Selected off a menukad page or typed bare, it is one form.
        assert_eq!(
            places("וַיֹּאמֶר", Pointing::Full),
            places("ויאמר", Pointing::Full)
        );
        let lines: Vec<usize> = places("ויאמר", Pointing::Full)
            .into_iter()
            .map(|p| p.0)
            .collect();
        assert_eq!(lines, [0, 1]);
    }

    #[test]
    fn a_maqaf_is_a_boundary_here_because_it_is_one_in_the_index() {
        // `כי־אור` is two words in the index (W11), so it is two here: the page
        // and the list are asked the same question or they are two concordances.
        assert!(places("אור", Pointing::Full).iter().any(|p| p.0 == 3));
        assert!(places("כיאור", Pointing::Full).is_empty());
    }

    #[test]
    fn the_offsets_are_the_whole_word_on_the_page_as_it_is_drawn() {
        let sefer = words();
        for pointing in [Pointing::Full, Pointing::Nikud, Pointing::Plain] {
            for (typed, bare) in [("ויאמר", "ויאמר"), ("אור", "אור"), ("אמר", "אמר")]
            {
                let here = places(typed, pointing);
                assert!(!here.is_empty(), "{typed} {pointing:?}");
                for (at, from, to) in here {
                    let seen: String = drawn_at(&sefer, at, from, to, pointing)
                        .chars()
                        .filter(|c| !girsa_hebrew::is_mark(*c))
                        .collect();
                    assert_eq!(seen, bare, "{typed} at line {at}, {pointing:?}");
                }
            }
        }
    }

    #[test]
    fn a_shem_is_found_as_the_sefer_writes_it_and_marked_where_the_page_draws_it() {
        // The page rewrites the shemos by default and the index does not, so a
        // scan of the drawn words would mark places for a form the list beside
        // it then counts at zero.
        assert_ne!(Shemos::default(), Shemos::AsWritten, "the default rewrites");
        let sefer = words();
        let here = places("אלהים", Pointing::Plain);
        assert_eq!(here.len(), 1);
        let (at, from, to) = here[0];
        // …and the offset is still the page's: what is under it is the same
        // word, with the one letter the page changed.
        assert_eq!(drawn_at(&sefer, at, from, to, Pointing::Plain), "אלקים");
    }

    #[test]
    fn what_is_not_one_word_is_in_no_place() {
        assert!(places("", Pointing::Full).is_empty());
        assert!(places("אמר רבי", Pointing::Full).is_empty());
    }

    #[test]
    fn every_place_is_marked_however_many_there_are() {
        // Three times the find bar's bound, over many lines and with one line
        // that says it twice — the shape of `ויאמר` in a long sefer. Cut at
        // `MOST`, the lines after the five-hundredth place were handed back
        // unmarked and nothing said so.
        let many = MOST * 3;
        let mut lines: Vec<String> = (0..many).map(|n| format!("שורה {n} ויהי אור")).collect();
        lines.push("אור ואור אחר, ולא מאור".to_string());
        lines.push("אור".to_string());
        let borrowed: Vec<&str> = lines.iter().map(String::as_str).collect();
        let sefer = crate::pretend::sefer("m", "ספר", &["סימן", "סעיף"], &borrowed);
        let here = said(&sefer, "אור", Pointing::Full, CiteStyle::HebrewFull);
        // One a line, then one — `ואור` and `מאור` are other words — then one.
        assert_eq!(here.total, many + 2);
        assert_eq!(here.places.len(), here.total, "a place was left unmarked");
        // In the sefer's order, and the last of them on the last line.
        assert!(here.places.windows(2).all(|pair| pair[0].at <= pair[1].at));
        let last = here.places.last().expect("a place");
        assert_eq!((last.at, last.from, last.to), (many + 1, 0, 3));
        // Each line of the long run is there once, and none of them skipped.
        let ats: Vec<usize> = here.places.iter().map(|place| place.at).collect();
        assert_eq!(ats, (0..many + 2).collect::<Vec<_>>());
    }

    #[test]
    fn a_highlight_is_read_back_as_the_sefer_has_it() {
        let sefer = words();
        let first = sefer.segments[0].id.clone();
        // The page is drawn bare and with the shem rewritten; the reader
        // highlights its second word, which the page shows as `אלקים`.
        assert_eq!(
            written_at(&sefer, &first, 6..11, Pointing::Plain).as_deref(),
            Some("אֱלֹהִים")
        );
        // A highlight that starts inside a dibur hamatchil and ends outside it
        // has markup in the middle of what it covers, and none in what is read.
        let third = sefer.segments[2].id.clone();
        assert_eq!(
            written_at(&sefer, &third, 0..10, Pointing::Full).as_deref(),
            Some("אור לארבעה")
        );
        // Nothing under the highlight is nothing, and never the nearest word.
        assert_eq!(written_at(&sefer, &first, 3..3, Pointing::Full), None);
        assert_eq!(written_at(&sefer, &first, 400..405, Pointing::Full), None);
    }
}
