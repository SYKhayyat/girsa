//! A reader's report about a page, written to a file they can send.
//!
//! # Why a file and not a server
//!
//! Girsa has no account and no telemetry; a report about a page is the reader's
//! own document, not a submission to a queue. The window composes the context —
//! the sefer, the place, the passage and the last refusal — and this module
//! writes it under `personal/reports/`, stamped with the running version and a
//! timestamp, never overwriting an earlier report.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The largest report the personal layer will take. A page of text and a few
/// facts is far below this; the cap is a refusal rather than an unbounded file.
pub const MAX_REPORT: usize = 1_000_000;

/// Why a report could not be written.
#[derive(Debug, thiserror::Error)]
pub enum ReportError {
    /// Nothing was composed — an empty report is a bug in the caller.
    #[error("the report was empty")]
    Empty,
    /// More than [`MAX_REPORT`] bytes were handed over.
    #[error("the report is too large (limit {MAX_REPORT} bytes)")]
    TooLarge,
    /// The personal layer would not take the write.
    #[error("could not write the report: {0}")]
    Write(#[from] std::io::Error),
}

/// Write one report under `<personal>/reports/` and return its path.
///
/// The date is UTC seconds so a report sorts by when it was made; an existing
/// file of the same name is never overwritten — a reader who sends one report
/// and then another keeps both.
///
/// # Errors
///
/// [`ReportError`] when the content is empty, too large, or the file cannot be
/// written.
pub fn save(personal: &Path, version: &str, content: &str) -> Result<PathBuf, ReportError> {
    let body = content.trim();
    if body.is_empty() {
        return Err(ReportError::Empty);
    }
    if body.len() > MAX_REPORT {
        return Err(ReportError::TooLarge);
    }
    let dir = personal.join("reports");
    std::fs::create_dir_all(&dir)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut path = dir.join(format!("girsa-report-{now}.txt"));
    let mut nth = 1;
    while path.exists() {
        path = dir.join(format!("girsa-report-{now}-{nth}.txt"));
        nth += 1;
    }
    let mut file = std::fs::File::create(&path)?;
    writeln!(file, "Girsa {version}")?;
    writeln!(file, "{body}")?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "girsa-report-{name}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_report_is_written_with_its_version_and_never_overwrites() {
        let personal = scratch("keep");
        let one = save(&personal, "9.8.7", "Sefer: ברכות\nPlace: 2a").unwrap();
        let text = std::fs::read_to_string(&one).unwrap();
        assert!(text.starts_with("Girsa 9.8.7\n"), "{text}");
        assert!(text.contains("Sefer: ברכות"), "{text}");
        let two = save(&personal, "9.8.7", "second").unwrap();
        assert_ne!(one, two);
        assert!(one.exists() && two.exists());
        assert!(one.starts_with(personal.join("reports")));
        std::fs::remove_dir_all(&personal).ok();
    }

    #[test]
    fn an_empty_or_oversized_report_is_refused() {
        let personal = scratch("refuse");
        assert!(matches!(
            save(&personal, "1", "  "),
            Err(ReportError::Empty)
        ));
        let big = "x".repeat(MAX_REPORT + 1);
        assert!(matches!(
            save(&personal, "1", &big),
            Err(ReportError::TooLarge)
        ));
        assert!(!personal.join("reports").exists());
        std::fs::remove_dir_all(&personal).ok();
    }
}
