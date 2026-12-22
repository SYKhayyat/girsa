//! How a page of search results is arranged for the window.
//!
//! Three decisions used to live in `app/src/search.ts` — which reading surface
//! comes first (F11), how the hits group by sefer (F1), and which seforim a
//! result set holds for *save these results as a folder* (F5). They are
//! decisions about the answer and not about drawing it, so they are made here
//! and the window applies the order it is given.
//!
//! Every index in this module is an index into the hits as they arrived. The
//! window keeps the rows in that order and draws `hits[index]`, so an
//! arrangement never copies a hit or moves its text.

use serde::Serialize;

use crate::view::HitRow;

/// One sefer's rows in a grouping, as indices into the hits as answered.
///
/// `hits` is in the order the grouping was asked for, which is the engine's
/// order or the best-form order — the same order the rows would be drawn in
/// ungrouped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupSpan {
    pub work: String,
    pub title: String,
    pub hits: Vec<usize>,
}

/// One sefer in a result set, for saving the set as a folder (F5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkRef {
    pub work: String,
    pub title: String,
}

/// One word form the search actually matched, and how many rows it answered.
///
/// The disclosure F7 asks for: a *part of a word* search returns rows that do
/// not contain what was typed, and a reader is owed the words that did answer
/// rather than a count of rows they cannot explain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FormRow {
    pub text: String,
    pub count: usize,
}

/// How many distinct matched forms the header names before counting the rest.
pub const FORMS_NAMED: usize = 8;

/// The arrangements of one page of hits.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Arranged {
    /// Hit indices by reading surface, best first, keeping the engine's order
    /// within one kind (F11).
    pub best_form: Vec<usize>,
    /// The hits grouped by sefer, in the order each sefer first answered (F1).
    pub groups: Vec<GroupSpan>,
    /// The same grouping over [`Arranged::best_form`] — because a reader who
    /// turned *best form first* on and then grouped is looking at groups whose
    /// first row is the best form of that sefer, not whichever row the score
    /// happened to put first.
    pub best_groups: Vec<GroupSpan>,
    /// The distinct seforim in the result set, in first-appearance order.
    pub works: Vec<WorkRef>,
    /// The forms that actually answered, most frequent first (F7).
    pub forms: Vec<FormRow>,
    /// Distinct forms beyond the named ones, counted and not dropped.
    pub forms_more: usize,
}

impl Arranged {
    /// Work out every arrangement of one page of hits.
    #[must_use]
    pub fn of(hits: &[HitRow]) -> Self {
        let best_form = best_form_order(hits);
        let as_answered: Vec<usize> = (0..hits.len()).collect();
        let (forms, forms_more) = forms_of(hits);
        Self {
            groups: groups_of(hits, &as_answered),
            best_groups: groups_of(hits, &best_form),
            best_form,
            works: works_of(hits),
            forms,
            forms_more,
        }
    }
}

/// Where a hit's reading surface stands (F11): typeset first, then text, then
/// OCR-read text, and the raw scan last. Kept as a sort rather than a score so
/// the engine's ranking still decides inside a kind.
#[must_use]
pub fn best_form_rank(hit: &HitRow) -> u8 {
    if hit.page.is_some() {
        3
    } else if hit.by.is_none() {
        0
    } else if hit.guessed {
        2
    } else {
        1
    }
}

/// Hit indices ordered by [`best_form_rank`], stable within one kind.
#[must_use]
pub fn best_form_order(hits: &[HitRow]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..hits.len()).collect();
    // `sort_by_key` is a stable sort: two rows of one kind keep the order the
    // engine gave them.
    order.sort_by_key(|&at| hits.get(at).map_or(u8::MAX, best_form_rank));
    order
}

/// Group `order` by the sefer each hit belongs to, keeping first-appearance
/// order of the seforim and of the rows inside each.
fn groups_of(hits: &[HitRow], order: &[usize]) -> Vec<GroupSpan> {
    let mut groups: Vec<GroupSpan> = Vec::new();
    for &at in order {
        let Some(hit) = hits.get(at) else {
            continue;
        };
        if let Some(group) = groups.iter_mut().find(|group| group.work == hit.at.work) {
            group.hits.push(at);
        } else {
            groups.push(GroupSpan {
                work: hit.at.work.clone(),
                title: hit.at.title.clone(),
                hits: vec![at],
            });
        }
    }
    groups
}

/// One row per sefer, in the order the results first named it.
fn works_of(hits: &[HitRow]) -> Vec<WorkRef> {
    let mut works: Vec<WorkRef> = Vec::new();
    for hit in hits {
        if !works.iter().any(|work| work.work == hit.at.work) {
            works.push(WorkRef {
                work: hit.at.work.clone(),
                title: hit.at.title.clone(),
            });
        }
    }
    works
}

/// The forms that answered, counted across the page, most frequent first and
/// first appearance on a tie. Empty words are not forms.
fn forms_of(hits: &[HitRow]) -> (Vec<FormRow>, usize) {
    let mut forms: Vec<FormRow> = Vec::new();
    for hit in hits {
        for word in &hit.marked {
            let text = word.trim();
            if text.is_empty() {
                continue;
            }
            if let Some(row) = forms.iter_mut().find(|row| row.text == text) {
                row.count += 1;
            } else {
                forms.push(FormRow {
                    text: text.to_string(),
                    count: 1,
                });
            }
        }
    }
    // Stable, so equally frequent forms keep the order they first answered in.
    forms.sort_by_key(|row| std::cmp::Reverse(row.count));
    let more = forms.len().saturating_sub(FORMS_NAMED);
    forms.truncate(FORMS_NAMED);
    (forms, more)
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::view::AtRow;

    /// One hit with only the fields these decisions read.
    fn hit(
        work: &str,
        title: &str,
        page: Option<usize>,
        by: Option<&str>,
        guessed: bool,
    ) -> HitRow {
        HitRow {
            at: AtRow {
                id: format!("girsa:{work}#1"),
                work: work.to_string(),
                title: title.to_string(),
                address: "1".to_string(),
                written: None,
                era: None,
            },
            runs: Vec::new(),
            page,
            by: by.map(str::to_string),
            guessed,
            marked: Vec::new(),
            marked_normalized: Vec::new(),
        }
    }

    #[test]
    fn typeset_ranks_before_text_ocr_text_and_scans() {
        let typeset = hit("w", "w", None, None, false);
        let text = hit("w", "w", None, Some("embedded"), false);
        let ocr_text = hit("w", "w", None, Some("tesseract"), true);
        let scan = hit("w", "w", Some(3), Some("tesseract"), true);
        assert_eq!(
            [scan, ocr_text, text, typeset].map(|one| best_form_rank(&one)),
            [3, 2, 1, 0]
        );
    }

    #[test]
    fn best_form_puts_the_best_reading_surface_first_and_keeps_within_kind_order() {
        let hits = vec![
            hit("w", "w", Some(3), Some("tesseract"), true),
            hit("w", "w", None, Some("embedded"), false),
            hit("w", "w", None, Some("tesseract"), true),
            hit("w", "w", None, None, false),
            hit("w", "w", None, None, false),
        ];
        assert_eq!(best_form_order(&hits), vec![3, 4, 1, 2, 0]);
    }

    #[test]
    fn one_kind_keeps_the_engine_order() {
        let hits = vec![
            hit("w", "w", None, Some("embedded"), false),
            hit("w", "w", None, Some("embedded"), false),
        ];
        assert_eq!(best_form_order(&hits), vec![0, 1]);
    }

    #[test]
    fn grouping_keeps_first_appearance_order_and_gathers_one_sefers_rows() {
        let hits = vec![
            hit("rashi", "רש״י", None, None, false),
            hit("tosafot", "תוספות", None, None, false),
            hit("rashi", "רש״י", None, None, false),
            hit("rambam", "רמב״ם", None, None, false),
        ];
        let arranged = Arranged::of(&hits);
        assert_eq!(
            arranged
                .groups
                .iter()
                .map(|group| group.work.as_str())
                .collect::<Vec<_>>(),
            ["rashi", "tosafot", "rambam"]
        );
        assert_eq!(arranged.groups[0].hits, vec![0, 2]);
        assert_eq!(arranged.groups[0].title, "רש״י");
        assert_eq!(arranged.groups[1].hits, vec![1]);
        assert_eq!(arranged.groups[2].hits, vec![3]);
    }

    #[test]
    fn best_form_groups_follow_the_best_form_order() {
        let hits = vec![
            hit("scan", "סריקה", Some(3), Some("tesseract"), true),
            hit("text", "טקסט", None, Some("embedded"), false),
            hit("scan", "סריקה", None, None, false),
        ];
        let arranged = Arranged::of(&hits);
        assert_eq!(arranged.best_form, vec![2, 1, 0]);
        assert_eq!(
            arranged
                .best_groups
                .iter()
                .map(|group| group.work.as_str())
                .collect::<Vec<_>>(),
            ["scan", "text"]
        );
        assert_eq!(arranged.best_groups[0].hits, vec![2, 0]);
    }

    #[test]
    fn the_works_a_result_set_holds_are_each_named_once_in_order() {
        let hits = vec![
            hit("rashi", "רש״י", None, None, false),
            hit("tosafot", "תוספות", None, None, false),
            hit("rashi", "רש״י", None, None, false),
            hit("rambam", "רמב״ם", None, None, false),
        ];
        let arranged = Arranged::of(&hits);
        assert_eq!(
            arranged
                .works
                .iter()
                .map(|work| (work.work.as_str(), work.title.as_str()))
                .collect::<Vec<_>>(),
            [
                ("rashi", "רש״י"),
                ("tosafot", "תוספות"),
                ("rambam", "רמב״ם")
            ]
        );
    }

    #[test]
    fn no_hits_makes_no_arrangements() {
        let arranged = Arranged::of(&[]);
        assert_eq!(arranged, Arranged::default());
    }

    #[test]
    fn the_forms_that_answered_are_counted_most_frequent_first() {
        let one = |word: &str| {
            let mut hit = hit("w", "w", None, None, false);
            hit.marked = vec![word.to_string()];
            hit
        };
        let hits = vec![one("מקדש"), one("קדש"), one("מקדש"), one(" ")];
        let arranged = Arranged::of(&hits);
        assert_eq!(
            arranged.forms,
            vec![
                FormRow {
                    text: "מקדש".to_string(),
                    count: 2
                },
                FormRow {
                    text: "קדש".to_string(),
                    count: 1
                },
            ]
        );
        assert_eq!(arranged.forms_more, 0);
    }

    #[test]
    fn arranging_a_large_page_stays_inside_its_budget() {
        // J2: counts and arrangements must stay proportional to the page the
        // engine answered. The budget is deliberately generous for a loaded
        // machine; it catches an accidental quadratic grouping, not a fast CPU.
        let hits: Vec<HitRow> = (0..4_000)
            .map(|n| {
                let work = format!("work-{}", n % 200);
                let mut hit = hit(&work, &work, Some(1), Some("embedded"), false);
                hit.marked = vec![format!("צורה{}", n % 40)];
                hit
            })
            .collect();
        let began = std::time::Instant::now();
        let arranged = Arranged::of(&hits);
        let took = began.elapsed();
        assert_eq!(arranged.works.len(), 200);
        assert_eq!(arranged.forms.len(), FORMS_NAMED);
        assert!(
            took < std::time::Duration::from_millis(500),
            "arranging 4,000 hits took {took:?}"
        );
        println!("arranging 4,000 hits took {} ms", took.as_millis());
    }

    #[test]
    fn forms_past_the_headline_are_counted_not_dropped() {
        let hits: Vec<HitRow> = (0..FORMS_NAMED + 3)
            .map(|n| {
                let mut hit = hit("w", "w", None, None, false);
                hit.marked = vec![format!("צורה{n}")];
                hit
            })
            .collect();
        let arranged = Arranged::of(&hits);
        assert_eq!(arranged.forms.len(), FORMS_NAMED);
        assert_eq!(arranged.forms_more, 3);
    }
}
