// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of the timestamp text: the written form with nine fraction digits and `Z`, instants before 1970, the two
//! text options and the length each gives, the ends of the time range, and the texts of the unit, arithmetic, and
//! frame-time cards that read a timestamp as text.
//!
//! Every text is read twice where the card allows it: written into a caller buffer by `format_into` and formatted by
//! `{}`. The fixture values come from `docs/reference/fixtures.md` § Values through [`common::fixtures`].
//!
//! Host effect: Contained — in-process formatting only.

pub mod common;

use common::fixtures::{TIME_A_NANOS, TIME_A_TEXT, TIME_MAX_NANOS, TIME_MAX_TEXT, TIME_MIN_NANOS, TIME_MIN_TEXT};
use common::{FILL, format_owned};
use network_inspector_values::{RangeError, TimeTextOptions, Timestamp};

// region: Helpers

/// Returns the text of `time` with the default options written by `format_into` into a buffer of the maximum length,
/// and the text of `{}`.
fn time_texts(time: Timestamp) -> (Result<String, (usize, usize)>, String) {
    let (written, _) =
        format_owned::<{ Timestamp::MAX_TEXT_LEN }>(|buffer| time.format_into(buffer, TimeTextOptions::new()));
    (written, format!("{time}"))
}

/// Returns both texts of [`time_texts`] when they agree, so a test compares one text; a disagreement fails at once.
fn time_text(time: Timestamp) -> String {
    let (written, displayed) = time_texts(time);
    assert_eq!(
        written.as_deref(),
        Ok(displayed.as_str()),
        "format_into and {{}} of {time:?}"
    );
    displayed
}

// endregion: Helpers

// region: Written form

/// `time-a` and the timestamp 1 ns are written with the date, `T`, the time of day, nine fraction digits, and `Z`.
// card: TEST-VALUES-TIME-TEXT
#[test]
fn time_text_fixture_and_one_nanosecond_have_nine_digits_and_zone_mark() {
    let time_a = Timestamp::from_nanos(TIME_A_NANOS);
    let one = Timestamp::from_nanos(1);

    let texts = (time_text(time_a), time_text(one));

    assert_eq!(
        texts,
        (
            String::from("2023-11-14T22:13:20.000000000Z"),
            String::from("1970-01-01T00:00:00.000000001Z")
        )
    );
}

/// −1 ns and −1,500,000,000 ns lie in the last second of 1969: the date and time of day are floored, the fraction is
/// counted forward from the earlier second and never negative.
// card: TEST-VALUES-TIME-PRE-EPOCH
#[test]
fn time_text_before_1970_is_floored_with_positive_fraction() {
    let texts = (
        time_text(Timestamp::from_nanos(-1)),
        time_text(Timestamp::from_nanos(-1_500_000_000)),
    );

    assert_eq!(
        texts,
        (
            String::from("1969-12-31T23:59:59.999999999Z"),
            String::from("1969-12-31T23:59:58.500000000Z")
        )
    );
}

// endregion: Written form

// region: Options

/// `time-a` with no option, with the space, without the zone mark, with both, and with no option again: each text as
/// the returned characters and as the bytes in the buffer, and an option never sticks to the next call.
// card: TEST-VALUES-TIME-TEXT-OPTIONS
#[test]
fn time_text_options_change_only_their_part_and_do_not_stick() {
    let time = Timestamp::from_nanos(TIME_A_NANOS);
    let calls = [
        (TimeTextOptions::new(), "2023-11-14T22:13:20.000000000Z"),
        (
            TimeTextOptions::new().space_separator(),
            "2023-11-14 22:13:20.000000000Z",
        ),
        (TimeTextOptions::new().no_zone_mark(), "2023-11-14T22:13:20.000000000"),
        (
            TimeTextOptions::new().space_separator().no_zone_mark(),
            "2023-11-14 22:13:20.000000000",
        ),
        (TimeTextOptions::new(), "2023-11-14T22:13:20.000000000Z"),
    ];

    for (options, want) in calls {
        let (written, buffer) = format_owned::<{ Timestamp::MAX_TEXT_LEN }>(|buffer| time.format_into(buffer, options));

        assert_eq!(written.as_deref(), Ok(want), "{options:?}");
        assert_eq!(buffer.get(..want.len()), Some(want.as_bytes()), "bytes of {options:?}");
    }
}

/// The length of `time-a` is 29 without the zone mark and 30 with it; without the zone mark a buffer of 29 holds the
/// text, and one of 28 is refused and keeps its bytes.
// card: TEST-VALUES-TIME-OPTIONS-LENGTH
#[test]
fn time_text_length_follows_zone_mark_option() {
    let time = Timestamp::from_nanos(TIME_A_NANOS);
    let no_zone = TimeTextOptions::new().no_zone_mark();

    let lengths = (time.text_len(no_zone), time.text_len(TimeTextOptions::new()));
    let (fits, fits_buffer) = format_owned::<29>(|buffer| time.format_into(buffer, no_zone));
    let (short, short_buffer) = format_owned::<28>(|buffer| time.format_into(buffer, no_zone));

    assert_eq!(lengths, (29, 30));
    assert_eq!(fits.as_deref(), Ok("2023-11-14T22:13:20.000000000"));
    assert_eq!(&fits_buffer, b"2023-11-14T22:13:20.000000000");
    assert_eq!((short, short_buffer), (Err((29, 28)), [FILL; 28]));
}

// endregion: Options

// region: Time range

/// The timestamp 0 ns is the epoch 1970-01-01T00:00:00Z.
// card: TEST-VALUES-TIME-RANGE
#[test]
fn time_text_zero_is_the_epoch() {
    let text = time_text(Timestamp::from_nanos(0));

    assert_eq!(text, "1970-01-01T00:00:00.000000000Z");
}

/// `time-min` and `time-max` are written as the two ends of the time range, in the years 1677 and 2262.
// card: TEST-VALUES-TIME-RANGE-EDGES
#[test]
fn time_text_range_ends() {
    let texts = (
        time_text(Timestamp::from_nanos(TIME_MIN_NANOS)),
        time_text(Timestamp::from_nanos(TIME_MAX_NANOS)),
    );

    assert_eq!(texts, (String::from(TIME_MIN_TEXT), String::from(TIME_MAX_TEXT)));
    assert_eq!(
        (TIME_MIN_TEXT, TIME_MAX_TEXT),
        ("1677-09-21T00:12:43.145224192Z", "2262-04-11T23:47:16.854775807Z")
    );
}

// endregion: Time range

// region: Units and arithmetic

/// Seconds plus nanoseconds are added as given, also negative or beyond one second, up to both range ends exactly;
/// one nanosecond past either end is refused.
// card: TEST-VALUES-TIME-UNITS-NANOS
#[test]
fn time_units_seconds_plus_nanoseconds_texts_and_ends() {
    let texts = [
        Timestamp::from_secs_nanos(1, 1_500_000_000).map(time_text),
        Timestamp::from_secs_nanos(1, -500_000_000).map(time_text),
        Timestamp::from_secs_nanos(0, 3_000_000_000).map(time_text),
        Timestamp::from_secs_nanos(9_223_372_036, 854_775_807).map(time_text),
        Timestamp::from_secs_nanos(-9_223_372_036, -854_775_808).map(time_text),
    ];
    let refused = [
        Timestamp::from_secs_nanos(9_223_372_036, 854_775_808),
        Timestamp::from_secs_nanos(-9_223_372_036, -854_775_809),
    ];

    assert_eq!(
        texts,
        [
            Ok(String::from("1970-01-01T00:00:02.500000000Z")),
            Ok(String::from("1970-01-01T00:00:00.500000000Z")),
            Ok(String::from("1970-01-01T00:00:03.000000000Z")),
            Ok(String::from(TIME_MAX_TEXT)),
            Ok(String::from(TIME_MIN_TEXT)),
        ]
    );
    assert_eq!(refused, [Err(RangeError::TimeOutOfRange); 2]);
}

/// 1.5 s added to `time-a` and subtracted from the sum gives `…21.5` and `time-a` again; the sum minus `time-a` is
/// 1.5 s.
// card: TEST-VALUES-TIME-ARITH
#[test]
fn time_arith_add_then_subtract_texts_and_difference() {
    let time_a = Timestamp::from_nanos(TIME_A_NANOS);

    let sum = time_a.checked_add_nanos(1_500_000_000);
    let back = sum.and_then(|sum| sum.checked_sub_nanos(1_500_000_000));
    let difference = sum.and_then(|sum| sum.checked_nanos_since(time_a));

    assert_eq!(sum.map(time_text), Ok(String::from("2023-11-14T22:13:21.500000000Z")));
    assert_eq!(back.map(time_text), Ok(String::from(TIME_A_TEXT)));
    assert_eq!(difference, Ok(1_500_000_000));
}

// endregion: Units and arithmetic

// region: Scenario

/// Two frame times given as seconds plus microseconds, 1,700,000,000 s + 250 µs and + 1,250 µs, are converted through
/// the microsecond unit and written as text; the gap of the second minus the first is 1 ms.
// card: TEST-VALUES-SCENARIO-TIME
#[test]
fn scenario_frame_times_from_microseconds_text_and_gap() {
    let frame_time = |secs: i64, micros: i64| Timestamp::from_micros(secs * 1_000_000 + micros);

    let first = frame_time(1_700_000_000, 250);
    let second = frame_time(1_700_000_000, 1_250);
    let gap = second.and_then(|second| first.and_then(|first| second.checked_nanos_since(first)));
    let texts = (first.map(time_text), second.map(time_text));

    assert_eq!(
        texts,
        (
            Ok(String::from("2023-11-14T22:13:20.000250000Z")),
            Ok(String::from("2023-11-14T22:13:20.001250000Z"))
        )
    );
    assert!(texts.0.is_ok_and(|text| text.ends_with(".000250000Z")));
    assert!(texts.1.is_ok_and(|text| text.ends_with(".001250000Z")));
    assert_eq!(gap, Ok(1_000_000));
}

// endregion: Scenario
