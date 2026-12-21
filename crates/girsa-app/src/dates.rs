//! Converting between the Hebrew and civil calendars (H3).
//!
//! Both calendars already live in [`crate::luach`] for today's luach, and this
//! module is the same arithmetic asked a reader's question instead of the
//! clock's: a civil date answers with its Hebrew date, and a Hebrew date
//! answers with its civil date. No location and no clock are involved, and a
//! date that does not exist is refused rather than moved to one that does.

use serde::Serialize;

use crate::luach::{
    civil_from_fixed, day_of_week, fixed_from_civil, fixed_from_hebrew, hebrew_from_fixed,
    is_leap_year, last_day_of_month, last_month_of_year, weekday_name, Civil, Hebrew,
};

/// One date on both calendars, with the words for each (H3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DateAnswer {
    pub civil: Civil,
    pub hebrew: Hebrew,
    /// The Hebrew date written the way a luach writes it — `כ״ז אב תשפ״ו`.
    pub hebrew_said: String,
    /// The civil date as `YYYY-MM-DD`; the window may present it its own way.
    pub civil_said: String,
    /// The day of the week, said — `יום שלישי`.
    pub weekday: String,
}

fn answer(rd: i64) -> DateAnswer {
    let civil = civil_from_fixed(rd);
    let hebrew = hebrew_from_fixed(rd);
    DateAnswer {
        civil_said: format!("{:04}-{:02}-{:02}", civil.year, civil.month, civil.day),
        hebrew_said: hebrew.said(),
        weekday: weekday_name(day_of_week(rd)).to_string(),
        civil,
        hebrew,
    }
}

/// A civil date, answered on both calendars.
///
/// # Errors
///
/// When the date does not exist on the Gregorian calendar — February 30, or a
/// year outside 1–9999.
pub fn from_civil(date: Civil) -> Result<DateAnswer, String> {
    if !(1..=9999).contains(&date.year)
        || !(1..=12).contains(&date.month)
        || date.day == 0
        || date.day > 31
    {
        return Err(format!(
            "no such date: {}-{}-{}",
            date.year, date.month, date.day
        ));
    }
    let rd = fixed_from_civil(date);
    if civil_from_fixed(rd) != date {
        return Err(format!(
            "no such date: {}-{}-{}",
            date.year, date.month, date.day
        ));
    }
    Ok(answer(rd))
}

/// A Hebrew date, answered on both calendars.
///
/// Months are numbered from Nisan as [`Hebrew`] documents: Tishrei is 7, and in
/// a leap year Adar I is 12 and Adar II is 13.
///
/// # Errors
///
/// When the date does not exist — a 30th of a 29-day month, Adar II in a common
/// year, or a year outside 1–9999.
pub fn from_hebrew(date: Hebrew) -> Result<DateAnswer, String> {
    if !(1..=9999).contains(&date.year)
        || !(1..=last_month_of_year(date.year)).contains(&date.month)
        || date.day == 0
        || date.day > last_day_of_month(date.month, date.year)
    {
        return Err(format!(
            "no such Hebrew date: {}-{}-{}{}",
            date.year,
            date.month,
            date.day,
            if is_leap_year(date.year) {
                " (leap)"
            } else {
                ""
            }
        ));
    }
    let rd = fixed_from_hebrew(date);
    if hebrew_from_fixed(rd) != date {
        return Err(format!(
            "no such Hebrew date: {}-{}-{}",
            date.year, date.month, date.day
        ));
    }
    Ok(answer(rd))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn both_calendars_convert_and_round_trip() {
        let rosh = from_hebrew(Hebrew {
            year: 5785,
            month: 7,
            day: 1,
        })
        .unwrap();
        assert_eq!(
            rosh.civil,
            Civil {
                year: 2024,
                month: 10,
                day: 3
            }
        );
        assert_eq!(rosh.weekday, "יום חמישי");
        assert!(rosh.hebrew_said.contains("תשרי"), "{}", rosh.hebrew_said);

        let back = from_civil(Civil {
            year: 2024,
            month: 10,
            day: 3,
        })
        .unwrap();
        assert_eq!(
            back.hebrew,
            Hebrew {
                year: 5785,
                month: 7,
                day: 1
            }
        );
        assert_eq!(back.civil_said, "2024-10-03");

        let tu = from_civil(Civil {
            year: 2020,
            month: 1,
            day: 5,
        })
        .unwrap();
        assert_eq!(
            tu.hebrew,
            Hebrew {
                year: 5780,
                month: 10,
                day: 8
            }
        );
        assert_eq!(tu.hebrew_said, "ח' טבת תש\"פ");
    }

    #[test]
    fn a_date_that_does_not_exist_is_refused_not_nudged() {
        assert!(from_civil(Civil {
            year: 2023,
            month: 2,
            day: 29
        })
        .is_err());
        assert!(from_civil(Civil {
            year: 2024,
            month: 2,
            day: 30
        })
        .is_err());
        assert!(from_hebrew(Hebrew {
            year: 5785,
            month: 13,
            day: 1
        })
        .is_err());
        assert!(from_hebrew(Hebrew {
            year: 5784,
            month: 13,
            day: 1
        })
        .is_ok());
        assert!(from_hebrew(Hebrew {
            year: 5785,
            month: 1,
            day: 31
        })
        .is_err());
        assert!(from_hebrew(Hebrew {
            year: 5785,
            month: 1,
            day: 30
        })
        .is_ok());
    }
}
