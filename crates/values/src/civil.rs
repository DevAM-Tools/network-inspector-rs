// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Calendar fields of an instant in UTC and the proleptic Gregorian calendar: the fields as a value ([`CivilTime`]),
//! the day of the week ([`Weekday`]), and the day-count algorithms that [`crate::Timestamp::to_civil`] and
//! [`crate::Timestamp::from_civil`] build on.
//!
//! The algorithms are the days-from-civil and civil-from-days conversions of H. Hinnant ("chrono-compatible low-level
//! date algorithms"): they count in eras of 400 years, 146,097 days each, with the year starting on March 1, so the
//! leap day is the last day of the shifted year. They use only integer division on non-negative operands inside an era,
//! take constant time, and need no table and no date library.
//!
//! The field checks ([`check_fields`]) and the count of the instant in 128 bits ([`local_nanos`]) are shared by
//! [`crate::Timestamp::from_civil`] and the timestamp parser, which subtracts an offset between the two.

use crate::error::{CivilField, RangeError};
use crate::timestamp::{NANOS_PER_DAY, NANOS_PER_HOUR, NANOS_PER_MINUTE, NANOS_PER_SEC};

// region: Fields

/// The calendar fields of an instant in UTC and the proleptic Gregorian calendar: date, time of day, and nanoseconds.
///
/// A plain value with public fields: [`crate::Timestamp::to_civil`] fills it, [`crate::Timestamp::from_civil`] checks
/// each field before it creates a timestamp. A value built by hand may hold fields that name no instant (month 13,
/// February 30); only `from_civil` refuses them. Every field of a value from `to_civil` lies in its range, also before
/// 1970: no field is negative.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`crate::Timestamp::to_civil`], [`crate::Timestamp::from_civil`] — the two conversions to and from a timestamp.
/// - [`crate::CivilField`] — names the field that `from_civil` refuses.
/// - [`Weekday`] — the day of the week of the date, from [`CivilTime::weekday`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CivilTime {
    /// The year; 1677 to 2262 for an instant of the timestamp range.
    pub year: i32,
    /// The month of the year, 1 (January) to 12 (December).
    pub month: i32,
    /// The day of the month, 1 to the length of the month (28 to 31).
    pub day: i32,
    /// The hour of the day, 0 to 23.
    pub hour: i32,
    /// The minute of the hour, 0 to 59.
    pub minute: i32,
    /// The second of the minute, 0 to 59; UTC as the timestamp counts it, without leap seconds.
    pub second: i32,
    /// The nanosecond of the second, 0 to 999,999,999.
    pub nanosecond: i32,
}

impl CivilTime {
    /// Returns the day of the week of the date `year`-`month`-`day`; the time of day plays no part.
    ///
    /// Defined for a date that exists in the proleptic Gregorian calendar, as every value from
    /// [`crate::Timestamp::to_civil`] holds. For fields that name no date (month 13, day 0) the result is the weekday
    /// of the day the count runs on to (2023-13-01 is 2024-01-01); it never panics and never overflows for any field
    /// values.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{Timestamp, Weekday};
    ///
    /// // 2023-11-14T22:13:20Z was a Tuesday.
    /// let fields = Timestamp::from_secs(1_700_000_000)?.to_civil();
    /// assert_eq!(fields.weekday(), Weekday::Tuesday);
    /// # Ok::<(), network_inspector_values::RangeError>(())
    /// ```
    #[inline]
    #[must_use]
    pub const fn weekday(&self) -> Weekday {
        let days = days_from_civil(self.year as i64, self.month as i64, self.day as i64);
        weekday_from_days(days)
    }
}

/// A day of the week, Monday first as in ISO 8601.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`CivilTime::weekday`] — gives the weekday of a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    /// Monday, the first day of the ISO 8601 week.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday; 1970-01-01 was a Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday, the last day of the ISO 8601 week.
    Sunday,
}

// endregion: Fields

// region: Day count

/// Returns the days from 1970-01-01 to the date `year`-`month`-`day` of the proleptic Gregorian calendar; negative
/// before 1970.
///
/// Omitted validation: `month` in 1–12 and `day` in 1–[`days_in_month`] are the caller's guarantee for a meaningful
/// result; other values count on past the month without panic. No overflow for any `i32` input widened to `i64`: every
/// intermediate, the largest being `era * 146_097` and `153 * shifted_month`, stays below 2^40 in magnitude.
///
/// # Related
/// - [`civil_from_days`] — the inverse.
pub(crate) const fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    // Shift the year to start on March 1, so February and its leap day end the shifted year.
    let year = if month <= 2 { year - 1 } else { year };

    // Split into eras of 400 years; the division floors, so a year before 0 lands in a negative era.
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;

    // Day of the shifted year: (153 * m + 2) / 5 is the first day of month m counted from March (m = 0).
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;

    // Day of the era: 365 days per year plus the leap days of the Gregorian rule (every 4th, not every 100th).
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    // 719,468 days lie between 0000-03-01, the start of era 0, and 1970-01-01.
    era * 146_097 + day_of_era - 719_468
}

/// Returns the date `(year, month, day)` of the proleptic Gregorian calendar that lies `days` days after 1970-01-01
/// (before it when negative); `month` is 1–12 and `day` 1–31.
///
/// Omitted validation: none needed; no overflow while `days` stays within ±2^62, far beyond the ±106,752 days of the
/// timestamp range.
///
/// # Related
/// - [`days_from_civil`] — the inverse.
pub(crate) const fn civil_from_days(days: i64) -> (i64, i64, i64) {
    // Count from 0000-03-01, the start of era 0; the division floors, so a day before it lands in a negative era.
    let shifted = days + 719_468;
    let era = if shifted >= 0 { shifted } else { shifted - 146_096 } / 146_097;
    let day_of_era = shifted - era * 146_097;

    // Year of the era: remove the leap days of the 4-, 100-, and 400-year cycles, then divide by 365.
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);

    // Month and day of the shifted year that starts on March 1, then back to January-based months.
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };

    // January and February belong to the next calendar year of the shifted year.
    let year = year_of_era + era * 400;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// Returns the day of the week of the day `days` days after 1970-01-01 (before it when negative).
const fn weekday_from_days(days: i64) -> Weekday {
    // 1970-01-01 was a Thursday, index 3 when Monday is 0; `rem_euclid` keeps the index in 0..=6 also before 1970.
    match (days + 3).rem_euclid(7) {
        0 => Weekday::Monday,
        1 => Weekday::Tuesday,
        2 => Weekday::Wednesday,
        3 => Weekday::Thursday,
        4 => Weekday::Friday,
        5 => Weekday::Saturday,
        // Invariant: `rem_euclid(7)` gives 0 to 6, so this arm is 6.
        _ => Weekday::Sunday,
    }
}

/// Returns whether `year` is a leap year of the Gregorian rule: divisible by 4, except centuries not divisible by 400.
const fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// Returns the number of days of `month` in `year`: 31 or 30, February 28 or 29 by [`is_leap`].
///
/// Omitted validation: `month` in 1–12 is the caller's guarantee; any other value counts as a month of 31 days.
pub(crate) const fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

// endregion: Day count

// region: Instant

/// Checks the fields month to nanosecond of `civil` in this order and reports the first out of range: month outside
/// 1–12, day outside 1 to [`days_in_month`] of the year and month (February 29 only in a leap year), hour outside
/// 0–23, minute or second outside 0–59, nanosecond outside 0–999,999,999.
///
/// The year is not checked: each caller applies its own rule before or after. [`crate::Timestamp::from_civil`] refuses
/// a year outside the time range first; the timestamp parser takes any four-digit year and lets the range check after
/// the offset decide.
///
/// # Errors
/// [`RangeError::CivilField`] naming the first field out of range.
///
/// # Related
/// - [`local_nanos`] — counts the instant of fields this check passed.
pub(crate) const fn check_fields(civil: &CivilTime) -> Result<(), RangeError> {
    if civil.month < 1 || civil.month > 12 {
        return Err(RangeError::CivilField(CivilField::Month));
    }
    let day = civil.day as i64;
    if day < 1 || day > days_in_month(civil.year as i64, civil.month as i64) {
        return Err(RangeError::CivilField(CivilField::Day));
    }
    if civil.hour < 0 || civil.hour > 23 {
        return Err(RangeError::CivilField(CivilField::Hour));
    }
    if civil.minute < 0 || civil.minute > 59 {
        return Err(RangeError::CivilField(CivilField::Minute));
    }
    if civil.second < 0 || civil.second > 59 {
        return Err(RangeError::CivilField(CivilField::Second));
    }
    if civil.nanosecond < 0 || civil.nanosecond > 999_999_999 {
        return Err(RangeError::CivilField(CivilField::Nanosecond));
    }
    Ok(())
}

/// Returns the nanoseconds from 1970-01-01T00:00:00Z to the instant the fields of `civil` name in UTC, negative
/// before 1970, without a range check: the caller decides whether the count fits the time range, after an offset
/// when the fields are a local time.
///
/// Omitted validation: the fields are meaningful once [`check_fields`] passed; other values count on past their
/// field without panic. No overflow for any `i32` fields: the days stay below 2^40, the day count times
/// [`NANOS_PER_DAY`] below 2^87, and every other term below 2^74, far inside `i128`.
///
/// # Related
/// - [`check_fields`] — the check the fields pass first.
/// - [`days_from_civil`] — the day count of the date.
pub(crate) const fn local_nanos(civil: &CivilTime) -> i128 {
    let days = days_from_civil(civil.year as i64, civil.month as i64, civil.day as i64);

    // Sum in 128 bits: the days of the years 1677 and 2262, and of any four-digit year of a text, reach past the
    // `i64` range of nanoseconds, so only the exact sum shows whether the instant is in range.
    (days as i128) * (NANOS_PER_DAY as i128)
        + (civil.hour as i128) * (NANOS_PER_HOUR as i128)
        + (civil.minute as i128) * (NANOS_PER_MINUTE as i128)
        + (civil.second as i128) * (NANOS_PER_SEC as i128)
        + (civil.nanosecond as i128)
}

// endregion: Instant

// region: Code tests

/// Code tests of the day-count algorithms: both directions against each other for every day of the time range, the
/// eras before year 0, the leap-year rule, the month lengths, and every weekday.
#[cfg(test)]
mod tests {
    use super::{
        CivilField, CivilTime, RangeError, Weekday, check_fields, civil_from_days, days_from_civil, days_in_month,
        is_leap, local_nanos, weekday_from_days,
    };

    /// Day count of 1677-09-21, the day of `Timestamp::MIN`.
    const FIRST_DAY: i64 = -106_752;

    /// Day count of 2262-04-11, the day of `Timestamp::MAX`.
    const LAST_DAY: i64 = 106_751;

    /// Every day of the time range converts to a valid date and back to its count, and each next day is the next date:
    /// the day after in the month, the first of the next month, or January 1 of the next year.
    #[test]
    fn day_count_round_trips_for_every_day_of_the_time_range() {
        let mut previous = civil_from_days(FIRST_DAY - 1);

        for days in FIRST_DAY..=LAST_DAY {
            let (year, month, day) = civil_from_days(days);
            let (previous_year, previous_month, previous_day) = previous;
            let next_of_previous = if previous_day < days_in_month(previous_year, previous_month) {
                (previous_year, previous_month, previous_day + 1)
            } else if previous_month < 12 {
                (previous_year, previous_month + 1, 1)
            } else {
                (previous_year + 1, 1, 1)
            };

            assert_eq!(days_from_civil(year, month, day), days, "{year}-{month}-{day}");
            assert_eq!((year, month, day), next_of_previous, "day {days}");
            previous = (year, month, day);
        }
        assert_eq!(civil_from_days(FIRST_DAY), (1677, 9, 21));
        assert_eq!(civil_from_days(LAST_DAY), (2262, 4, 11));
    }

    /// The epoch and its neighbors, and leap days on both sides of the century rule, have their known counts.
    #[test]
    fn days_from_civil_known_dates() {
        let counts = [
            days_from_civil(1970, 1, 1),
            days_from_civil(1969, 12, 31),
            days_from_civil(1970, 1, 2),
            days_from_civil(2000, 2, 29),
            days_from_civil(1900, 3, 1),
            days_from_civil(2024, 2, 29),
        ];

        assert_eq!(counts, [0, -1, 1, 11_016, -25_508, 19_782]);
    }

    /// Dates of year 0 and before take the negative-era branches of both algorithms and still round trip:
    /// 0000-03-01 is the start of era 0, 0000-02-29 exists (year 0 is a leap year), -0001-12-31 lies in era −1.
    #[test]
    fn day_count_round_trips_before_year_zero() {
        let dates = [
            (0, 3, 1, -719_468),
            (0, 2, 29, -719_469),
            (0, 1, 1, -719_528),
            (-1, 12, 31, -719_529),
        ];

        for (year, month, day, days) in dates {
            assert_eq!(days_from_civil(year, month, day), days, "{year}-{month}-{day}");
            assert_eq!(civil_from_days(days), (year, month, day), "day {days}");
        }
    }

    /// The Gregorian rule: every 4th year, not every 100th, but every 400th.
    #[test]
    fn is_leap_follows_the_gregorian_rule() {
        let leap = [is_leap(2023), is_leap(2024), is_leap(1900), is_leap(2000), is_leap(0)];

        assert_eq!(leap, [false, true, false, true, true]);
    }

    /// Each month of 2023 has its length; February has 29 days in 2024 and 2000, 28 in 1900.
    #[test]
    fn days_in_month_gives_each_month_length() {
        let lengths_2023 = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12].map(|month| days_in_month(2023, month));
        let february = [days_in_month(2024, 2), days_in_month(2000, 2), days_in_month(1900, 2)];

        assert_eq!(lengths_2023, [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
        assert_eq!(february, [29, 29, 28]);
    }

    /// The week of 2023-11-13 runs Monday to Sunday, and the week of 1969-12-29 before 1970 does too.
    #[test]
    fn weekday_gives_every_day_of_the_week() {
        let week = [
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
            Weekday::Sunday,
        ];
        let after_1970 = [13, 14, 15, 16, 17, 18, 19].map(|day| CivilTime {
            year: 2023,
            month: 11,
            day,
            hour: 0,
            minute: 0,
            second: 0,
            nanosecond: 0,
        });
        let before_1970 = [-3, -2, -1, 0, 1, 2, 3].map(weekday_from_days);

        assert_eq!(after_1970.map(|fields| fields.weekday()), week);
        assert_eq!(before_1970, week);
    }

    /// Fields that name no date count on past the month: 2023-13-01 is 2024-01-01 (a Monday), 2023-11-00 is 2023-10-31
    /// (a Tuesday). The extreme `i32` fields neither overflow nor break the count: one day later is the next weekday.
    #[test]
    fn weekday_of_impossible_fields_counts_on_without_overflow() {
        let base = CivilTime {
            year: 2023,
            month: 11,
            day: 14,
            hour: 0,
            minute: 0,
            second: 0,
            nanosecond: 0,
        };
        let extreme = CivilTime {
            year: i32::MIN,
            month: i32::MAX,
            day: i32::MIN,
            ..base
        };
        let week = [
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
            Weekday::Sunday,
        ];

        let month_13 = CivilTime {
            month: 13,
            day: 1,
            ..base
        }
        .weekday();
        let day_0 = CivilTime { day: 0, ..base }.weekday();
        let extreme_index = week.iter().position(|&weekday| weekday == extreme.weekday());
        let next_index = week.iter().position(|&weekday| {
            weekday
                == CivilTime {
                    day: i32::MIN + 1,
                    ..extreme
                }
                .weekday()
        });

        assert_eq!((month_13, day_0), (Weekday::Monday, Weekday::Tuesday));
        assert_eq!(next_index, extreme_index.map(|index| (index + 1) % 7));
    }

    /// Builds calendar fields in reading order: date, then time of day, then nanoseconds.
    const fn fields(
        year: i32,
        month: i32,
        day: i32,
        hour: i32,
        minute: i32,
        second: i32,
        nanosecond: i32,
    ) -> CivilTime {
        CivilTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanosecond,
        }
    }

    /// Each field from month to nanosecond is refused one past each end of its range and accepted at both ends;
    /// February 29 follows the leap year of the fields.
    #[test]
    fn check_fields_refuses_each_field_past_its_range() {
        let field = |field| Err(RangeError::CivilField(field));
        let cases = [
            (fields(2023, 0, 1, 0, 0, 0, 0), field(CivilField::Month)),
            (fields(2023, 13, 1, 0, 0, 0, 0), field(CivilField::Month)),
            (fields(2023, 1, 0, 0, 0, 0, 0), field(CivilField::Day)),
            (fields(2023, 1, 32, 0, 0, 0, 0), field(CivilField::Day)),
            (fields(2023, 2, 29, 0, 0, 0, 0), field(CivilField::Day)),
            (fields(2024, 2, 29, 0, 0, 0, 0), Ok(())),
            (fields(2023, 1, 1, -1, 0, 0, 0), field(CivilField::Hour)),
            (fields(2023, 1, 1, 24, 0, 0, 0), field(CivilField::Hour)),
            (fields(2023, 1, 1, 0, -1, 0, 0), field(CivilField::Minute)),
            (fields(2023, 1, 1, 0, 60, 0, 0), field(CivilField::Minute)),
            (fields(2023, 1, 1, 0, 0, -1, 0), field(CivilField::Second)),
            (fields(2023, 1, 1, 0, 0, 60, 0), field(CivilField::Second)),
            (fields(2023, 1, 1, 0, 0, 0, -1), field(CivilField::Nanosecond)),
            (
                fields(2023, 1, 1, 0, 0, 0, 1_000_000_000),
                field(CivilField::Nanosecond),
            ),
            (fields(2023, 1, 1, 0, 0, 0, 0), Ok(())),
            (fields(2023, 12, 31, 23, 59, 59, 999_999_999), Ok(())),
        ];

        for (civil, expected) in cases {
            assert_eq!(check_fields(&civil), expected, "{civil:?}");
        }
    }

    /// The year is not checked, also far outside the time range; with every other field out of range the month is
    /// reported first.
    #[test]
    fn check_fields_leaves_the_year_and_reports_month_first() {
        let free_years = [
            check_fields(&fields(0, 1, 1, 0, 0, 0, 0)),
            check_fields(&fields(9_999, 12, 31, 0, 0, 0, 0)),
            check_fields(&fields(i32::MIN, 1, 1, 0, 0, 0, 0)),
        ];
        let all_wrong = check_fields(&fields(2023, 13, 32, 24, 60, 60, -1));

        assert_eq!(free_years, [Ok(()); 3]);
        assert_eq!(all_wrong, Err(RangeError::CivilField(CivilField::Month)));
    }

    /// The epoch counts 0, one nanosecond before it −1, and `time-a` its count; the last instant of 9999 lies past the
    /// `i64` range and is counted exactly; the extreme `i32` fields neither overflow nor panic.
    #[test]
    fn local_nanos_counts_exactly_in_128_bits() {
        let counts = [
            local_nanos(&fields(1970, 1, 1, 0, 0, 0, 0)),
            local_nanos(&fields(1969, 12, 31, 23, 59, 59, 999_999_999)),
            local_nanos(&fields(2023, 11, 14, 22, 13, 20, 0)),
            local_nanos(&fields(9_999, 12, 31, 23, 59, 59, 999_999_999)),
        ];
        let extreme = [
            fields(i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX),
            fields(i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN),
        ]
        .map(|civil| local_nanos(&civil));

        assert_eq!(counts, [0, -1, 1_700_000_000_000_000_000, 253_402_300_799_999_999_999]);
        assert!(
            extreme[0] > i128::from(i64::MAX) && extreme[1] < i128::from(i64::MIN),
            "{extreme:?}"
        );
    }
}

// endregion: Code tests
