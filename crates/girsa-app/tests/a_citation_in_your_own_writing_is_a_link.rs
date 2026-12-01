//! A mekor you typed into a note is somewhere to go, and not a printed string.
//!
//! W19, spec.md §10.5. Linkify was written for the Ksav loop and lived in
//! `girsa-desk`, which depends on `girsa-app` — so the reading pane, which is
//! where a note is actually read, had no way to call it. A note that said
//! *ועיין ברכות ב.* said it in ink.
//!
//! The three things asserted here are the three that can go wrong:
//!
//! 1. the citation becomes a run of its own, carrying the ref;
//! 2. **the corpus does not get the same treatment** — a sefer from Sefaria
//!    already has a link layer built from `links0.csv`, and a second, weaker
//!    set of edges laid over the same words would be indistinguishable from it
//!    on the page;
//! 3. the offsets survive the nikud coming off. Linkify is run over the string
//!    the pane is about to draw, not over the segment as it stands on disk, and
//!    getting that backwards puts the link a few letters to the left of the
//!    words it was about — which is exactly the defect `display::Shown` exists
//!    to prevent for corrections.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_app::session::Pointing;
use girsa_app::view::Line;
use girsa_corpus::work::Source;

fn lexicon() -> girsa_ref::Lexicon {
    let mut lex = girsa_ref::Lexicon::default();
    lex.add(
        girsa_ref::Work {
            slug: "bavli/berakhot".into(),
            he_title: "ברכות".into(),
            en_title: "Berakhot".into(),
        },
        &["ברכות", "Berakhot"],
    );
    lex
}

/// A sefer of your own with one line in it.
fn yours(text: &str) -> girsa_app::shelf::Open {
    let mut open = girsa_app::pretend::sefer("note/חבורה", "חבורה", &["א"], &[text]);
    open.work.source = Source::Mine;
    open
}

fn drawn(
    open: &girsa_app::shelf::Open,
    pointing: Pointing,
    lex: Option<&girsa_ref::Lexicon>,
) -> Line {
    Line::of(
        open,
        open.segments.first().expect("one line"),
        pointing,
        girsa_app::shemos::Shemos::AsWritten,
        girsa_cite::CiteStyle::HebrewShort,
        lex,
    )
}

/// Every run that carries a ref, as (words, ref).
fn cited(line: &Line) -> Vec<(String, String)> {
    line.runs
        .iter()
        .filter_map(|run| {
            run.cite
                .as_ref()
                .map(|reference| (run.text.clone(), reference.clone()))
        })
        .collect()
}

#[test]
fn a_mekor_typed_into_a_note_becomes_somewhere_to_go() {
    let open = yours("ועיין ברכות ב. ושם מבואר כדבריו");
    let line = drawn(&open, Pointing::Full, Some(&lexicon()));

    assert_eq!(
        cited(&line),
        vec![(
            "ברכות ב.".to_string(),
            "girsa:bavli/berakhot/2a".to_string()
        )],
        "the citation is one run and it carries the place"
    );

    // And the rest of the line is still the rest of the line. A linkifier that
    // swallowed the sentence would pass the assertion above and lose the words.
    let whole: String = line.runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(whole, "ועיין ברכות ב. ושם מבואר כדבריו");
}

#[test]
fn the_corpus_keeps_the_link_layer_it_already_has() {
    // The same words, in a sefer that came from Sefaria. Nothing is linkified,
    // and that is the rule rather than an oversight: 1.4 million edges built
    // from `links0.csv` are already drawn on these lines, and three narrow
    // rules over a string must not lay a second set beside them.
    let mut open = yours("ועיין ברכות ב. ושם מבואר כדבריו");
    open.work.source = Source::Sefaria;
    assert!(cited(&drawn(&open, Pointing::Full, Some(&lexicon()))).is_empty());
}

#[test]
fn no_lexicon_is_a_plain_line_and_not_a_broken_one() {
    // `girsa-import` may not have run. The words stay words.
    let open = yours("ועיין ברכות ב. ושם מבואר כדבריו");
    let line = drawn(&open, Pointing::Full, None);
    assert!(cited(&line).is_empty());
    let whole: String = line.runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(whole, "ועיין ברכות ב. ושם מבואר כדבריו");
}

#[test]
fn the_link_lands_on_the_words_after_the_nikud_comes_off() {
    // The finding this test exists for. `Line::of` draws
    // `pointed(&segment.text, pointing)` — taking the marks out **shortens the
    // string**, and a citation found in the stored text and reported against
    // the drawn one lands wherever the difference put it. Nine nikud points
    // before the mekor here, so an off-by-that link would sit on `ושם מבואר`.
    let open = yours("וְעַיֵּן ברכות ב. ושם מבואר");
    let line = drawn(&open, Pointing::Plain, Some(&lexicon()));
    assert_eq!(
        cited(&line),
        vec![(
            "ברכות ב.".to_string(),
            "girsa:bavli/berakhot/2a".to_string()
        )]
    );

    // And with the pointing left on, the same citation is still the citation —
    // the marks are on the word before it, not on the mekor.
    let full = drawn(&open, Pointing::Full, Some(&lexicon()));
    assert_eq!(
        cited(&full),
        vec![(
            "ברכות ב.".to_string(),
            "girsa:bavli/berakhot/2a".to_string()
        )]
    );
}

/// The lexicon the importer writes for two chalakim of the Shulchan Arukh,
/// from the spellings Sefaria's index records list for them, read the way
/// linkify's callers read it.
fn imported(name: &str) -> girsa_ref::Lexicon {
    let root = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&root);
    let schemas = root.join("schemas");
    std::fs::create_dir_all(&schemas).expect("a schema directory");
    for (en, he, spellings) in [
        (
            "Shulchan Arukh, Orach Chayim",
            "שולחן ערוך, אורח חיים",
            ["או״ח", "שו״ע או״ח", "אורח חיים"],
        ),
        (
            "Shulchan Arukh, Choshen Mishpat",
            "שולחן ערוך, חושן משפט",
            ["חו״מ", "ח״מ", "חושן משפט"],
        ),
    ] {
        let titles: Vec<_> = spellings
            .iter()
            .map(|text| serde_json::json!({ "text": text, "lang": "he" }))
            .collect();
        let schema = serde_json::json!({
            "title": en,
            "heTitle": he,
            "categories": ["Halakhah", "Shulchan Arukh"],
            "schema": { "titles": titles },
        });
        std::fs::write(
            schemas.join(format!("{}.json", en.replace(' ', "_"))),
            schema.to_string(),
        )
        .expect("a schema");
    }
    let built = girsa_corpus::lexicon::from_schemas(&schemas).expect("schemas that read");
    std::fs::write(root.join("lexicon.tsv"), built.tsv).expect("a lexicon");
    let lexicon = girsa_corpus::lexicon::Titles::of(&root)
        .expect("the lexicon just written")
        .lexicon();
    let _ = std::fs::remove_dir_all(&root);
    lexicon
}

#[test]
fn letters_that_are_an_abbreviation_with_its_mark_left_off_are_not_a_link() {
    // F18. The search box reads `אוח רנג ב` as the Orach Chayim when a reader
    // typed it there and it named nothing else. Running text is not asked a
    // question: `חומ` is heat and `חמ` is hot, each can stand before two
    // letters that also count, and a link on them is a mekor nobody wrote. So
    // the bare spellings are not in the lexicon, which is all linkify reads.
    let lexicon = imported("girsa-linkify-bare-letters");
    for prose in [
        "והיה חומ קצ ג ימים",
        "מים חמ קצ ג",
        "אוח רנג ב",
        "ועיין שוע אוח רנג ב",
    ] {
        let found = girsa_app::linkify(&lexicon, prose);
        assert!(
            found.is_empty(),
            "bare letters became a link in running text: {prose}: {found:?}"
        );
    }

    // And the lexicon is alive: the same place with its mark is the link it
    // always was, beside the bare letters that are still words.
    let found = girsa_app::linkify(&lexicon, "מים חמ קצ ג ועיין חו״מ קצ ג");
    let cited: Vec<(&str, &str)> = found
        .iter()
        .map(|link| (link.text.as_str(), link.reference.as_str()))
        .collect();
    assert_eq!(
        cited,
        [("חו״מ קצ ג", "girsa:shulchan-arukh/choshen-mishpat/190:3")]
    );
}
