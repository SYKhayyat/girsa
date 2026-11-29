//! How much of a thing is enough to show, and where the numbers live.
//!
//! Every one of these was a literal in the Tauri shell — `40` inside a call,
//! `const PAGE: usize = 25` beside one command, `const WORDS: usize = 90`
//! inside a function body — under a README that says the shell holds *"nothing
//! that decides anything"*. How many results a page has is a decision. So is
//! how many characters of a neighbouring sefer a sidebar row is allowed to
//! quote, and so is what happens at the cut.
//!
//! They are small numbers and none of them is subtle. That is exactly why they
//! drifted: nobody rereads a `40`.

/// How many results to a page.
///
/// Enough that scrolling is rare and few enough that the count under the box
/// stays honest about what you are looking at.
pub const A_PAGE: usize = 25;

/// How many seforim the shelf offers while you type.
///
/// The picker shows a list, not a result set: past about forty a reader has
/// stopped reading and started typing more.
pub const NAMES_OFFERED: usize = 40;

/// How many characters of the far end of a link a sidebar row may quote.
///
/// A row names the sefer and the place; the first words are a courtesy so the
/// reader can tell a Rashi about the word from a Rashi about the sugya without
/// opening it. Long enough to be that, short enough that ten rows are still a
/// list.
pub const FIRST_WORDS: usize = 90;

/// How many characters of a line a concordance row shows around its word.
///
/// A concordance is read **down**, not across: the reader is looking for the
/// place they mean among forty that say the same word, and what tells two of
/// them apart is the handful of words on either side. A row the width of a
/// search result (`girsa_search::snippet::WIDTH`, 220) is six lines of a docked
/// column and makes forty places a scroll of two hundred and forty.
pub const AROUND_A_WORD: usize = 110;

/// What a cut looks like.
const CUT: char = '…';

/// The first [`FIRST_WORDS`] characters, with an ellipsis **only if something
/// was cut off**.
///
/// Characters, not bytes: Hebrew is two bytes a letter and a byte count would
/// land mid-character about half the time. The conditional ellipsis is the part
/// worth having a function for — a short comment that arrives with a trailing
/// `…` reads as a comment the application truncated, and the reader goes
/// looking for words that were never there.
#[must_use]
pub fn first_words(text: &str) -> String {
    shortened(text, FIRST_WORDS)
}

/// A line's runs, cut to [`AROUND_A_WORD`] characters around the first match.
///
/// The window opens a quarter of its width before the match, because a word
/// with no run-up is harder to place than one with three words in front of it —
/// the same proportion `girsa_search::snippet` uses, for the same reason. With
/// no match at all the window is the opening, which is the only honest choice.
///
/// **Cut out of the runs, not out of the text.** A window taken from the
/// segment as stored lands inside `<small>` about as often as it lands between
/// words, and what the reader then sees is `mall>` in front of a pasuk. The
/// markup is already gone by the time there are runs, and every run keeps what
/// it was — a match inside a dibur hamatchil is still both.
///
/// A line break inside the window becomes a space: a row of a list is one
/// line, and two words either side of a `<br>` are still two words.
///
/// The ellipsis is a run of its own and only where something was cut, for the
/// reason [`first_words`] gives.
#[must_use]
pub fn around(runs: Vec<crate::display::Run>) -> Vec<crate::display::Run> {
    around_within(runs, AROUND_A_WORD)
}

/// [`around`] at any width.
#[must_use]
pub fn around_within(runs: Vec<crate::display::Run>, width: usize) -> Vec<crate::display::Run> {
    use crate::display::{Run, Style};

    let lengths: Vec<usize> = runs
        .iter()
        .map(|run| match run.style {
            Style::Break => 1,
            _ => run.text.chars().count(),
        })
        .collect();
    let total: usize = lengths.iter().sum();
    let first_hit = runs
        .iter()
        .zip(&lengths)
        .scan(0usize, |before, (run, len)| {
            let at = *before;
            *before += len;
            Some((run.hit, at))
        })
        .find_map(|(hit, at)| hit.then_some(at));
    let from = first_hit.map_or(0, |at| at.saturating_sub(width / 4));
    let to = total.min(from.saturating_add(width));

    let plain = |text: String| Run {
        text,
        style: Style::Plain,
        hit: false,
        cite: None,
    };
    let mut out = Vec::new();
    if from > 0 {
        out.push(plain(CUT.to_string()));
    }
    let mut at = 0usize;
    for (run, len) in runs.into_iter().zip(lengths) {
        let (starts, ends) = (at, at + len);
        at = ends;
        if ends <= from || starts >= to {
            continue;
        }
        if run.style == Style::Break {
            out.push(plain(" ".to_string()));
            continue;
        }
        let skip = from.saturating_sub(starts);
        let take = to.min(ends) - starts.max(from);
        let text: String = run.text.chars().skip(skip).take(take).collect();
        out.push(Run { text, ..run });
    }
    if to < total {
        out.push(plain(CUT.to_string()));
    }
    out
}

/// [`first_words`] at any length.
#[must_use]
pub fn shortened(text: &str, most: usize) -> String {
    let mut out: String = text.chars().take(most).collect();
    if text.chars().count() > most {
        out.push(CUT);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_cut_means_nothing_added() {
        assert_eq!(shortened("מאימתי", 10), "מאימתי");
    }

    #[test]
    fn exactly_the_limit_is_not_a_cut() {
        // Off by one here is a permanent ellipsis on every row that happens to
        // be exactly the limit, which is the length rows cluster at.
        let text: String = "א".repeat(FIRST_WORDS);
        assert_eq!(first_words(&text), text);
        assert!(!first_words(&text).ends_with(CUT));
    }

    #[test]
    fn one_over_is() {
        let text: String = "א".repeat(FIRST_WORDS + 1);
        let cut = first_words(&text);
        assert!(cut.ends_with(CUT));
        assert_eq!(
            cut.chars().count(),
            FIRST_WORDS + 1,
            "the words plus the mark"
        );
    }

    #[test]
    fn it_counts_letters_and_not_bytes() {
        // Every letter here is two bytes. A byte count would cut this in half
        // and land inside a letter.
        let text = "מאימתי קורין את שמע בערבית";
        assert_eq!(shortened(text, 6), "מאימתי…");
        assert_eq!(shortened(text, 6).chars().count(), 7);
    }

    #[test]
    fn the_numbers_are_the_ones_the_window_was_using() {
        // Moved, not changed. A refactor that quietly re-tunes a page size is
        // two changes reported as one.
        assert_eq!(A_PAGE, 25);
        assert_eq!(NAMES_OFFERED, 40);
        assert_eq!(FIRST_WORDS, 90);
    }

    fn run(text: &str, hit: bool) -> crate::display::Run {
        crate::display::Run {
            text: text.to_string(),
            style: crate::display::Style::Plain,
            hit,
            cite: None,
        }
    }

    fn said(runs: &[crate::display::Run]) -> String {
        runs.iter()
            .map(|run| {
                if run.hit {
                    format!("[{}]", run.text)
                } else {
                    run.text.clone()
                }
            })
            .collect()
    }

    #[test]
    fn a_short_line_is_the_whole_line_and_says_nothing_was_cut() {
        let runs = vec![
            run("יתגבר ", false),
            run("כארי", true),
            run(" לעמוד", false),
        ];
        assert_eq!(said(&around_within(runs, 40)), "יתגבר [כארי] לעמוד");
    }

    #[test]
    fn a_long_line_is_cut_around_the_word_and_not_from_its_opening() {
        // The match is 60 characters in. A row that showed the first forty would
        // be a row that does not contain the word it is listed under.
        let before = "ד".repeat(60);
        let after = "ב".repeat(60);
        let runs = vec![run(&before, false), run("כארי", true), run(&after, false)];
        let cut = around_within(runs, 40);
        let shown = said(&cut);
        assert!(shown.contains("[כארי]"), "{shown}");
        assert!(shown.starts_with(CUT) && shown.ends_with(CUT), "{shown}");
        // A quarter of the width in front of it, the rest behind: forty
        // characters of the line, and the two marks that say it was cut.
        assert_eq!(shown.chars().filter(|c| *c == 'ד').count(), 10, "{shown}");
        assert_eq!(shown.chars().filter(|c| *c == 'ב').count(), 26, "{shown}");
    }

    #[test]
    fn a_match_near_the_end_is_cut_only_at_the_front() {
        let before = "ד".repeat(60);
        let runs = vec![run(&before, false), run("כארי", true)];
        let shown = said(&around_within(runs, 40));
        assert!(shown.starts_with(CUT), "{shown}");
        assert!(shown.ends_with("[כארי]"), "{shown}");
    }

    #[test]
    fn a_run_keeps_what_it_was_when_the_window_cuts_through_it() {
        // A match inside a dibur hamatchil is both, and still both in the row.
        let opening = crate::display::Run {
            text: "כארי".to_string(),
            style: crate::display::Style::Opening,
            hit: true,
            cite: None,
        };
        let runs = vec![
            run(&"א".repeat(30), false),
            opening,
            run(&"ב".repeat(30), false),
        ];
        let cut = around_within(runs, 20);
        let word = cut.iter().find(|run| run.hit);
        assert_eq!(
            word.map(|run| &run.style),
            Some(&crate::display::Style::Opening)
        );
        assert_eq!(word.map(|run| run.text.as_str()), Some("כארי"));
    }

    #[test]
    fn with_no_match_the_window_is_the_opening() {
        let runs = vec![run(&"א".repeat(50), false)];
        let shown = said(&around_within(runs, 20));
        assert_eq!(shown, format!("{}{CUT}", "א".repeat(20)));
    }

    #[test]
    fn a_line_break_inside_the_window_is_a_space() {
        let br = crate::display::Run {
            text: String::new(),
            style: crate::display::Style::Break,
            hit: false,
            cite: None,
        };
        let runs = vec![run("יתגבר", false), br, run("כארי", true)];
        assert_eq!(said(&around_within(runs, 40)), "יתגבר [כארי]");
    }
}
