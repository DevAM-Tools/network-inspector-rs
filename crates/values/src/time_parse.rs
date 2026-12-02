// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The reading of a timestamp text: its two reading options ([`TimeParseOptions`]) and the parser of the RFC 3339
//! date-time `yyyy-MM-ddTHH:mm:ss[.fraction](Z|±HH:mm)` with every field at its fixed place.
//!
//! The parser reads the calendar fields, checks them with `civil::check_fields`, counts the instant they name as if
//! they were UTC in 128 bits with `civil::local_nanos`, subtracts the offset, and only then checks the time range. So
//! an instant is judged after its offset: `2262-04-12T00:30:00+01:00` is read although its fields lie past
//! `Timestamp::MAX`, and no intermediate count can wrap.
//!
//! Reference: `docs/reference/values.md` § Timestamp text, § Parse rules.

use crate::civil::{self, CivilTime};
use crate::timestamp::NANOS_PER_MINUTE;

// region: Options

/// The reading options of a timestamp text: RFC 3339 date-times only ([`TimeParseOptions::RFC3339`], the default),
/// or also the short forms ([`TimeParseOptions::SHORT_FORMS`]).
///
/// The caller passes the options to each [`crate::Timestamp::parse_with`] call; nothing remembers them, so a call in
/// [`TimeParseOptions::RFC3339`] refuses a short form again. `FromStr` reads in the default.
///
/// # Examples
/// ```
/// use network_inspector_values::{TimeParseOptions, Timestamp};
///
/// assert_eq!(TimeParseOptions::default(), TimeParseOptions::RFC3339);
/// let time = Timestamp::parse_with("2023-11-14 22:13:20", TimeParseOptions::SHORT_FORMS)?;
/// assert_eq!(time.as_nanos(), 1_700_000_000_000_000_000);
/// # Ok::<(), network_inspector_values::ParseError>(())
/// ```
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`crate::Timestamp::parse_with`] — the call that takes the options.
/// - [`crate::TimeTextOptions`] — the options of writing; its forms with a space or without `Z` need the short forms
///   to be read back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TimeParseOptions {
    /// Also reads a space instead of `T` and a text without zone as UTC.
    short_forms: bool,
}

impl TimeParseOptions {
    /// RFC 3339 date-times only: `T` or `t` between date and time, and the zone `Z`, `z`, or `±HH:mm`. The default.
    pub const RFC3339: Self = Self { short_forms: false };

    /// Every RFC 3339 date-time, and also the short forms: a space instead of `T`, and a text without zone, read as
    /// UTC; both may come together, as in `2023-11-14 22:13:20.5`.
    pub const SHORT_FORMS: Self = Self { short_forms: true };
}

// endregion: Options

// region: Parser

/// Length of the shortest text, `yyyy-MM-dd HH:mm:ss`: 19 characters, a short form without fraction and zone.
const MIN_TEXT_LEN: usize = 19;

/// Length of the longest text, `yyyy-MM-ddTHH:mm:ss.nnnnnnnnn+HH:mm`: 35 characters.
const MAX_TEXT_LEN: usize = 35;

/// Length of the head `yyyy-MM-ddTHH:mm:ss` that every text starts with.
const HEAD_LEN: usize = 19;

/// Most fraction digits: nine, one per decimal place down to the nanosecond.
const MAX_FRACTION_DIGITS: usize = 9;

/// Reads the instant of `rest`, the trimmed text as ASCII bytes, in `options` and returns its count of nanoseconds
/// since 1970-01-01T00:00:00Z; `None` for any other bytes, fields out of range, or an instant outside the time range.
///
/// # Related
/// - [`civil::check_fields`], [`civil::local_nanos`] — check the fields and count the instant before the offset.
/// - [`crate::Timestamp::format_into`] — writes texts this reads.
pub(crate) fn parse_ascii(rest: &[u8], options: TimeParseOptions) -> Option<i64> {
    // Security: the text is untrusted. The length is checked before any character, so a hostile text costs no more
    // than its trim and a walk of 35 bytes. Rejected: walking first, whose cost would grow with the input.
    if !(MIN_TEXT_LEN..=MAX_TEXT_LEN).contains(&rest.len()) {
        return None;
    }

    // The head at its fixed places, then the optional fraction, then the zone, which must end the text.
    let (head, tail) = rest.split_at_checked(HEAD_LEN)?;
    let fields = read_head(head, options)?;
    let (nanosecond, zone) = read_fraction(tail)?;
    let offset_minutes = read_zone(zone, options)?;
    let civil = CivilTime { nanosecond, ..fields };
    civil::check_fields(&civil).ok()?;

    // Invariant: the instant is counted in 128 bits before the offset is subtracted, and only the result is checked
    // against the time range. So fields past a range end are read when the offset brings the instant back inside,
    // and nothing wraps: |count| < 2^74 for any four-digit year, |offset| < 2^37.
    let instant = civil::local_nanos(&civil) - i128::from(offset_minutes) * i128::from(NANOS_PER_MINUTE);
    i64::try_from(instant).ok()
}

/// Reads the head `yyyy-MM-ddTHH:mm:ss` of 19 bytes into calendar fields with nanosecond 0: four year digits, two
/// digits per other field, `-` in the date, `:` in the time of day, and `T` or `t` between them, or with the short
/// forms also a space. Returns `None` when any byte breaks this layout; the field ranges are not checked here.
fn read_head(head: &[u8], options: TimeParseOptions) -> Option<CivilTime> {
    // Every separator is matched at its fixed place, so a digit field can never absorb a separator or a sign.
    let &[
        y0,
        y1,
        y2,
        y3,
        b'-',
        mo0,
        mo1,
        b'-',
        d0,
        d1,
        separator,
        h0,
        h1,
        b':',
        mi0,
        mi1,
        b':',
        s0,
        s1,
    ] = head
    else {
        return None;
    };
    if !(matches!(separator, b'T' | b't') || (options.short_forms && separator == b' ')) {
        return None;
    }
    let year = dec4(y0, y1, y2, y3)?;
    let month = dec2(mo0, mo1)?;
    let day = dec2(d0, d1)?;
    let hour = dec2(h0, h1)?;
    let minute = dec2(mi0, mi1)?;
    let second = dec2(s0, s1)?;
    Some(CivilTime {
        year,
        month,
        day,
        hour,
        minute,
        second,
        nanosecond: 0,
    })
}

/// Reads the optional fraction at the start of `tail`: `.` and 1 to 9 digits, filled with zeros on the right to
/// nanoseconds (`.5` is 500,000,000). Returns the nanoseconds and the bytes behind the fraction, or 0 and `tail`
/// unchanged when `tail` does not start with `.`; `None` for a dot without a digit or a tenth digit, which is refused
/// rather than cut.
fn read_fraction(tail: &[u8]) -> Option<(i32, &[u8])> {
    /// Powers of ten `10^0..=10^9` used to right-pad 1..=9 fraction digits to nanoseconds in one multiply.
    const POW10: [i32; 10] = [
        1,
        10,
        100,
        1_000,
        10_000,
        100_000,
        1_000_000,
        10_000_000,
        100_000_000,
        1_000_000_000,
    ];
    let Some((&b'.', after_dot)) = tail.split_first() else {
        return Some((0, tail));
    };

    // Perf: single pass over the fraction digits without a separate count loop or checked arithmetic; `count` stops
    // before 10 digits so `nanos` stays strictly below 10^9 (`< i32::MAX`).
    let mut nanos: i32 = 0;
    let mut count: usize = 0;
    for &byte in after_dot {
        if !byte.is_ascii_digit() {
            break;
        }
        if count == MAX_FRACTION_DIGITS {
            return None;
        }
        nanos = nanos * 10 + i32::from(byte - b'0');
        count += 1;
    }
    if count == 0 {
        return None;
    }
    let (_, zone) = after_dot.split_at_checked(count)?;
    // Invariant: `count` is `1..=9`, so `MAX_FRACTION_DIGITS - count` is `0..=8` and `nanos * POW10[..]` < 10^9.
    Some((nanos * POW10[MAX_FRACTION_DIGITS - count], zone))
}

/// Reads the zone that ends the text: `Z` or `z` for UTC, `+HH:mm` or `-HH:mm` with hours 00–23, minutes 00–59, and
/// the colon, or with the short forms nothing, read as UTC. Returns the offset east of UTC in minutes, −1,439 to
/// 1,439 (`-00:00` is 0); `None` for anything else, a byte behind the zone included.
fn read_zone(zone: &[u8], options: TimeParseOptions) -> Option<i32> {
    match *zone {
        [b'Z' | b'z'] => Some(0),
        [] if options.short_forms => Some(0),
        [sign @ (b'+' | b'-'), h0, h1, b':', m0, m1] => {
            let hours = dec2(h0, h1)?;
            let minutes = dec2(m0, m1)?;
            if hours > 23 || minutes > 59 {
                return None;
            }
            let offset = hours * 60 + minutes;
            Some(if sign == b'-' { -offset } else { offset })
        }
        _ => None,
    }
}

/// Reads two ASCII decimal digits into `0..=99`, or `None` if either byte is not a digit.
#[inline]
const fn dec2(a: u8, b: u8) -> Option<i32> {
    if !a.is_ascii_digit() || !b.is_ascii_digit() {
        return None;
    }
    Some((a - b'0') as i32 * 10 + (b - b'0') as i32)
}

/// Reads four ASCII decimal digits into `0..=9999`, or `None` if any byte is not a digit.
#[inline]
const fn dec4(a: u8, b: u8, c: u8, d: u8) -> Option<i32> {
    let Some(hi) = dec2(a, b) else {
        return None;
    };
    let Some(lo) = dec2(c, d) else {
        return None;
    };
    Some(hi * 100 + lo)
}

// endregion: Parser

// region: Code tests

/// Code tests of the options and the parser: the default and both constants, the length guard at both bounds, every
/// byte of the longest text broken in turn, each separator and letter, fraction widths, offset edges, the short forms
/// alone and together, the range ends after an offset, and the fixed-width digit readers.
#[cfg(test)]
mod tests {
    use super::{TimeParseOptions, dec2, dec4, parse_ascii};

    /// Fixture `time-a` of `docs/reference/fixtures.md` § Values as nanoseconds.
    const TIME_A_NANOS: i64 = 1_700_000_000_000_000_000;

    /// Nanoseconds per minute.
    const MINUTE: i64 = 60_000_000_000;

    /// The longest text: fraction and offset, `time-a` + 123,456,789 ns.
    const LONGEST: &[u8; 35] = b"2023-11-14T23:13:20.123456789+01:00";

    /// Parses `text` in RFC 3339.
    fn rfc(text: &str) -> Option<i64> {
        parse_ascii(text.as_bytes(), TimeParseOptions::RFC3339)
    }

    /// Parses `text` with the short forms.
    fn short(text: &str) -> Option<i64> {
        parse_ascii(text.as_bytes(), TimeParseOptions::SHORT_FORMS)
    }

    /// The default is RFC 3339 only; the two constants differ only in the short-form switch.
    #[test]
    fn options_default_is_rfc3339() {
        let options = (
            TimeParseOptions::default(),
            TimeParseOptions::RFC3339.short_forms,
            TimeParseOptions::SHORT_FORMS.short_forms,
        );

        assert_eq!(options, (TimeParseOptions::RFC3339, false, true));
    }

    /// 18 and 36 bytes are refused before the walk; 19 (short form) and 35 bytes are read. The 36-byte text is the
    /// longest with one more fraction digit, the 18-byte text the shortest without its last digit.
    #[test]
    fn length_bounds_19_and_35() {
        let lengths = [
            short("2023-11-14 22:13:2"),
            short("2023-11-14 22:13:20"),
            rfc("2023-11-14T23:13:20.123456789+01:00"),
            rfc("2023-11-14T23:13:20.1234567890+01:00"),
        ];

        assert_eq!(
            lengths,
            [None, Some(TIME_A_NANOS), Some(TIME_A_NANOS + 123_456_789), None]
        );
    }

    /// Each byte of the longest text replaced by `x`, and each digit replaced by its ASCII neighbours `/` and `:`, is
    /// refused: no position is skipped or read loosely.
    #[test]
    fn every_position_of_the_longest_text_is_checked() {
        assert_eq!(
            parse_ascii(LONGEST, TimeParseOptions::SHORT_FORMS),
            Some(TIME_A_NANOS + 123_456_789)
        );

        for (position, original) in LONGEST.iter().enumerate() {
            let replacements: &[u8] = if original.is_ascii_digit() { b"x/:" } else { b"x" };

            for &replacement in replacements {
                let mut text = *LONGEST;
                text[position] = replacement;

                let parsed = parse_ascii(&text, TimeParseOptions::SHORT_FORMS);

                assert_eq!(parsed, None, "{} at {position}", char::from(replacement));
            }
        }
    }

    /// Each separator replaced by another separator or a digit is refused: `-` in the date, `:` in the time of day
    /// and the offset, and the `T` between date and time.
    #[test]
    fn each_separator_is_required_at_its_place() {
        let separators = [4, 7, 10, 13, 16, 32];

        for position in separators {
            for replacement in *b"-:/. 0" {
                if LONGEST[position] == replacement || (position == 10 && replacement == b' ') {
                    continue;
                }
                let mut text = *LONGEST;
                text[position] = replacement;

                let parsed = parse_ascii(&text, TimeParseOptions::SHORT_FORMS);

                assert_eq!(parsed, None, "{} at {position}", char::from(replacement));
            }
        }
    }

    /// `T`, `t`, `Z`, and `z` read alike; a space for `T` is read only with the short forms, and other letters are
    /// refused in either place.
    #[test]
    fn letters_t_and_z_in_both_cases() {
        let read = [
            rfc("2023-11-14T22:13:20Z"),
            rfc("2023-11-14t22:13:20Z"),
            rfc("2023-11-14T22:13:20z"),
            rfc("2023-11-14t22:13:20z"),
        ];
        let refused = [
            rfc("2023-11-14 22:13:20Z"),
            short("2023-11-14_22:13:20Z"),
            short("2023-11-14U22:13:20Z"),
            short("2023-11-14T22:13:20Y"),
            short("2023-11-14T22:13:20ZZ"),
        ];

        assert_eq!(read, [Some(TIME_A_NANOS); 4]);
        assert_eq!(refused, [None; 5]);
    }

    /// No fraction, one, and nine digits are read and filled on the right; a dot without digit, ten digits, a comma,
    /// and a second dot are refused.
    #[test]
    fn fraction_widths() {
        let read = [
            rfc("2023-11-14T22:13:20Z"),
            rfc("2023-11-14T22:13:20.1Z"),
            rfc("2023-11-14T22:13:20.000000001Z"),
            rfc("2023-11-14T22:13:20.999999999Z"),
            short("2023-11-14T22:13:20.9"),
        ];
        let refused = [
            rfc("2023-11-14T22:13:20.Z"),
            rfc("2023-11-14T22:13:20.0000000000Z"),
            rfc("2023-11-14T22:13:20,1Z"),
            rfc("2023-11-14T22:13:20.1.1Z"),
            short("2023-11-14T22:13:20."),
        ];

        assert_eq!(
            read,
            [
                Some(TIME_A_NANOS),
                Some(TIME_A_NANOS + 100_000_000),
                Some(TIME_A_NANOS + 1),
                Some(TIME_A_NANOS + 999_999_999),
                Some(TIME_A_NANOS + 900_000_000),
            ]
        );
        assert_eq!(refused, [None; 5]);
    }

    /// The offsets `+00:00`, `-00:00`, `+23:59`, `-23:59`, and `+00:59` are subtracted; hour 24, minute 60, a sign
    /// other than `+` or `-`, a missing colon, a one-digit hour, a letter, and a byte behind the offset are refused.
    #[test]
    fn offset_edges() {
        let read = [
            rfc("2023-11-14T22:13:20+00:00"),
            rfc("2023-11-14T22:13:20-00:00"),
            rfc("2023-11-14T22:13:20+23:59"),
            rfc("2023-11-14T22:13:20-23:59"),
            rfc("2023-11-14T22:13:20+00:59"),
        ];
        let refused = [
            rfc("2023-11-14T22:13:20+24:00"),
            rfc("2023-11-14T22:13:20-24:00"),
            rfc("2023-11-14T22:13:20+00:60"),
            rfc("2023-11-14T22:13:20*01:00"),
            rfc("2023-11-14T22:13:20+01-00"),
            rfc("2023-11-14T22:13:20+0100"),
            rfc("2023-11-14T22:13:20+1:00"),
            rfc("2023-11-14T22:13:20+0a:00"),
            rfc("2023-11-14T22:13:20+01:0a"),
            rfc("2023-11-14T22:13:20+01:00Z"),
        ];

        assert_eq!(
            read,
            [
                Some(TIME_A_NANOS),
                Some(TIME_A_NANOS),
                Some(TIME_A_NANOS - 1_439 * MINUTE),
                Some(TIME_A_NANOS + 1_439 * MINUTE),
                Some(TIME_A_NANOS - 59 * MINUTE),
            ]
        );
        assert_eq!(refused, [None; 10]);
    }

    /// The short forms: a space alone, no zone alone, both, and both with a fraction; without the option the last
    /// three are refused, and so is a missing zone without the option.
    #[test]
    fn short_form_combinations() {
        let texts = [
            "2023-11-14 22:13:20Z",
            "2023-11-14T22:13:20",
            "2023-11-14 22:13:20",
            "2023-11-14 22:13:20.5",
        ];

        let with_option = texts.map(short);
        let without_option = texts.map(rfc);

        assert_eq!(
            with_option,
            [
                Some(TIME_A_NANOS),
                Some(TIME_A_NANOS),
                Some(TIME_A_NANOS),
                Some(TIME_A_NANOS + 500_000_000)
            ]
        );
        assert_eq!(without_option, [None; 4]);
    }

    /// The range ends after an offset: `time-max` and `time-min` written with an offset that moves the fields past
    /// the end are read, one nanosecond further is refused; `2262-04-12T00:30:00+01:00` is read.
    #[test]
    fn range_ends_after_the_offset() {
        let read = [
            rfc("2262-04-12T00:47:16.854775807+01:00"),
            rfc("1677-09-20T23:12:43.145224192-01:00"),
            rfc("2262-04-12T00:30:00+01:00"),
        ];
        let refused = [
            rfc("2262-04-12T00:47:16.854775808+01:00"),
            rfc("1677-09-20T23:12:43.145224191-01:00"),
            rfc("2262-04-11T23:47:16.854775808Z"),
        ];

        assert_eq!(
            read,
            [
                Some(i64::MAX),
                Some(i64::MIN),
                Some(i64::MAX - 17 * MINUTE - 16_854_775_807)
            ]
        );
        assert_eq!(refused, [None; 3]);
    }

    /// The years 0000 and 9999 with the widest offsets are counted in 128 bits and refused by the range, never
    /// wrapped; a field out of range is refused before the count.
    #[test]
    fn far_years_and_fields_out_of_range_are_refused() {
        let refused = [
            rfc("0000-01-01T00:00:00.000000000+23:59"),
            rfc("9999-12-31T23:59:59.999999999-23:59"),
            rfc("1970-02-30T00:00:00Z"),
            rfc("1970-01-01T00:00:60Z"),
        ];

        assert_eq!(refused, [None; 4]);
    }

    /// Fixed-width `dec2` and `dec4` read ASCII digits and refuse any non-digit in any position.
    #[test]
    fn dec2_and_dec4_read_digits_and_refuse_non_digits() {
        assert_eq!(dec2(b'0', b'0'), Some(0));
        assert_eq!(dec2(b'0', b'9'), Some(9));
        assert_eq!(dec2(b'9', b'9'), Some(99));
        assert_eq!(dec2(b'/', b'0'), None);
        assert_eq!(dec2(b'0', b':'), None);

        assert_eq!(dec4(b'0', b'0', b'0', b'0'), Some(0));
        assert_eq!(dec4(b'2', b'2', b'6', b'2'), Some(2262));
        assert_eq!(dec4(b'9', b'9', b'9', b'9'), Some(9999));
        assert_eq!(dec4(b'/', b'0', b'0', b'0'), None);
        assert_eq!(dec4(b'0', b':', b'0', b'0'), None);
        assert_eq!(dec4(b'0', b'0', b'a', b'0'), None);
        assert_eq!(dec4(b'0', b'0', b'0', 0xFF), None);
    }
}

// endregion: Code tests
