//! `PLAN.md` says of each issue one thing, and the ordered plan leaves nothing
//! unfinished out.
//!
//! # Why this is a test
//!
//! Lamdan item 8 (#30, `audit/README.md`): the machine that keeps prose true
//! to the tree is wired to a few documents and the rest drifts. `PLAN.md` is the
//! document every worker session opens first, and its rule is *top unchecked
//! item only*. On 1 December 2026 it had six issues written down as done, each
//! with an entry of its own, and listed again lower down on a line with an open
//! box: #15, #26, #32, #48, #51 and #53. Three more, #22, #44 and #46, had an
//! entry saying what was left and stood on the same open line beside features
//! nobody had started, and #52 joined them the day its entry was written. A
//! session that follows the rule is sent to work that is finished, and the
//! only thing that tells it so is the reader who sent it.
//!
//! None of that is a judgement about the work. It is one file disagreeing with
//! itself, which is the kind of thing a program can see.
//!
//! # What it holds
//!
//! 1. An issue with an entry of its own, done or partly done, is not also
//!    named on a line whose box is open.
//! 2. Every issue `PLAN.md` still calls open or partly done, and every finding
//!    `FINDINGS.md` still calls open, is placed in the newest ordered plan under
//!    `docs/`. *Every unfinished item* is then something the tree checks and not
//!    something the author of the plan remembers.
//!
//! # What it does not hold
//!
//! Whether a ticked box is true. A commit that says *closes #30* and ticks
//! nothing is how the six above came about, and this does not read commits: a
//! check that needs the history fails in a shallow clone, which is what CI
//! has. It also does not judge the order the ordered plan gives, only that
//! nothing is missing from it.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The repository root, from this crate's manifest.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|e| panic!("the repository root resolves: {e}"))
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// What the box in front of an item says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    Partial,
    Done,
}

/// One `- [ ]` item, with the lines under it joined on.
#[derive(Debug)]
struct Item {
    state: State,
    /// The line the item starts on, counted from one.
    line: usize,
    text: String,
}

/// The items of a plan: a line that opens with a box, and the indented lines
/// below it.
fn items(plan: &str) -> Vec<Item> {
    let mut found: Vec<Item> = Vec::new();
    let mut inside = false;
    for (at, line) in plan.lines().enumerate() {
        let state = [
            ("- [ ] ", State::Open),
            ("- [~] ", State::Partial),
            ("- [x] ", State::Done),
        ]
        .into_iter()
        .find_map(|(mark, state)| line.strip_prefix(mark).map(|rest| (state, rest)));
        if let Some((state, rest)) = state {
            found.push(Item {
                state,
                line: at + 1,
                text: rest.trim().to_string(),
            });
            inside = true;
        } else if inside && line.starts_with("  ") {
            let item = found.last_mut().expect("an item is open");
            item.text.push(' ');
            item.text.push_str(line.trim());
        } else {
            inside = false;
        }
    }
    found
}

/// The issue number written at the front of `text` as `#N`, and what follows.
fn number_at_the_front(text: &str) -> Option<(u32, &str)> {
    let digits = text.strip_prefix('#')?;
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    let number = digits[..end].parse().ok()?;
    Some((number, &digits[end..]))
}

/// Every `#N` in a stretch of text, wherever it stands.
fn numbers(text: &str) -> Vec<u32> {
    text.char_indices()
        .filter(|(_, c)| *c == '#')
        .filter_map(|(at, _)| number_at_the_front(&text[at..]))
        .map(|(number, _)| number)
        .collect()
}

/// The text with everything inside round brackets taken out.
///
/// A bracket on an open line is where the line says what it is *not* asking
/// for: `(closed, landed with #70)`, `(went with #17)`.
fn outside_brackets(text: &str) -> String {
    let mut depth = 0usize;
    let mut kept = String::new();
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => kept.push(c),
            _ => {}
        }
    }
    kept
}

/// The issues an item is the entry *for*: the numbers its heading opens with.
///
/// The heading runs to the first dash, full stop, colon or bracket. Inside it a
/// number counts only at the front of a clause, so `#59 merge, #58 cache, #57
/// anchor` is three issues and `#72 the recount, so #68's first move` is one:
/// an entry mentions other issues all the time and is not an entry for them.
fn led_by(text: &str) -> Vec<u32> {
    let text = match text.find(": #") {
        Some(at) if !text.starts_with('#') && at < 24 => &text[at + 2..],
        _ => text,
    };
    let end = [" \u{2014} ", ". ", ": ", " ("]
        .iter()
        .filter_map(|stop| text.find(stop))
        .min()
        .unwrap_or(text.len());
    let mut led = Vec::new();
    for clause in text[..end].split(", ") {
        let mut rest = clause;
        while let Some((number, after)) = number_at_the_front(rest) {
            led.push(number);
            match after.strip_prefix('/') {
                Some(next) => rest = next,
                None => break,
            }
        }
    }
    led
}

/// The issues each kind of line speaks for, with the line that does.
struct Plan {
    /// Issue to the line of its own entry, done or partly done.
    entered: BTreeMap<u32, (State, usize)>,
    /// Issue to the open line that names it.
    open: BTreeMap<u32, usize>,
}

fn plan_of(text: &str) -> Plan {
    let mut plan = Plan {
        entered: BTreeMap::new(),
        open: BTreeMap::new(),
    };
    for item in items(text) {
        if item.state == State::Open {
            for number in numbers(&outside_brackets(&item.text)) {
                plan.open.entry(number).or_insert(item.line);
            }
        } else {
            for number in led_by(&item.text) {
                plan.entered
                    .entry(number)
                    .or_insert((item.state, item.line));
            }
        }
    }
    plan
}

/// The newest ordered plan under `docs/`, by the date in its name.
fn ordered_plan(root: &Path) -> PathBuf {
    let mut dated: Vec<PathBuf> = std::fs::read_dir(root.join("docs"))
        .expect("docs/ is a directory")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.starts_with("PLAN-")
                        && Path::new(name)
                            .extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
                })
        })
        .collect();
    dated.sort();
    dated
        .pop()
        .expect("docs/ holds an ordered plan, PLAN-<date>.md")
}

/// The findings `FINDINGS.md`'s table still calls open: `| F16 | ... | open ...`.
fn open_findings(findings: &str) -> Vec<String> {
    findings
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let name = *cells.get(1)?;
            let state = *cells.get(3)?;
            let is_a_finding = name.len() > 1
                && name.starts_with('F')
                && name[1..].chars().all(|c| c.is_ascii_digit());
            (is_a_finding && state.starts_with("open")).then(|| name.to_string())
        })
        .collect()
}

/// Whether `name` stands in `text` as a whole word: `F1` is not in `F16`.
fn names(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, found)| {
        !text[at + found.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
    })
}

#[test]
fn the_reader_of_the_plan_reads_the_headings_this_tree_writes() {
    // The check below is only worth something if the reader finds what is
    // there. These are the shapes `PLAN.md` actually uses for a heading.
    let sample = "\
- [x] #43 anchor binding surviving re-segmentation (unblocks #44\u{2013}#48). (High)
  Landed, with #35 beside it.
- [x] #59 merge drops unserializable, #58 negative-cache poison, #57 anchor
  substring-match \u{2014} all three landed: `ffe186a`.
- [x] #78/#79 the mutation tool's debris, and what it put into HEAD.
- [x] #72 both programs counted in `lib.rs` alone, so #68's first move put the
  number one behind \u{2014} and wrote it back.
- [x] Features: #63 smart navigation \u{2014} all four surfaces.
- [~] #22 the grab-bag, item 5 of 7 only: a file off DOS.
not part of the item above, #99
- [ ] #31 companions, #27 header (closed \u{2014} landed with #70), #36/#37 interop.
- [ ] Found and not filed (written up elsewhere):
  F16 wants a ruling. (F1 went with #17.)
";
    let plan = plan_of(sample);
    let entered: Vec<u32> = plan.entered.keys().copied().collect();
    assert_eq!(
        entered,
        [22, 43, 57, 58, 59, 63, 72, 78, 79],
        "an entry is for the issues its heading opens with, and no others"
    );
    assert_eq!(plan.entered[&22].0, State::Partial);
    assert_eq!(plan.entered[&43], (State::Done, 1));
    let open: Vec<u32> = plan.open.keys().copied().collect();
    assert_eq!(
        open,
        [27, 31, 36, 37],
        "an open line names what stands outside its brackets"
    );

    let table = "| F6 | a thing | fixed, `0b491eb`; F16 is what it left |\n\
                 | F16 | another | open \u{2014} it wants a ruling |\n\
                 | F18 | a third | open |\n";
    assert_eq!(open_findings(table), ["F16", "F18"]);
    assert!(names("F16, then F18.", "F18"));
    assert!(!names("F16, then F18.", "F1"), "F1 is not in F16");
}

#[test]
fn an_issue_with_an_entry_of_its_own_is_not_also_on_an_open_line() {
    let plan = plan_of(&read(&repo().join("PLAN.md")));
    assert!(
        plan.entered.len() >= 30 && !plan.open.is_empty(),
        "PLAN.md was read and next to nothing was found in it: {} entries, {} open",
        plan.entered.len(),
        plan.open.len()
    );
    let twice: Vec<String> = plan
        .open
        .iter()
        .filter_map(|(number, open_at)| {
            let (state, entered_at) = plan.entered.get(number)?;
            let said = match state {
                State::Done => "is done",
                _ => "has an entry saying what is left",
            };
            Some(format!(
                "  - #{number} {said} at line {entered_at} and is listed as open at line {open_at}"
            ))
        })
        .collect();
    assert!(
        twice.is_empty(),
        "PLAN.md says two things about one issue:\n{}\n\nA session that takes the top \
         unchecked item is sent to these. Take each off the open line; its own entry \
         is where what is left of it is written.",
        twice.join("\n")
    );
}

#[test]
fn every_unfinished_issue_is_placed_in_the_ordered_plan() {
    let root = repo();
    let plan = plan_of(&read(&root.join("PLAN.md")));
    let ordered_at = ordered_plan(&root);
    let ordered = read(&ordered_at);
    let placed = numbers(&ordered);

    let mut unfinished: Vec<(String, String)> = plan
        .open
        .iter()
        .map(|(number, line)| (format!("#{number}"), format!("open at PLAN.md line {line}")))
        .collect();
    for (number, (state, line)) in &plan.entered {
        if *state == State::Partial {
            unfinished.push((
                format!("#{number}"),
                format!("partly done at PLAN.md line {line}"),
            ));
        }
    }
    assert!(
        unfinished.len() >= 5,
        "PLAN.md calls {} things unfinished, which is a plan that was not read",
        unfinished.len()
    );

    let mut left_out: Vec<String> = unfinished
        .iter()
        .filter(|(name, _)| {
            let number: u32 = name[1..].parse().expect("an issue number");
            !placed.contains(&number)
        })
        .map(|(name, said)| format!("  - {name}, {said}"))
        .collect();
    for finding in open_findings(&read(&root.join("FINDINGS.md"))) {
        if !names(&ordered, &finding) {
            left_out.push(format!("  - {finding}, open in FINDINGS.md"));
        }
    }
    assert!(
        left_out.is_empty(),
        "unfinished and not in the ordered plan, {}:\n{}\n\nAn item with no place in the \
         order is an item nobody is going to reach.",
        ordered_at
            .strip_prefix(&root)
            .unwrap_or(&ordered_at)
            .display(),
        left_out.join("\n")
    );
}
