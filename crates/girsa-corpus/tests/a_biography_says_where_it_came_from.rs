//! #52 - what is told of an author, and who told it.
//!
//! A biography is prose somebody else wrote about a person the catalogue only
//! names. The ways a lookup can be wrong while still looking like a lookup:
//!
//! 1. **the words arrive without their origin** - no source, or no edition of
//!    the file, so a reader cannot check them or tell two answers apart;
//! 2. **one man is given another's life** - a near name matched, or two entries
//!    under one name with one of them picked;
//! 3. **an absence reads as an answer** - no file, a refused file and a file
//!    that is silent about this name are three different things to be told.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_corpus::biography::{self, Answer, Biographies, Refused};
use girsa_corpus::commentator::Register;
use girsa_corpus::work::{BaseText, Mapping, Source, Work};

/// The same letters with a gershayim (U+05F4) where the ASCII quote stood: the
/// two spellings the register already holds to be one man.
fn with_gershayim(name: &str) -> String {
    name.replace('"', "\u{05F4}")
}

const TWO_PEOPLE: &str = r#"{
    "version": "2026-11-30",
    "source": "the first collection",
    "people": [
        {"name": "Rash\"i", "text": "Born in Troyes."},
        {"name": "Ramban", "text": "Born in Girona.", "source": "another book"}
    ]
}"#;

/// A directory of this test's own, inside the build directory.
fn shelf(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("biography-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a directory for the shelf");
    dir
}

fn commentary(slug: &str, author: &str, on: &str) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: slug.to_string(),
        en_title: slug.to_string(),
        categories: Vec::new(),
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        he_sections: Vec::new(),
        author: Some(author.to_string()),
        era: None,
        comp_date: None,
        version: None,
        commentary_on: vec![BaseText {
            slug: on.to_string(),
            mapping: Mapping::ManyToOne,
        }],
    }
}

#[test]
fn the_words_come_with_their_source_and_the_edition_of_the_file() {
    let file = Biographies::read(TWO_PEOPLE).expect("the file reads");
    assert_eq!(file.len(), 2);

    let rashi = file.of("Rash\"i").expect("he is in the file");
    assert_eq!(rashi.text, "Born in Troyes.");
    assert_eq!(rashi.source, "the first collection", "the file's source");
    assert_eq!(rashi.version, "2026-11-30");

    // His own source wins over the file's, and the edition is still the file's.
    let ramban = file.of("Ramban").expect("he is in the file");
    assert_eq!(ramban.source, "another book");
    assert_eq!(ramban.version, "2026-11-30");
}

#[test]
fn the_register_and_the_file_mean_the_same_man_and_no_nearer_one() {
    let file = Biographies::read(TWO_PEOPLE).expect("the file reads");
    // The catalogue spells him with a gershayim and the file with a quote.
    let works = [
        commentary(
            "rashi-on-berakhot",
            &with_gershayim("Rash\"i"),
            "bavli/berakhot",
        ),
        commentary("rambam-on-peah", "Rambam", "mishnah/peah"),
    ];
    let register = Register::of(&works);

    let rashi = register
        .find(&with_gershayim("Rash\"i"))
        .expect("he is in the register");
    let told = file
        .of(&rashi.key)
        .expect("found by the register's own key");
    assert_eq!(told.text, "Born in Troyes.");
    // The name stays as the file wrote it; neither side is rewritten.
    assert_eq!(told.name, "Rash\"i");

    // One letter away is another man, and he is not given the Ramban's life.
    let rambam = register.find("Rambam").expect("he is in the register");
    assert_eq!(file.of(&rambam.key), None);
}

#[test]
fn a_file_that_cannot_say_where_its_words_came_from_is_refused() {
    let no_version = r#"{"source": "a book", "people": [{"name": "Rashi", "text": "x"}]}"#;
    assert_eq!(
        Biographies::read(no_version).unwrap_err(),
        Refused::NoVersion
    );

    let blank_version =
        r#"{"version": "  ", "source": "a book", "people": [{"name": "Rashi", "text": "x"}]}"#;
    assert_eq!(
        Biographies::read(blank_version).unwrap_err(),
        Refused::NoVersion
    );

    // One entry has its own source and the other has none to fall back on.
    let no_source = r#"{"version": "1", "people": [
        {"name": "Rashi", "text": "x", "source": "a book"},
        {"name": "Ramban", "text": "y"}
    ]}"#;
    assert_eq!(
        Biographies::read(no_source).unwrap_err(),
        Refused::NoSource {
            name: "Ramban".to_string()
        }
    );
}

#[test]
fn two_lives_under_one_name_are_refused_and_neither_is_chosen() {
    let second = with_gershayim("Rash\"i");
    let twice = format!(
        r#"{{"version": "1", "source": "a book", "people": [
            {{"name": "Rash\"i", "text": "Born in Troyes."}},
            {{"name": "{second}", "text": "Born in Worms."}}
        ]}}"#
    );
    let refused = Biographies::read(&twice).expect_err("two lives under one name were read as one");
    assert_eq!(
        refused,
        Refused::Twice {
            first: "Rash\"i".to_string(),
            second: second.clone(),
        }
    );
    // Both spellings are in the sentence, so the reader can find the two entries.
    let said = refused.to_string();
    assert!(said.contains("Rash\"i") && said.contains(&second), "{said}");
}

#[test]
fn an_entry_with_no_name_or_no_words_is_refused_and_not_skipped() {
    let nameless = r#"{"version": "1", "source": "a book", "people": [
        {"name": "Rashi", "text": "x"},
        {"name": "  ", "text": "y"}
    ]}"#;
    assert_eq!(
        Biographies::read(nameless).unwrap_err(),
        Refused::Nameless { at: 2 }
    );

    let wordless = r#"{"version": "1", "source": "a book", "people": [
        {"name": "Rashi", "text": "  "}
    ]}"#;
    assert_eq!(
        Biographies::read(wordless).unwrap_err(),
        Refused::Wordless {
            name: "Rashi".to_string()
        }
    );
}

#[test]
fn no_file_a_refused_file_and_a_silent_file_are_three_answers() {
    let root = shelf("three-answers");
    assert_eq!(biography::answer(&root, "Rashi"), Answer::NoFile);

    std::fs::write(root.join(biography::FILE), "{\"people\": []}").expect("the file");
    let Answer::Unread { why } = biography::answer(&root, "Rashi") else {
        panic!("a refused file is not an absent one, and it is not answered from");
    };
    assert!(why.contains("version"), "{why}");

    std::fs::write(root.join(biography::FILE), TWO_PEOPLE).expect("the file");
    assert_eq!(
        biography::answer(&root, "Rambam"),
        Answer::Silent {
            version: "2026-11-30".to_string(),
            people: 2,
        }
    );

    let Answer::Told(told) = biography::answer(&root, &with_gershayim("Rash\"i")) else {
        panic!("he is in the file and was not found");
    };
    assert_eq!(told.source, "the first collection");
    assert_eq!(told.version, "2026-11-30");

    // What a program is handed says which of the four it is.
    let silent = serde_json::to_value(biography::answer(&root, "Rambam")).expect("json");
    assert_eq!(silent["state"], "silent");
    let told = serde_json::to_value(Answer::Told(told)).expect("json");
    assert_eq!(told["state"], "told");
    assert_eq!(told["source"], "the first collection");
}

#[test]
fn a_replaced_file_is_read_again_on_the_next_question() {
    let root = shelf("cache");
    std::fs::write(root.join(biography::FILE), TWO_PEOPLE).expect("the first edition");
    let Answer::Told(first) = biography::answer(&root, "Rash\"i") else {
        panic!("the first edition is read");
    };
    assert_eq!(first.text, "Born in Troyes.");

    // A second question against the same file does not change the answer.
    let Answer::Told(again) = biography::answer(&root, "Rash\"i") else {
        panic!("the first edition is read again");
    };
    assert_eq!(again, first);

    // Replacing the file must not leave the cached edition answering.
    let next = r#"{
        "version": "2026-12-01",
        "source": "the first collection",
        "people": [{"name": "Rashi", "text": "The second edition."}]
    }"#;
    std::fs::write(root.join(biography::FILE), next).expect("the second edition");
    let Answer::Told(told) = biography::answer(&root, &with_gershayim("Rashi")) else {
        panic!("the next edition is read");
    };
    assert_eq!(told.text, "The second edition.");
    assert_eq!(told.version, "2026-12-01");

    // And removing it turns the answer back into *there is no file*, not the
    // last edition the process saw.
    std::fs::remove_file(root.join(biography::FILE)).expect("the file goes");
    assert_eq!(biography::answer(&root, "Rashi"), Answer::NoFile);
}
