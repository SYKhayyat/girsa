//! Opening a sefer and scrolling into a window: the measured cost (#94/#95).
//!
//! The reader said opening a sefer and scrolling through one are slow. The
//! measurement is the Rust half the pane is handed — [`girsa_app::view::window_in`]
//! on a deliberately large work — and the guard is a budget of one second for a
//! 600-line window, which is orders above the observed milliseconds but catches
//! a return to per-line rebuilds of the work's address facts or a whole-sefer
//! scan on the hot path. The numbers print with `--nocapture`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use girsa_app::session::Pointing;
use girsa_app::shelf::Shelf;
use girsa_app::shemos::Shemos;
use girsa_app::view::window_in;
use girsa_cite::CiteStyle;
use girsa_corpus::import::{self, ImportedWork, RawSegment, SegmentKind};
use girsa_corpus::work::{Source, Work};

const SLUG: &str = "mishnah-berurah";
const SEGMENTS: usize = 18_120;
const WINDOW: usize = 600;
const BUDGET: Duration = Duration::from_secs(1);

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-opening-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn large_shelf(root: &Path) {
    let mut raw = Vec::with_capacity(SEGMENTS);
    for n in 1..=SEGMENTS {
        let siman = (n / 26) + 1;
        raw.push(RawSegment {
            path: vec![siman.to_string(), n.to_string()],
            kind: if n % 26 == 0 {
                SegmentKind::Heading
            } else {
                SegmentKind::Text
            },
            text: format!("<b>סעיף {n}</b> יתגבר כארי לעמוד בבוקר לעבודת בוראו"),
        });
    }
    let work = Work {
        slug: SLUG.to_string(),
        he_title: "משנה ברורה".into(),
        en_title: "Mishnah Berurah".into(),
        categories: vec!["Halakhah".into()],
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
    };
    let imported = ImportedWork::assemble(work, raw);
    import::write(root, &imported).expect("writes the large sefer");
    let mut index = String::new();
    index.push_str(&serde_json::to_string(&imported.work).expect("serialises the index row"));
    index.push('\n');
    std::fs::create_dir_all(root.join("works")).expect("works dir");
    std::fs::write(root.join("works/index.jsonl"), index).expect("writes the index");
}

#[test]
fn opening_and_scrolling_a_large_window_fits_its_budget() {
    let root = scratch("window");
    large_shelf(&root);
    let shelf = Shelf::open(&root, &root.join("personal")).expect("the shelf opens");
    let began = Instant::now();
    let sefer = shelf.read(SLUG).expect("the large sefer reads");
    let read = began.elapsed();

    // The first window, as opening a pane asks for it.
    let began = Instant::now();
    let first = window_in(
        &sefer,
        0,
        WINDOW,
        Pointing::Full,
        Shemos::AsWritten,
        CiteStyle::HebrewShort,
        None,
    );
    let open = began.elapsed();
    assert_eq!(first.len(), WINDOW, "the window has the requested lines");

    // Scrolling to a distant edge asks for another window from the same work;
    // the prepared addresser and no per-line rebuilding keep this bounded.
    let began = Instant::now();
    let mid = window_in(
        &sefer,
        SEGMENTS / 2,
        SEGMENTS / 2 + WINDOW,
        Pointing::Full,
        Shemos::AsWritten,
        CiteStyle::HebrewShort,
        None,
    );
    let scroll = began.elapsed();
    assert_eq!(mid.len(), WINDOW, "the scrolled window has every line");
    assert!(
        open < BUDGET,
        "opening a {WINDOW}-line window took {open:?} (read {read:?})"
    );
    assert!(
        scroll < BUDGET,
        "a scrolled {WINDOW}-line window took {scroll:?}"
    );
    assert!(
        first.iter().any(|line| !line.above.is_empty()),
        "the first window says its section heading"
    );
    println!(
        "{SEGMENTS} segments: read {} ms, open window {} ms, scrolled window {} ms",
        read.as_millis(),
        open.as_millis(),
        scroll.as_millis()
    );
}
