// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of the calendar fields of a timestamp (UTC, proleptic Gregorian): creation from fields, refusal of dates
//! that do not exist, of fields out of range, and of instants outside the time range, and the fields and weekday of
//! instants after, before, and at the edges of the time range.
//!
//! The fixture times come from `docs/reference/fixtures.md` § Values through [`common::fixtures`].

pub mod common;

use common::fixtures::{TIME_A_NANOS, TIME_MAX_NANOS, TIME_MIN_NANOS};
use network_inspector_values::{CivilField, CivilTime, RangeError, Timestamp, Weekday};

// region: Helpers

/// Builds the calendar fields of one instant in reading order: date, then time of day, then nanoseconds.
const fn civil(year: i32, month: i32, day: i32, hour: i32, minute: i32, second: i32, nanosecond: i32) -> CivilTime {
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

/// The fields of `time-a`: 2023-11-14 22:13:20.000000000.
const TIME_A_CIVIL: CivilTime = civil(2023, 11, 14, 22, 13, 20, 0);

// endregion: Helpers

// region: From fields

/// 2023-11-14 22:13:20 with 0 and 1 ns are `time-a` and `time-a` + 1 ns; 1969-12-31 23:59:59.999999999 is −1 ns.
// card: TEST-VALUES-TIME-FROM-CIVIL
#[test]
fn from_civil_creates_the_instant_of_the_fields() {
    let created = [
        Timestamp::from_civil(TIME_A_CIVIL),
        Timestamp::from_civil(civil(2023, 11, 14, 22, 13, 20, 1)),
        Timestamp::from_civil(civil(1969, 12, 31, 23, 59, 59, 999_999_999)),
    ];

    assert_eq!(
        created,
        [
            Ok(Timestamp::from_nanos(TIME_A_NANOS)),
            Ok(Timestamp::from_nanos(TIME_A_NANOS + 1)),
            Ok(Timestamp::from_nanos(-1)),
        ]
    );
}

/// Dates that do not exist, fields out of range, and instants of the years 1677 and 2262 outside the time range are
/// refused; 2024-02-29 and the two edge instants of the range are accepted.
// card: TEST-VALUES-TIME-CIVIL-REFUSED
#[test]
fn from_civil_refuses_missing_dates_fields_and_instants_out_of_range() {
    let field = |field| Err(RangeError::CivilField(field));
    let cases = [
        ("2023-02-29", civil(2023, 2, 29, 0, 0, 0, 0), field(CivilField::Day)),
        ("2024-02-30", civil(2024, 2, 30, 0, 0, 0, 0), field(CivilField::Day)),
        ("month 0", civil(2023, 0, 14, 22, 13, 20, 0), field(CivilField::Month)),
        ("month 13", civil(2023, 13, 14, 22, 13, 20, 0), field(CivilField::Month)),
        ("day 0", civil(2023, 11, 0, 22, 13, 20, 0), field(CivilField::Day)),
        ("hour 24", civil(2023, 11, 14, 24, 13, 20, 0), field(CivilField::Hour)),
        (
            "minute 60",
            civil(2023, 11, 14, 22, 60, 20, 0),
            field(CivilField::Minute),
        ),
        (
            "second 60",
            civil(2023, 11, 14, 22, 13, 60, 0),
            field(CivilField::Second),
        ),
        (
            "nanosecond 1,000,000,000",
            civil(2023, 11, 14, 22, 13, 20, 1_000_000_000),
            field(CivilField::Nanosecond),
        ),
        (
            "nanosecond -1",
            civil(2023, 11, 14, 22, 13, 20, -1),
            field(CivilField::Nanosecond),
        ),
        ("year 1600", civil(1600, 1, 1, 0, 0, 0, 0), field(CivilField::Year)),
        (
            "2262-04-11 23:47:16.854775808",
            civil(2262, 4, 11, 23, 47, 16, 854_775_808),
            Err(RangeError::TimeOutOfRange),
        ),
        (
            "1677-09-21 00:12:43.145224191",
            civil(1677, 9, 21, 0, 12, 43, 145_224_191),
            Err(RangeError::TimeOutOfRange),
        ),
        (
            "2024-02-29",
            civil(2024, 2, 29, 0, 0, 0, 0),
            Timestamp::from_secs(1_709_164_800),
        ),
        (
            "2262-04-11 23:47:16.854775807",
            civil(2262, 4, 11, 23, 47, 16, 854_775_807),
            Ok(Timestamp::from_nanos(TIME_MAX_NANOS)),
        ),
        (
            "1677-09-21 00:12:43.145224192",
            civil(1677, 9, 21, 0, 12, 43, 145_224_192),
            Ok(Timestamp::from_nanos(TIME_MIN_NANOS)),
        ),
    ];

    for (name, fields, expected) in cases {
        let created = Timestamp::from_civil(fields);

        assert_eq!(created, expected, "{name}");
    }
}

// endregion: From fields

// region: To fields

/// `time-a` reads as 2023-11-14 22:13:20.000000000, a Tuesday, and its fields create `time-a` again.
// card: TEST-VALUES-TIME-TO-CIVIL
#[test]
fn to_civil_gives_fields_weekday_and_round_trips() {
    let time_a = Timestamp::from_nanos(TIME_A_NANOS);

    let fields = time_a.to_civil();
    let weekday = fields.weekday();
    let back = Timestamp::from_civil(fields);

    assert_eq!((fields, weekday), (TIME_A_CIVIL, Weekday::Tuesday));
    assert_eq!(back, Ok(time_a));
}

/// −1 ns reads as 1969-12-31 23:59:59.999999999, a Wednesday, with no negative field; `time-min` and `time-max` read
/// as 1677-09-21 00:12:43.145224192 and 2262-04-11 23:47:16.854775807.
// card: TEST-VALUES-TIME-CIVIL-EDGES
#[test]
fn to_civil_before_1970_and_at_the_range_edges() {
    let minus_one = Timestamp::from_nanos(-1).to_civil();
    let min = Timestamp::from_nanos(TIME_MIN_NANOS).to_civil();
    let max = Timestamp::from_nanos(TIME_MAX_NANOS).to_civil();

    assert_eq!(
        (minus_one, minus_one.weekday()),
        (civil(1969, 12, 31, 23, 59, 59, 999_999_999), Weekday::Wednesday),
        "-1 ns"
    );
    assert_eq!(min, civil(1677, 9, 21, 0, 12, 43, 145_224_192), "time-min");
    assert_eq!(max, civil(2262, 4, 11, 23, 47, 16, 854_775_807), "time-max");
}

// endregion: To fields
