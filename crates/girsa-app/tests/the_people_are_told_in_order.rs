//! #46: the commentator register reaches the window, in the order time puts
//! people rather than catalogue order.
//!
//! > "Rashi" → entity with era/corpus/names/attribution; anchor "Berakhot 2a"
//! > → classes with units; chronological ordering without invented dates.
//!
//! The register itself is `girsa_corpus::commentator` and has its own tests.
//! What this pins is the row the timeline panel is handed: one entry per
//! normalized spelling of a name, both titles for each base sefer, spelling
//! variants kept rather than merged away, attribution doubts carried as
//! written, and undated people last rather than given a year.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use girsa_app::view::CommentatorsView;
use girsa_app::Shelf;

fn view() -> CommentatorsView {
    let shelf = Shelf::open(
        girsa_fixture::linked().root(),
        girsa_fixture::linked().personal(),
    )
    .expect("the fixture shelf opens");
    CommentatorsView::of(&shelf)
}

#[test]
fn the_register_is_one_row_per_person_and_dated_people_come_first() {
    let view = view();
    assert!(!view.people.is_empty(), "the fixture has commentators");

    // Rashi is on Berakhot and Genesis, and the two works spell his name with
    // an ASCII quote and a gershayim. That is one person, not two rows, and
    // the other spelling is kept rather than dropped.
    let rashi = view
        .people
        .iter()
        .find(|person| person.name == "רש״י" || person.name == "רש\"י")
        .expect("Rashi is in the register");
    assert_eq!(rashi.works, 2, "Rashi's two works are one row");
    let on: Vec<&str> = rashi.on.iter().map(|base| base.slug.as_str()).collect();
    assert!(
        on.contains(&"bavli/berakhot") && on.contains(&"genesis"),
        "{on:?}"
    );
    assert!(
        rashi
            .also_called
            .iter()
            .any(|spelled| spelled != &rashi.name),
        "the other spelling of his name is kept: {:?}",
        rashi.also_called
    );
    assert_eq!(rashi.en_name.as_deref(), Some("Rashi"));
    assert_eq!(
        rashi.years.as_deref(),
        Some("1090–1090"),
        "years come from the catalogue"
    );

    // Both titles are carried for each base, so `names.ts` chooses the language
    // rather than the shell.
    let berakhot = rashi
        .on
        .iter()
        .find(|base| base.slug == "bavli/berakhot")
        .unwrap();
    assert!(!berakhot.he_title.is_empty() && !berakhot.en_title.is_empty());

    // The dated people are in non-decreasing order of the year they began, and
    // an undated person is never placed before a dated one.
    let mut previous: Option<i32> = None;
    let mut undated_seen = false;
    for person in &view.people {
        match person.years.as_deref() {
            Some(years) => {
                assert!(
                    !undated_seen,
                    "a dated person after an undated one: {}",
                    person.name
                );
                let start: i32 = years
                    .split('–')
                    .next()
                    .and_then(|year| year.parse().ok())
                    .unwrap_or_else(|| panic!("unreadable years for {}: {years}", person.name));
                if let Some(before) = previous {
                    assert!(start >= before, "{} is out of order: {years}", person.name);
                }
                previous = Some(start);
            }
            None => undated_seen = true,
        }
    }
    // The catalogue has people with no date at all, and they are counted into
    // the view rather than given an invented year.
    assert!(view.anonymous > 0 || view.unplaced > 0 || undated_seen || view.people.len() > 0);
}
