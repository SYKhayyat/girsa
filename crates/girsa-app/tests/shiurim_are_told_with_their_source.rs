//! #22 item 4 — the measure converter answers in the units a reader knows,
//! under the opinion it names, and never picks a posek for the reader.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use girsa_app::measure::{self, Kind, MeasureError, Opinion};

fn amount(value: f64, from: &str, to: &str, opinion: Opinion) -> f64 {
    let converted = measure::convert(value, from, Some(to), opinion).expect("a conversion");
    converted.converted[0].amount
}

#[test]
fn a_measure_converts_between_its_units_under_each_opinion_and_says_whose_it_is() {
    let naeh = measure::convert(1.0, "amah", Some("cm"), Opinion::Naeh).expect("a conversion");
    assert_eq!(naeh.from, "amah");
    assert_eq!(naeh.from_hebrew, "אמה");
    assert_eq!(naeh.kind, Kind::Length);
    assert_eq!(naeh.opinion, Opinion::Naeh);
    assert_eq!(naeh.called, "R. Chaim Naeh");
    assert!(naeh.source.contains("Shiurei Torah"), "{}", naeh.source);
    assert_eq!(naeh.converted[0].unit, "cm");
    assert_eq!(naeh.converted[0].hebrew, "סנטימטר");
    assert_eq!(naeh.converted[0].amount, 48.0);

    let ish = measure::convert(1.0, "amah", Some("cm"), Opinion::ChazonIsh).expect("a conversion");
    assert_eq!(ish.opinion, Opinion::ChazonIsh);
    assert_eq!(ish.called, "Chazon Ish");
    assert!(ish.source.contains("Shiurim"), "{}", ish.source);
    assert_eq!(ish.converted[0].amount, 57.6);

    // The table's length ratios do not depend on the dispute.
    assert_eq!(amount(1.0, "amah", "tefach", Opinion::Naeh), 6.0);
    assert_eq!(amount(1.0, "tefach", "etzba", Opinion::Naeh), 4.0);
    assert_eq!(amount(24.0, "etzba", "amah", Opinion::Naeh), 1.0);
    assert_eq!(amount(1.0, "parsa", "mil", Opinion::ChazonIsh), 4.0);
    assert_eq!(amount(1.0, "mil", "amah", Opinion::ChazonIsh), 2000.0);
    assert_eq!(amount(1.0, "amah", "cm", Opinion::ChazonIsh), 57.6);
    assert_eq!(amount(1.0, "m", "cm", Opinion::Naeh), 100.0);
}

#[test]
fn the_volume_ratios_are_the_traditional_ones_under_both_opinions() {
    for opinion in Opinion::ALL {
        assert_eq!(amount(4.0, "reviit", "log", opinion), 1.0);
        assert_eq!(amount(1.0, "log", "reviit", opinion), 4.0);
        assert_eq!(amount(1.0, "kav", "log", opinion), 4.0);
        assert_eq!(amount(1.0, "seah", "kav", opinion), 6.0);
        assert_eq!(amount(1.0, "ephah", "seah", opinion), 3.0);
        assert_eq!(amount(1.0, "bat", "seah", opinion), 3.0);
        assert_eq!(amount(1.0, "hin", "log", opinion), 12.0);
        assert_eq!(amount(1.0, "log", "beitza", opinion), 6.0);
        assert_eq!(amount(1.0, "omer", "ephah", opinion), 0.1);
        assert_eq!(amount(1.0, "l", "ml", opinion), 1000.0);
    }
    assert_eq!(amount(1.0, "reviit", "ml", Opinion::Naeh), 86.4);
    assert_eq!(amount(1.0, "reviit", "ml", Opinion::ChazonIsh), 150.0);
    assert_eq!(amount(1.0, "log", "ml", Opinion::Naeh), 345.6);
    assert_eq!(amount(1.0, "log", "ml", Opinion::ChazonIsh), 600.0);
    assert_eq!(amount(1.0, "seah", "l", Opinion::Naeh), 8.2944);
    assert_eq!(amount(1.0, "seah", "l", Opinion::ChazonIsh), 14.4);
}

#[test]
fn both_opinions_are_shown_when_nobody_says_which() {
    let both = measure::convert_both(1.0, "reviit", Some("ml")).expect("both opinions");
    assert_eq!(both.len(), 2);
    assert_eq!(both[0].opinion, Opinion::Naeh);
    assert_eq!(both[1].opinion, Opinion::ChazonIsh);
    assert_eq!(both[0].converted[0].amount, 86.4);
    assert_eq!(both[1].converted[0].amount, 150.0);
    assert_ne!(both[0].source, both[1].source);

    // A conversion with no target lists every unit of the same kind and no
    // unit of the other kind.
    let all = measure::convert(1.0, "amah", None, Opinion::Naeh).expect("a conversion");
    assert!(all.converted.iter().all(|row| {
        measure::units()
            .iter()
            .any(|unit| unit.key == row.unit && unit.kind == Kind::Length)
    }));
    assert!(all
        .converted
        .iter()
        .any(|row| row.unit == "etzba" && row.amount == 24.0));
    assert!(all.converted.iter().all(|row| row.unit != "reviit"));
}

#[test]
fn a_unit_that_is_not_known_or_crosses_kinds_is_refused() {
    let unknown = measure::convert(1.0, "parsec", None, Opinion::Naeh).expect_err("refused");
    assert_eq!(unknown, MeasureError::UnknownUnit("parsec".to_string()));

    let cross = measure::convert(1.0, "amah", Some("ml"), Opinion::Naeh).expect_err("refused");
    match cross {
        MeasureError::DifferentKinds {
            from,
            of,
            to,
            target,
        } => {
            assert_eq!(from, "amah");
            assert_eq!(of, "length");
            assert_eq!(to, "ml");
            assert_eq!(target, "volume");
        }
        other => panic!("expected a refusal about kinds, got {other:?}"),
    }

    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            measure::convert(bad, "amah", None, Opinion::Naeh).expect_err("refused"),
            MeasureError::NotAQuantity
        );
    }
    assert!(measure::convert(0.0, "amah", Some("cm"), Opinion::Naeh).is_ok());
}

#[test]
fn names_and_aliases_reach_the_same_unit_and_the_opinion_can_be_named() {
    let by_hebrew = measure::convert(1.0, "אמה", Some("סנטימטר"), Opinion::Naeh).expect("amah");
    assert_eq!(by_hebrew.from, "amah");
    assert_eq!(by_hebrew.to, Some("cm"));
    assert_eq!(by_hebrew.converted[0].amount, 48.0);

    let by_english =
        measure::convert(1.0, "cubit", Some("finger"), Opinion::ChazonIsh).expect("cubit");
    assert_eq!(by_english.from, "amah");
    assert_eq!(by_english.converted[0].amount, 24.0);

    assert_eq!(Opinion::named("naeh"), Some(Opinion::Naeh));
    assert_eq!(Opinion::named("R. Chaim Naeh"), Some(Opinion::Naeh));
    assert_eq!(Opinion::named("chazon-ish"), Some(Opinion::ChazonIsh));
    assert_eq!(Opinion::named("Chazon Ish"), Some(Opinion::ChazonIsh));
    assert_eq!(Opinion::named("whoever"), None);

    let keys: Vec<&str> = measure::units().iter().map(|u| u.key).collect();
    for key in ["amah", "reviit", "seah", "omer", "cm", "ml"] {
        assert!(keys.contains(&key), "{key} is not in {keys:?}");
    }
}
