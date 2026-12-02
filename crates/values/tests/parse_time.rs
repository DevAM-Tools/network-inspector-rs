// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests that parse the timestamp from text: RFC 3339 date-times with fraction and offset, the offset across a
//! day and the range ends, the refused spellings, the calendar checks, the time range, the shortest and the longest
//! text, the short forms with and without their option, and the letters `t` and `z`.
//!
//! The fixture values come from `docs/reference/fixtures.md` § Values through [`common::fixtures`]; the rules from
//! `docs/reference/values.md` § Timestamp text.
//!
//! Host effect: Contained — in-process parsing only.

pub mod common;

use common::fixtures::{TIME_A_NANOS, TIME_MAX_NANOS, TIME_MAX_TEXT, TIME_MIN_NANOS, TIME_MIN_TEXT};
use network_inspector_values::{ParseError, TimeParseOptions, Timestamp, ValueKind};

// region: Helpers

/// Nanoseconds per minute, to state offsets.
const NANOS_PER_MINUTE: i64 = 60_000_000_000;

/// The timestamp `nanos` nanoseconds after `time-a`.
fn time_a_plus(nanos: i64) -> Result<Timestamp, ParseError> {
    Ok(Timestamp::from_nanos(TIME_A_NANOS + nanos))
}

/// Parses each of `texts` through `FromStr` and checks that each is refused as a timestamp; the text labels a failure.
fn assert_refused(texts: &[&str]) {
    for text in texts {
        let refused = text.parse::<Timestamp>().map_err(|error| error.kind());

        assert_eq!(refused, Err(ValueKind::Timestamp), "{text:?}");
    }
}

/// Parses `text` through `FromStr` and returns the default text of the value, or the refused kind.
fn reread(text: &str) -> Result<String, ValueKind> {
    text.parse::<Timestamp>()
        .map(|time| time.to_string())
        .map_err(|error| error.kind())
}

// endregion: Helpers

// region: RFC 3339

/// `2023-11-14T22:13:20.000000001Z` reads 1,700,000,000,000,000,001 ns.
// card: TEST-VALUES-TIME-PARSE
#[test]
fn time_parse_keeps_the_last_fraction_digit() {
    let parsed = "2023-11-14T22:13:20.000000001Z".parse::<Timestamp>();

    assert_eq!(parsed, Ok(Timestamp::from_nanos(1_700_000_000_000_000_001)));
}

/// Without fraction, with 1 and 9 fraction digits, with a positive and a negative offset, and with `-00:00`: each reads
/// its instant in UTC.
// card: TEST-VALUES-TIME-PARSE-RFC3339
#[test]
fn time_parse_rfc3339_fraction_and_offset() {
    let cases = [
        ("2023-11-14T22:13:20Z", time_a_plus(0)),
        ("2023-11-14T22:13:20.5Z", time_a_plus(500_000_000)),
        ("2023-11-14T22:13:20.123456789Z", time_a_plus(123_456_789)),
        ("2023-11-14T23:13:20+01:00", time_a_plus(0)),
        ("2023-11-14T17:13:20.25-05:00", time_a_plus(250_000_000)),
        ("2023-11-14T22:13:20-00:00", time_a_plus(0)),
    ];

    for (text, expected) in cases {
        assert_eq!(text.parse::<Timestamp>(), expected, "{text}");
    }
}

/// Offsets that cross a day and a year, the widest offsets `±23:59`, the refused offsets `+24:00`, `+12:60`, and
/// `+1:00`, and the instant one second past `time-max` written with an offset.
// card: TEST-VALUES-TIME-PARSE-OFFSET
#[test]
fn time_parse_offset_crosses_days_and_range_end() {
    let across = [reread("2023-12-31T23:30:00-01:00"), reread("2024-01-01T00:30:00+01:00")];
    let widest = [
        "2023-11-14T22:13:20+23:59".parse::<Timestamp>(),
        "2023-11-14T22:13:20-23:59".parse::<Timestamp>(),
    ];
    let edge = "2262-04-11T23:47:16Z".parse::<Timestamp>();

    assert_eq!(
        across,
        [
            Ok(String::from("2024-01-01T00:30:00.000000000Z")),
            Ok(String::from("2023-12-31T23:30:00.000000000Z")),
        ]
    );
    assert_eq!(
        widest,
        [
            time_a_plus(-1_439 * NANOS_PER_MINUTE),
            time_a_plus(1_439 * NANOS_PER_MINUTE)
        ]
    );
    assert_refused(&[
        "2023-11-14T22:13:20+24:00",
        "2023-11-14T22:13:20+12:60",
        "2023-11-14T22:13:20+1:00",
    ]);
    assert_eq!(edge, Ok(Timestamp::from_nanos(TIME_MAX_NANOS - 854_775_807)));
    assert_refused(&["2262-04-12T00:47:17+01:00"]);
}

/// Twelve spellings that RFC 3339 does not allow are each refused.
// card: TEST-VALUES-TIME-PARSE-FORMS
#[test]
fn time_parse_other_spellings_are_refused() {
    assert_refused(&[
        "2023-11-14 22:13:20Z",
        "2023-11-14T22:13:20.0000000001Z",
        "2023-11-14T22:13:20.Z",
        "2023-11-14T22:13:20",
        "2023-11-14T22:13Z",
        "2023-11-14T22:13:20+0100",
        "20231114T221320Z",
        "2023-1-14T22:13:20Z",
        "2023-11-14T22:1a:20Z",
        "2023/11/14T22:13:20Z",
        "2023-11-14T22-13-20Z",
        "2023-11-14T22:13:20,5Z",
    ]);
}

/// February 29 of a leap year and the last nanosecond of a year are accepted; a day the month does not have, hour 24,
/// minute 60, second 60, month 0 and 13, and day 0 and 32 are refused.
// card: TEST-VALUES-TIME-PARSE-CALENDAR
#[test]
fn time_parse_calendar_fields_are_checked() {
    let accepted = ["2024-02-29T00:00:00.000000000Z", "2023-12-31T23:59:59.999999999Z"];

    for text in accepted {
        assert_eq!(reread(text), Ok(String::from(text)), "{text}");
    }
    assert_refused(&[
        "2023-02-29T00:00:00.000000000Z",
        "2023-04-31T00:00:00.000000000Z",
        "2023-11-14T24:00:00.000000000Z",
        "2023-11-14T00:60:00.000000000Z",
        "2016-12-31T23:59:60.000000000Z",
        "2023-00-01T00:00:00.000000000Z",
        "2023-13-01T00:00:00.000000000Z",
        "2023-01-00T00:00:00.000000000Z",
        "2023-01-32T00:00:00.000000000Z",
    ]);
}

/// The texts of `time-min` and `time-max` read both ends; one nanosecond beyond either end, and the year 1600, are
/// refused.
// card: TEST-VALUES-TIME-PARSE-RANGE
#[test]
fn time_parse_range_ends() {
    let ends = (TIME_MIN_TEXT.parse::<Timestamp>(), TIME_MAX_TEXT.parse::<Timestamp>());

    assert_eq!(
        ends,
        (
            Ok(Timestamp::from_nanos(TIME_MIN_NANOS)),
            Ok(Timestamp::from_nanos(TIME_MAX_NANOS))
        )
    );
    assert_refused(&[
        "1677-09-21T00:12:43.145224191Z",
        "2262-04-11T23:47:16.854775808Z",
        "1600-01-01T00:00:00.000000000Z",
    ]);
}

/// The longest text, 35 characters, is read without an option; the shortest, 19 characters, with the short forms.
// card: TEST-VALUES-TIME-PARSE-LENGTH
#[test]
fn time_parse_longest_and_shortest_text() {
    let longest = "2023-11-14T23:13:20.123456789+01:00";
    let shortest = "2023-11-14 22:13:20";

    let parsed = (
        longest.parse::<Timestamp>(),
        Timestamp::parse_with(shortest, TimeParseOptions::SHORT_FORMS),
    );

    assert_eq!((longest.len(), shortest.len()), (35, 19));
    assert_eq!(parsed, (time_a_plus(123_456_789), time_a_plus(0)));
}

// endregion: RFC 3339

// region: Short forms

/// With the short-form option a space for `T`, a missing zone, both, a short fraction, and an RFC 3339 offset are read.
// card: TEST-VALUES-TIME-PARSE-SHORT
#[test]
fn time_parse_short_forms_with_option() {
    let cases = [
        ("2023-11-14 22:13:20.000000000Z", time_a_plus(0)),
        ("2023-11-14T22:13:20.000000000", time_a_plus(0)),
        ("2023-11-14 22:13:20.000000000", time_a_plus(0)),
        ("2023-11-14 22:13:20.5", time_a_plus(500_000_000)),
        ("2023-11-14T23:13:20+01:00", time_a_plus(0)),
    ];

    for (text, expected) in cases {
        assert_eq!(
            Timestamp::parse_with(text, TimeParseOptions::SHORT_FORMS),
            expected,
            "{text}"
        );
    }
}

/// Without the option each short form is refused; with it the same text is read; without it again it is refused, so
/// the option does not stick between calls.
// card: TEST-VALUES-TIME-SHORT-OFF
#[test]
fn time_parse_short_forms_need_the_option_each_call() {
    let texts = [
        "2023-11-14 22:13:20.000000000Z",
        "2023-11-14T22:13:20.000000000",
        "2023-11-14 22:13:20.000000000",
    ];

    for text in texts {
        let before = text.parse::<Timestamp>().map_err(|error| error.kind());
        let with_option = Timestamp::parse_with(text, TimeParseOptions::SHORT_FORMS);
        let after = Timestamp::parse_with(text, TimeParseOptions::RFC3339).map_err(|error| error.kind());

        assert_eq!(before, Err(ValueKind::Timestamp), "{text} before");
        assert_eq!(with_option, time_a_plus(0), "{text} with the option");
        assert_eq!(after, Err(ValueKind::Timestamp), "{text} after");
    }
}

// endregion: Short forms

// region: Letter case

/// The letters `t` and `z` in lower case read `time-a`, alone and next to an upper-case `Z`.
// card: TEST-VALUES-PARSE-CASE-TIME
#[test]
fn time_parse_lower_case_letters() {
    let parsed = [
        "2023-11-14t22:13:20.000000000z".parse::<Timestamp>(),
        "2023-11-14t22:13:20.000000000Z".parse::<Timestamp>(),
    ];

    assert_eq!(parsed, [time_a_plus(0), time_a_plus(0)]);
}

// endregion: Letter case
