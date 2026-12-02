// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of the timestamp's nanosecond count: creation from each unit and its range, the parts cut toward zero,
//! and checked arithmetic with signed durations at the edges of the time range.
//!
//! The fixture times come from `docs/reference/fixtures.md` § Values through [`common::fixtures`].

pub mod common;

use common::fixtures::{TIME_A_NANOS, TIME_MAX_NANOS, TIME_MIN_NANOS};
use network_inspector_values::{RangeError, Timestamp};

// region: Units

/// 1,700,000,000 s, 1,700,000,000,000 ms, 1,700,000,000,000,000 µs, and 1,700,000,000,000,000,000 ns are all `time-a`.
// card: TEST-VALUES-TIME-UNITS
#[test]
fn units_create_the_same_instant() {
    let time_a = Timestamp::from_nanos(TIME_A_NANOS);

    let created = [
        Timestamp::from_secs(1_700_000_000),
        Timestamp::from_millis(1_700_000_000_000),
        Timestamp::from_micros(1_700_000_000_000_000),
        Ok(Timestamp::from_nanos(1_700_000_000_000_000_000)),
    ];

    assert_eq!(created, [Ok(time_a); 4], "s, ms, µs, ns");
}

/// Each unit accepts the largest and smallest count whose instant lies in the time range and refuses the next one
/// outward, in both directions.
// card: TEST-VALUES-TIME-UNITS-RANGE
#[test]
fn units_refuse_counts_outside_the_time_range() {
    let refused = Err(RangeError::TimeOutOfRange);

    let seconds = [
        Timestamp::from_secs(9_223_372_036),
        Timestamp::from_secs(9_223_372_037),
        Timestamp::from_secs(-9_223_372_036),
        Timestamp::from_secs(-9_223_372_037),
    ];
    let millis = [
        Timestamp::from_millis(9_223_372_036_854),
        Timestamp::from_millis(9_223_372_036_855),
        Timestamp::from_millis(-9_223_372_036_854),
        Timestamp::from_millis(-9_223_372_036_855),
    ];
    let micros = [
        Timestamp::from_micros(9_223_372_036_854_775),
        Timestamp::from_micros(9_223_372_036_854_776),
        Timestamp::from_micros(-9_223_372_036_854_775),
        Timestamp::from_micros(-9_223_372_036_854_776),
    ];

    assert_eq!(
        seconds,
        [
            Ok(Timestamp::from_nanos(9_223_372_036_000_000_000)),
            refused,
            Ok(Timestamp::from_nanos(-9_223_372_036_000_000_000)),
            refused,
        ],
        "seconds"
    );
    assert_eq!(
        millis,
        [
            Ok(Timestamp::from_nanos(9_223_372_036_854_000_000)),
            refused,
            Ok(Timestamp::from_nanos(-9_223_372_036_854_000_000)),
            refused,
        ],
        "milliseconds"
    );
    assert_eq!(
        micros,
        [
            Ok(Timestamp::from_nanos(9_223_372_036_854_775_000)),
            refused,
            Ok(Timestamp::from_nanos(-9_223_372_036_854_775_000)),
            refused,
        ],
        "microseconds"
    );
}

// endregion: Units

// region: Parts

/// 1,500,000,999 ns reads as 1,500,000 µs, 1,500 ms, 1 s, and 500,000,999 ns within the second: cut, not rounded.
// card: TEST-VALUES-TIME-PARTS
#[test]
fn parts_cut_toward_zero() {
    let time = Timestamp::from_nanos(1_500_000_999);

    let parts = (time.as_micros(), time.as_millis(), time.as_secs(), time.subsec_nanos());

    assert_eq!(parts, (1_500_000, 1_500, 1, 500_000_999));
}

/// −1,500,000,000 ns reads as −1 s and −500,000,000 ns within the second, −1,500 ms, and −1,500,000 µs: cut toward
/// zero, not floored.
// card: TEST-VALUES-TIME-PARTS-NEGATIVE
#[test]
fn parts_before_1970_cut_toward_zero() {
    let time = Timestamp::from_nanos(-1_500_000_000);

    let parts = (time.as_secs(), time.subsec_nanos(), time.as_millis(), time.as_micros());

    assert_eq!(parts, (-1, -500_000_000, -1_500, -1_500_000));
}

// endregion: Parts

// region: Arithmetic

/// The timestamp of 1 s minus that of 5 s is −4 s; 5 s minus 1 s is 4 s.
// card: TEST-VALUES-TIME-ARITH-NEGATIVE
#[test]
fn nanos_since_later_timestamp_is_negative() {
    let one = Timestamp::from_secs(1).unwrap();
    let five = Timestamp::from_secs(5).unwrap();

    let durations = (one.checked_nanos_since(five), five.checked_nanos_since(one));

    assert_eq!(durations, (Ok(-4_000_000_000), Ok(4_000_000_000)));
}

/// Durations are exact to the nanosecond in both signs: 150 ns, 1 ns, and −150 ns.
// card: TEST-VALUES-TIME-ARITH-NANOS
#[test]
fn nanos_since_is_exact_to_one_nanosecond() {
    let time_a = Timestamp::from_nanos(TIME_A_NANOS);
    let plus_150 = time_a.checked_add_nanos(150).unwrap();
    let plus_1 = time_a.checked_add_nanos(1).unwrap();

    let durations = [
        plus_150.checked_nanos_since(time_a),
        plus_1.checked_nanos_since(time_a),
        time_a.checked_nanos_since(plus_150),
    ];

    assert_eq!(durations, [Ok(150), Ok(1), Ok(-150)]);
}

/// Results beyond either end of the time range or the duration range are refused; the extreme durations themselves,
/// and subtracting the smallest duration from −1 ns, are exact.
// card: TEST-VALUES-TIME-ARITH-OVERFLOW
#[test]
fn arithmetic_beyond_the_ranges_is_refused() {
    let min = Timestamp::from_nanos(TIME_MIN_NANOS);
    let max = Timestamp::from_nanos(TIME_MAX_NANOS);
    let minus_one = Timestamp::from_nanos(-1);
    let one = Timestamp::from_nanos(1);
    let zero = Timestamp::from_nanos(0);

    let refused_times = [
        max.checked_add_nanos(1_000),
        min.checked_sub_nanos(1_000),
        one.checked_add_nanos(i64::MAX),
    ];
    let refused_durations = [max.checked_nanos_since(minus_one), min.checked_nanos_since(one)];
    let extreme_durations = [max.checked_nanos_since(zero), min.checked_nanos_since(zero)];
    let minus_smallest = minus_one.checked_sub_nanos(i64::MIN);

    assert_eq!(
        refused_times,
        [Err(RangeError::TimeOutOfRange); 3],
        "max + 1 µs, min − 1 µs, 1 ns + max"
    );
    assert_eq!(
        refused_durations,
        [Err(RangeError::DurationOutOfRange); 2],
        "max − (−1 ns), min − 1 ns"
    );
    assert_eq!(
        extreme_durations,
        [Ok(9_223_372_036_854_775_807), Ok(-9_223_372_036_854_775_808)]
    );
    assert_eq!(minus_smallest, Ok(max), "−1 ns − smallest duration");
}

// endregion: Arithmetic
