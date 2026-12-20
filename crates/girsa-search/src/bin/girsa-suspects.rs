//! The OCR queue: a batch job over the whole library (BUILDER.md W21).
//!
//! ```sh
//! cargo run --release -p girsa-search --bin girsa-suspects -- index personal
//! cargo run --release -p girsa-search --bin girsa-suspects -- index personal --common 5000
//! ```
//!
//! It reads the **index's term dictionary** rather than the corpus: tantivy has
//! already counted every word of every segment, and a second pass over five
//! million segments to arrive at the same table would be an hour for nothing.
//!
//! What it writes is `personal/suspects.jsonl` — yours, beside your corrections
//! — and it **keeps every decision already on that file** (see
//! `girsa_fix::suspect::Queue::refresh`). A batch job that forgot what you had
//! dismissed would hand you the same four thousand candidates every time the
//! corpus was updated, and you would stop running it.
//!
//! Nothing here corrects anything. Every line it writes is a question.

// A tally is printed at the end; this is a command-line tool.
#![allow(clippy::print_stderr, clippy::print_stdout)]

use std::path::{Path, PathBuf};
use std::time::Instant;

use girsa_fix::suspect::{hunt, Queue, Settings, Suspect, Vocabulary};
use girsa_plain::argv::{self, Argv};
use girsa_search::index::SearchIndex;

/// How many places to record per candidate.
///
/// Enough to go and look, and not so many that a word appearing in a thousand
/// segments — which by definition it does not — could bloat the file.
const PLACES: usize = 3;

const USAGE: &str = "\
usage: girsa-suspects <index> <personal> [--rare 1] [--common 10000] [--shortest 4]

  Finds words that are almost certainly scanning errors and writes them to
  <personal>/suspects.jsonl as a ranked queue. Corrects nothing.

  --rare N               a word seen this often or less is a suspect
  --common N             a word seen this often or more is what it is a typo of
  --shortest N           the shortest word worth looking at";

fn main() -> std::process::ExitCode {
    let typed: Vec<String> = std::env::args().skip(1).collect();
    if Argv::wants_help(&typed) {
        return argv::asked(USAGE);
    }
    let args = match Argv::of(typed, &[], &["--rare", "--common", "--shortest"]) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return argv::refuse(USAGE);
        }
    };
    let (Some(index), Some(personal)) = (args.word(0), args.word(1)) else {
        return argv::refuse(USAGE);
    };
    let settings = match settings_of(&args) {
        Ok(settings) => settings,
        Err(e) => {
            eprintln!("{e}");
            return argv::refuse(USAGE);
        }
    };

    match run(Path::new(index), &PathBuf::from(personal), settings) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// The thresholds, from options that take a number either way round.
///
/// # Errors
///
/// If one of them is not a number. The old `flag` was
/// `args.get(at + 1)?.parse().ok()`, so `--common banana` silently kept the
/// default of 10,000 and the run went on to report a queue built under
/// settings nobody had asked for. It also meant `--common=5000` matched
/// nothing at all, because the token compared was the whole `--common=5000`.
fn settings_of(args: &Argv) -> Result<Settings, girsa_plain::argv::ArgvError> {
    let mut settings = Settings::default();
    if let Some(at) = args.number("--common")? {
        settings.common_at = at;
    }
    if let Some(at) = args.number("--rare")? {
        settings.rare_at = at;
    }
    if let Some(at) = args.number("--shortest")? {
        settings.shortest = at;
    }
    Ok(settings)
}

fn run(index: &Path, personal: &Path, settings: Settings) -> Result<(), String> {
    let began = Instant::now();
    let index = SearchIndex::open(index).map_err(|e| e.to_string())?;

    let words = index.vocabulary().map_err(|e| e.to_string())?;
    let mut vocabulary = Vocabulary::default();
    for (word, count) in words {
        vocabulary.add(&word, count);
    }
    println!(
        "{} words in the index, read in {:.1}s",
        vocabulary.len(),
        began.elapsed().as_secs_f32()
    );

    let hunting = Instant::now();
    let mut found = hunt(&vocabulary, settings);
    println!(
        "{} candidates in {:.1}s — a word seen {} time(s) or fewer, one letter from one seen {} or more",
        found.len(),
        hunting.elapsed().as_secs_f32(),
        settings.rare_at,
        settings.common_at
    );

    // Where to go and look. Asked of the index one candidate at a time, which
    // is a rare word and therefore one or two segments each. Each place's
    // words are the only context this batch job has, so verify there.
    let mut nowhere = 0usize;
    let mut verified = 0usize;
    let mut context_checked = 0usize;
    for suspect in &mut found {
        match index.words(&suspect.rare) {
            Ok(hits) => {
                if hits.is_empty() {
                    nowhere += 1;
                }
                if let Some(first) = hits.first() {
                    suspect.verify_context(&first.text);
                    context_checked += 1;
                    if suspect.context == Some(true) {
                        verified += 1;
                    }
                }
                suspect.places = hits.into_iter().take(PLACES).map(|hit| hit.id).collect();
            }
            Err(e) => return Err(format!("looking for {}: {e}", suspect.rare)),
        }
    }
    if nowhere > 0 {
        // Reported rather than swallowed: a word the term dictionary has and
        // the search cannot find is a disagreement inside the index, and it is
        // worth knowing about even though it costs only a queue row.
        println!("{nowhere} candidates the search could not place");
    }

    let confusions = found.iter().filter(|s| s.confusion.is_some()).count();
    let (mut queue, trouble) = Queue::open(personal);
    for line in trouble {
        eprintln!("{line}");
    }
    let refreshed = queue.refresh(found).map_err(|e| e.to_string())?;

    println!(
        "{}",
        summary(refreshed.found, confusions, context_checked, verified)
    );
    println!(
        "{} new · {} already decided · {} kept from a corpus that has changed",
        refreshed.fresh, refreshed.decided_before, refreshed.gone
    );
    println!(
        "{} waiting to be looked at → {}",
        queue.waiting(),
        queue.path().display()
    );

    for suspect in queue.ranked(10) {
        println!("  {}", one_line(suspect));
    }
    Ok(())
}

fn summary(found: usize, confusions: usize, context_checked: usize, verified: usize) -> String {
    format!(
        "{found} in the queue, {confusions} of them a known confusion of shapes; context checked on {context_checked}, agreed on {verified}"
    )
}

fn one_line(suspect: &Suspect) -> String {
    let pair = suspect
        .confusion
        .as_deref()
        .map_or_else(String::new, |c| format!(" [{c}]"));
    let place = suspect
        .places
        .first()
        .map_or_else(String::new, |id| format!("  {id}"));
    format!(
        "{} ({}) → {} ({}){pair}{place}",
        suspect.rare, suspect.rare_count, suspect.common, suspect.common_count
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use girsa_fix::suspect::Edit;

    #[test]
    fn the_summary_prints_the_false_offer_measurement_with_every_run() {
        let line = summary(4, 1, 4, 2);
        assert!(line.contains("context checked on 4, agreed on 2"), "{line}");
        assert!(line.contains("4 in the queue"), "{line}");
    }

    #[test]
    fn one_line_shows_context_and_confusion_when_present() {
        let mut suspect = Suspect::new("הרבר", "הדבר", 1, 12_000, Edit::Letter);
        suspect.verify_context("הדבר הזה הרבר");
        let line = one_line(&suspect);
        assert!(line.contains("[ד/ר]"), "{line}");
        assert!(line.contains("הרבר (1) → הדבר (12000)"), "{line}");
    }
}
