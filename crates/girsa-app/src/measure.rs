//! Shiurim — the measures of the Mishnah and Shulchan Arukh, converted.
//!
//! # Two readings of the same word
//!
//! A `אמה` is a measure, not a number of centimetres, and the poskim differ on
//! how large it was. This module therefore never chooses a single answer: it
//! carries two published anchors, R. Chaim Naeh (`Shiurei Torah`) and the
//! Chazon Ish (`Shiurim`), and every conversion names which one it came from
//! and the source it rests on.
//!
//! | | R. Chaim Naeh | Chazon Ish |
//! |---|---|---|
//! | אצבע (finger) | 2 cm | 2.4 cm |
//! | טפח (handbreadth) | 8 cm | 9.6 cm |
//! | אמה (cubit) | 48 cm | 57.6 cm |
//! | רביעית (quarter-log) | 86.4 ml | 150 ml |
//!
//! The rest of the table is the traditional ratios, which do not depend on the
//! dispute: there are twenty-four fingers to an amah, two thousand amah to a
//! mil, four mil to a parsa; four revi'it to a log, four log to a kav, six kav
//! to a seah, three seah to an ephah (and the bat, its liquid twin), six eggs
//! to a log, twelve log to a hin, and ten omer to an ephah.
//!
//! # What this is not
//!
//! A converter is arithmetic, not a pesak. The answer says so, and it does not
//! include measures whose published values are not one of these anchors — the
//! kezayit in particular is debated beyond a single ratio and is left out
//! rather than presented as if it followed from the table.
//!
//! Every ratio is stored in an integer base unit (millimetres for length,
//! microlitres for volume) so the traditional relations are exact and the only
//! rounding is the one this module deliberately does when printing an amount.
//! Modern units are in the table as well, because *how many centimetres* is
//! the question a reader brings.

/// Which published readings of the measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Opinion {
    /// R. Chaim Naeh, *Shiurei Torah*.
    Naeh,
    /// The Chazon Ish, *Shiurim*.
    ChazonIsh,
}

impl Opinion {
    /// Both readings, Naeh first (the order the table above prints them in).
    pub const ALL: [Self; 2] = [Self::Naeh, Self::ChazonIsh];

    /// The stable key used on the wire.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Naeh => "naeh",
            Self::ChazonIsh => "chazon-ish",
        }
    }

    /// The name a reader knows.
    #[must_use]
    pub const fn called(self) -> &'static str {
        match self {
            Self::Naeh => "R. Chaim Naeh",
            Self::ChazonIsh => "Chazon Ish",
        }
    }

    /// The published source the anchors come from.
    #[must_use]
    pub const fn source(self) -> &'static str {
        match self {
            Self::Naeh => {
                "R. Chaim Naeh, Shiurei Torah: amah 48 cm (tefach 8 cm, etzba 2 cm); \
                 revi'it 86.4 ml (log 345.6 ml, beitzah 57.6 ml)."
            }
            Self::ChazonIsh => {
                "Chazon Ish, Shiurim: amah 57.6 cm (tefach 9.6 cm, etzba 2.4 cm); \
                 revi'it 150 ml (log 600 ml, beitzah 100 ml)."
            }
        }
    }

    /// Read an opinion from its key or its name, case-insensitively.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        let lowered = name.trim().to_lowercase();
        Self::ALL.into_iter().find(|opinion| {
            opinion.key() == lowered
                || opinion.called().to_lowercase() == lowered
                || match opinion {
                    Self::Naeh => {
                        matches!(lowered.as_str(), "naeh" | "r. chaim naeh" | "chaim naeh")
                    }
                    Self::ChazonIsh => matches!(lowered.as_str(), "chazon ish" | "chazon-ish"),
                }
        })
    }
}

/// Length or volume; the two kinds do not convert into one another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Length,
    Volume,
}

impl Kind {
    /// The noun a refusal uses.
    #[must_use]
    pub const fn called(self) -> &'static str {
        match self {
            Self::Length => "length",
            Self::Volume => "volume",
        }
    }
}

/// One unit of measure, with its exact scale under each reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit {
    /// The stable key, also the canonical spelling in an answer.
    pub key: &'static str,
    /// The Hebrew name as a sefer prints it.
    pub hebrew: &'static str,
    /// Length or volume.
    pub kind: Kind,
    /// Every other spelling a reader may type, matching case-insensitively.
    pub aliases: &'static [&'static str],
    naeh: u64,
    chazon_ish: u64,
}

impl Unit {
    /// How much of the kind's base unit (mm or µl) one of this unit is.
    #[must_use]
    pub const fn scale(self, opinion: Opinion) -> u64 {
        match opinion {
            Opinion::Naeh => self.naeh,
            Opinion::ChazonIsh => self.chazon_ish,
        }
    }
}

/// The whole table. Lengths are in millimetres, volumes in microlitres.
static UNITS: [Unit; 18] = [
    Unit {
        key: "etzba",
        hebrew: "אצבע",
        kind: Kind::Length,
        aliases: &["finger", "etzba", "אצבע"],
        naeh: 20,
        chazon_ish: 24,
    },
    Unit {
        key: "tefach",
        hebrew: "טפח",
        kind: Kind::Length,
        aliases: &["handbreadth", "tefach", "טפח"],
        naeh: 80,
        chazon_ish: 96,
    },
    Unit {
        key: "amah",
        hebrew: "אמה",
        kind: Kind::Length,
        aliases: &["ama", "cubit", "amah", "אמה"],
        naeh: 480,
        chazon_ish: 576,
    },
    Unit {
        key: "cm",
        hebrew: "סנטימטר",
        kind: Kind::Length,
        aliases: &["centimetre", "centimeter", "cm", "סנטימטר"],
        naeh: 10,
        chazon_ish: 10,
    },
    Unit {
        key: "m",
        hebrew: "מטר",
        kind: Kind::Length,
        aliases: &["metre", "meter", "m", "מטר"],
        naeh: 1_000,
        chazon_ish: 1_000,
    },
    Unit {
        key: "mil",
        hebrew: "מיל",
        kind: Kind::Length,
        aliases: &["mile", "mil", "מיל"],
        naeh: 960_000,
        chazon_ish: 1_152_000,
    },
    Unit {
        key: "parsa",
        hebrew: "פרסה",
        kind: Kind::Length,
        aliases: &["parasang", "parsa", "פרסה"],
        naeh: 3_840_000,
        chazon_ish: 4_608_000,
    },
    Unit {
        key: "beitza",
        hebrew: "ביצה",
        kind: Kind::Volume,
        aliases: &["beitza", "beitzah", "egg", "ביצה"],
        naeh: 57_600,
        chazon_ish: 100_000,
    },
    Unit {
        key: "reviit",
        hebrew: "רביעית",
        kind: Kind::Volume,
        aliases: &["revi'it", "reviit", "רביעית"],
        naeh: 86_400,
        chazon_ish: 150_000,
    },
    Unit {
        key: "log",
        hebrew: "לוג",
        kind: Kind::Volume,
        aliases: &["log", "לוג"],
        naeh: 345_600,
        chazon_ish: 600_000,
    },
    Unit {
        key: "kav",
        hebrew: "קב",
        kind: Kind::Volume,
        aliases: &["kav", "kab", "קב"],
        naeh: 1_382_400,
        chazon_ish: 2_400_000,
    },
    Unit {
        key: "hin",
        hebrew: "הין",
        kind: Kind::Volume,
        aliases: &["hin", "הין"],
        naeh: 4_147_200,
        chazon_ish: 7_200_000,
    },
    Unit {
        key: "seah",
        hebrew: "סאה",
        kind: Kind::Volume,
        aliases: &["seah", "סאה"],
        naeh: 8_294_400,
        chazon_ish: 14_400_000,
    },
    Unit {
        key: "ephah",
        hebrew: "איפה",
        kind: Kind::Volume,
        aliases: &["ephah", "eifah", "איפה"],
        naeh: 24_883_200,
        chazon_ish: 43_200_000,
    },
    Unit {
        key: "bat",
        hebrew: "בת",
        kind: Kind::Volume,
        aliases: &["bat", "בת"],
        naeh: 24_883_200,
        chazon_ish: 43_200_000,
    },
    Unit {
        key: "omer",
        hebrew: "עומר",
        kind: Kind::Volume,
        aliases: &["omer", "עומר"],
        naeh: 2_488_320,
        chazon_ish: 4_320_000,
    },
    Unit {
        key: "ml",
        hebrew: "מיליליטר",
        kind: Kind::Volume,
        aliases: &["millilitre", "milliliter", "ml", "מיליליטר"],
        naeh: 1_000,
        chazon_ish: 1_000,
    },
    Unit {
        key: "l",
        hebrew: "ליטר",
        kind: Kind::Volume,
        aliases: &["litre", "liter", "l", "ליטר"],
        naeh: 1_000_000,
        chazon_ish: 1_000_000,
    },
];

/// A row of the table, as a question can be asked about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Named {
    pub key: &'static str,
    pub hebrew: &'static str,
    pub kind: Kind,
}

/// Every unit this converter knows, in the table's order.
#[must_use]
pub fn units() -> Vec<Named> {
    UNITS
        .iter()
        .map(|unit| Named {
            key: unit.key,
            hebrew: unit.hebrew,
            kind: unit.kind,
        })
        .collect()
}

/// One converted amount.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Reading {
    pub unit: &'static str,
    pub hebrew: &'static str,
    pub amount: f64,
}

/// What one quantity is, under one reading.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Conversion {
    pub value: f64,
    pub from: &'static str,
    pub from_hebrew: &'static str,
    pub kind: Kind,
    pub opinion: Opinion,
    pub called: &'static str,
    pub source: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<&'static str>,
    pub converted: Vec<Reading>,
}

/// Why a conversion could not be answered.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MeasureError {
    #[error("`{0}` is not a measure this converter knows")]
    UnknownUnit(String),
    #[error("{from} is a {of}, and {to} is a {target} — they do not convert into one another")]
    DifferentKinds {
        from: String,
        of: &'static str,
        to: String,
        target: &'static str,
    },
    #[error("a measure has to be a finite number that is not negative")]
    NotAQuantity,
}

/// The sentence every answer carries: arithmetic is not a ruling.
pub const CAVEAT: &str = "These are published measure conversions, not a pesak; a shiur is a ruling — ask a posek for the measure you need.";

fn find(query: &str) -> Option<&'static Unit> {
    let trimmed = query.trim();
    let lowered = trimmed.to_lowercase();
    UNITS.iter().find(|unit| {
        unit.key == lowered
            || unit
                .aliases
                .iter()
                .any(|alias| alias.eq_ignore_ascii_case(trimmed) || alias.to_lowercase() == lowered)
    })
}

fn rounded(amount: f64) -> f64 {
    (amount * 1_000_000.0).round() / 1_000_000.0
}

/// Convert `value` of `from` under one opinion.
///
/// With `to` left out, every unit of the same kind is listed; with `to` set,
/// only that unit. The answer names the opinion and its source, and makes no
/// choice between the opinions — [`convert_both`] is the door that shows both.
///
/// # Errors
///
/// If a unit is not in the table, if the target is a different kind, or if the
/// quantity is not a finite non-negative number.
pub fn convert(
    value: f64,
    from: &str,
    to: Option<&str>,
    opinion: Opinion,
) -> Result<Conversion, MeasureError> {
    if !value.is_finite() || value < 0.0 {
        return Err(MeasureError::NotAQuantity);
    }
    let unit = find(from).ok_or_else(|| MeasureError::UnknownUnit(from.to_string()))?;
    let target = match to {
        Some(query) => {
            let target = find(query).ok_or_else(|| MeasureError::UnknownUnit(query.to_string()))?;
            if target.kind != unit.kind {
                return Err(MeasureError::DifferentKinds {
                    from: unit.key.to_string(),
                    of: unit.kind.called(),
                    to: target.key.to_string(),
                    target: target.kind.called(),
                });
            }
            Some(target)
        }
        None => None,
    };
    let base = value * unit.scale(opinion) as f64;
    let wanted: Vec<&Unit> = match target {
        Some(target) => vec![target],
        None => UNITS.iter().filter(|u| u.kind == unit.kind).collect(),
    };
    let converted = wanted
        .into_iter()
        .map(|target| Reading {
            unit: target.key,
            hebrew: target.hebrew,
            amount: rounded(base / target.scale(opinion) as f64),
        })
        .collect();
    Ok(Conversion {
        value,
        from: unit.key,
        from_hebrew: unit.hebrew,
        kind: unit.kind,
        opinion,
        called: opinion.called(),
        source: opinion.source(),
        to: target.map(|t| t.key),
        converted,
    })
}

/// The same conversion under both readings, Naeh first.
///
/// This is what a surface that has no reason to choose a posek asks for: both
/// rows side by side, each carrying its own name and source.
///
/// # Errors
///
/// As [`convert`].
pub fn convert_both(
    value: f64,
    from: &str,
    to: Option<&str>,
) -> Result<Vec<Conversion>, MeasureError> {
    let mut out = Vec::with_capacity(Opinion::ALL.len());
    for opinion in Opinion::ALL {
        out.push(convert(value, from, to, opinion)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn both_readings_are_shown_and_each_names_its_source() {
        let both = convert_both(1.0, "amah", Some("cm")).unwrap();
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].opinion, Opinion::Naeh);
        assert_eq!(both[1].opinion, Opinion::ChazonIsh);
        assert_eq!(both[0].converted[0].amount, 48.0);
        assert_eq!(both[1].converted[0].amount, 57.6);
        assert!(both[0].source.contains("Chaim Naeh"));
        assert!(both[1].source.contains("Chazon Ish"));
    }

    #[test]
    fn hebrew_names_and_aliases_are_read_the_same_way() {
        let amah = convert(1.0, "אמה", Some("סנטימטר"), Opinion::Naeh).unwrap();
        assert_eq!(amah.from, "amah");
        assert_eq!(amah.to, Some("cm"));
        assert_eq!(amah.converted[0].amount, 48.0);
        let cubit = convert(1.0, "cubit", Some("finger"), Opinion::Naeh).unwrap();
        assert_eq!(cubit.converted[0].amount, 24.0);
    }
}
