// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The text of a timestamp: its two options ([`TimeTextOptions`]) and the writer of the form
//! `yyyy-MM-ddTHH:mm:ss.nnnnnnnnnZ` from the calendar fields, with every number in a fixed count of decimal digits.
//!
//! Reference: `docs/reference/values.md` § Timestamp text.

use crate::civil::CivilTime;
use crate::text;
use crate::timestamp::Timestamp;

/// The two switches of a timestamp text, both off by default: a space instead of the `T` between date and time, and
/// no closing zone mark `Z`.
///
/// The only text options of [`Timestamp`]; the letter case of the hex types does not apply, so passing a
/// [`crate::HexCase`] does not build. The caller passes the options to each call; nothing remembers them, so a call
/// with [`TimeTextOptions::new`] writes `T` and `Z` again. The switches are independent: each changes one character
/// and leaves the rest of the text as it is.
///
/// # Examples
/// ```
/// use network_inspector_values::{TimeTextOptions, Timestamp};
///
/// let time = Timestamp::from_secs(1_700_000_000)?;
/// let mut buffer = [0u8; Timestamp::MAX_TEXT_LEN];
/// let options = TimeTextOptions::new().space_separator().no_zone_mark();
/// assert_eq!(time.format_into(&mut buffer, options)?, "2023-11-14 22:13:20.000000000");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`Timestamp::format_into`], [`Timestamp::text_len`] — the calls that take the options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TimeTextOptions {
    /// Writes a space instead of `T` between the date and the time of day.
    space_separator: bool,
    /// Leaves out the closing `Z`, so the text is one character shorter.
    no_zone_mark: bool,
}

impl TimeTextOptions {
    /// Returns the default options, the same as [`TimeTextOptions::default`]: `T` between date and time, and the
    /// closing `Z`.
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            space_separator: false,
            no_zone_mark: false,
        }
    }

    /// Returns these options with a space instead of `T` between the date and the time of day; the zone mark switch
    /// stays as it is.
    #[inline]
    #[must_use]
    pub const fn space_separator(self) -> Self {
        Self {
            space_separator: true,
            ..self
        }
    }

    /// Returns these options without the closing `Z`; the separator switch stays as it is. The text is then 29
    /// characters long instead of 30.
    #[inline]
    #[must_use]
    pub const fn no_zone_mark(self) -> Self {
        Self {
            no_zone_mark: true,
            ..self
        }
    }
}

// region: Writer

/// Returns the number of characters of the timestamp text in `options`: 30, or 29 without the zone mark. The same for
/// every instant, because every number has a fixed count of digits.
///
/// # Related
/// - [`write_text`] — writes exactly this many characters; both must agree, or `text_len` and `format_into` differ.
#[inline]
pub(crate) const fn text_len(options: TimeTextOptions) -> usize {
    if options.no_zone_mark {
        Timestamp::MAX_TEXT_LEN - 1
    } else {
        Timestamp::MAX_TEXT_LEN
    }
}

/// Writes the text of the calendar fields `civil` in `options` directly into the front of `out` and returns the number
/// of characters written, [`text_len`] of `options`: `yyyy-MM-dd`, `T` or a space, `HH:mm:ss`, `.`, nine fraction
/// digits, then `Z` unless left out.
///
/// Omitted validation: the caller passes a buffer of at least [`text_len`] bytes and fields from
/// [`Timestamp::to_civil`], each non-negative and within its digit width (year 1677 to 2262). Shorter buffers write
/// nothing instead of panicking; no caller reaches that case.
///
/// # Related
/// - [`text_len`] — the length this writer returns.
pub(crate) fn write_text(civil: &CivilTime, options: TimeTextOptions, out: &mut [u8]) -> usize {
    // Perf: format all two-digit fields and the 9-digit fraction via `text::dec2` in 5 constant u32 divisions (no
    // per-digit `/ 10` loop) and store the 29-byte body in one direct write without a template copy.
    let year = civil.year.unsigned_abs();
    let y_hi = text::dec2((year / 100) as usize);
    let y_lo = text::dec2((year % 100) as usize);
    let mo = text::dec2(civil.month.unsigned_abs() as usize);
    let dy = text::dec2(civil.day.unsigned_abs() as usize);
    let sep = if options.space_separator { b' ' } else { b'T' };
    let hr = text::dec2(civil.hour.unsigned_abs() as usize);
    let mi = text::dec2(civil.minute.unsigned_abs() as usize);
    let sc = text::dec2(civil.second.unsigned_abs() as usize);

    let ns = civil.nanosecond.unsigned_abs();
    let n0 = text::dec2((ns / 10_000_000) as usize);
    let r1 = ns % 10_000_000;
    let n1 = text::dec2((r1 / 100_000) as usize);
    let r2 = r1 % 100_000;
    let n2 = text::dec2((r2 / 1_000) as usize);
    let r3 = r2 % 1_000;
    let n3 = text::dec2((r3 / 10) as usize);
    let n4 = b'0' + (r3 % 10) as u8;

    if let Some(body) = out.first_chunk_mut::<29>() {
        *body = [
            y_hi[0], y_hi[1], y_lo[0], y_lo[1], b'-', mo[0], mo[1], b'-', dy[0], dy[1], sep, hr[0], hr[1], b':', mi[0],
            mi[1], b':', sc[0], sc[1], b'.', n0[0], n0[1], n1[0], n1[1], n2[0], n2[1], n3[0], n3[1], n4,
        ];
    }
    if !options.no_zone_mark {
        if let Some(zone) = out.get_mut(29) {
            *zone = b'Z';
        }
    }
    text_len(options)
}

// endregion: Writer

// region: Code tests

/// Code tests of the options and the writer: the default and each switch alone and together, every fraction digit
/// position, exact 29-byte and 30-byte buffers, both options of the writer, and the years at both ends of the range.
#[cfg(test)]
mod tests {
    use super::{TimeTextOptions, text_len, write_text};
    use crate::civil::CivilTime;
    use crate::timestamp::Timestamp;

    /// Builds calendar fields in reading order: date, then time of day, then nanoseconds.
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

    /// Writes `civil` in `options` into a buffer filled with `#` and returns the whole buffer and the length written.
    fn written(civil: &CivilTime, options: TimeTextOptions) -> ([u8; Timestamp::MAX_TEXT_LEN], usize) {
        let mut text = [b'#'; Timestamp::MAX_TEXT_LEN];
        let length = write_text(civil, options, &mut text);
        (text, length)
    }

    /// The default options have both switches off and equal [`TimeTextOptions::new`].
    #[test]
    fn options_default_equals_new_with_both_switches_off() {
        let options = TimeTextOptions::default();

        assert_eq!(options, TimeTextOptions::new());
        assert_eq!((options.space_separator, options.no_zone_mark), (false, false));
    }

    /// Each switch sets only its own field; both together set both in either order, and setting one twice keeps it.
    #[test]
    fn options_each_switch_sets_only_its_field() {
        let space = TimeTextOptions::new().space_separator();
        let no_zone = TimeTextOptions::new().no_zone_mark();
        let both = TimeTextOptions::new().space_separator().no_zone_mark();
        let both_reversed = TimeTextOptions::new().no_zone_mark().space_separator();
        let twice = TimeTextOptions::new().space_separator().space_separator();

        assert_eq!((space.space_separator, space.no_zone_mark), (true, false));
        assert_eq!((no_zone.space_separator, no_zone.no_zone_mark), (false, true));
        assert_eq!((both.space_separator, both.no_zone_mark), (true, true));
        assert_eq!(both_reversed, both);
        assert_eq!(twice, space);
    }

    /// The length is 30 with the zone mark and 29 without it; the separator does not change it.
    #[test]
    fn text_len_depends_only_on_zone_mark() {
        let lengths = [
            text_len(TimeTextOptions::new()),
            text_len(TimeTextOptions::new().space_separator()),
            text_len(TimeTextOptions::new().no_zone_mark()),
            text_len(TimeTextOptions::new().space_separator().no_zone_mark()),
        ];

        assert_eq!(lengths, [30, 30, 29, 29]);
    }

    /// Every nanosecond digit position 10^0 through 10^8 and the maximum 999,999,999 land at the right offset.
    #[test]
    fn write_text_every_nanosecond_digit_position() {
        let cases = [
            (0, "1970-01-01T00:00:00.000000000Z"),
            (1, "1970-01-01T00:00:00.000000001Z"),
            (12, "1970-01-01T00:00:00.000000012Z"),
            (123, "1970-01-01T00:00:00.000000123Z"),
            (1_234, "1970-01-01T00:00:00.000001234Z"),
            (12_345, "1970-01-01T00:00:00.000012345Z"),
            (123_456, "1970-01-01T00:00:00.000123456Z"),
            (1_234_567, "1970-01-01T00:00:00.001234567Z"),
            (12_345_678, "1970-01-01T00:00:00.012345678Z"),
            (123_456_789, "1970-01-01T00:00:00.123456789Z"),
            (999_999_999, "1970-01-01T00:00:00.999999999Z"),
        ];

        for (ns, want) in cases {
            let (text, length) = written(&civil(1970, 1, 1, 0, 0, 0, ns), TimeTextOptions::new());
            assert_eq!(text.get(..length), Some(want.as_bytes()), "ns {ns}");
        }
    }

    /// Writing without the zone mark into an exact 29-byte buffer leaves no out-of-bounds write and writes all 29
    /// bytes.
    #[test]
    fn write_text_no_zone_into_exact_29_byte_buffer() {
        let mut exact = [b'#'; 29];

        let length = write_text(
            &civil(2023, 11, 14, 22, 13, 20, 123_456_789),
            TimeTextOptions::new().no_zone_mark(),
            &mut exact,
        );

        assert_eq!((&exact, length), (b"2023-11-14T22:13:20.123456789", 29));
    }

    /// The fields of `time-a` in each of the four option combinations: only the separator and the length change.
    #[test]
    fn write_text_each_option_combination() {
        let fields = civil(2023, 11, 14, 22, 13, 20, 0);
        let cases = [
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
        ];

        for (options, want) in cases {
            let (text, length) = written(&fields, options);

            assert_eq!(text.get(..length), Some(want.as_bytes()), "{options:?}");
        }
    }

    /// The first and the last year of the time range, with every other field at its smallest and its largest value,
    /// keep four year digits and two or nine digits per other field.
    #[test]
    fn write_text_years_at_both_range_ends() {
        let first = civil(1677, 1, 1, 0, 0, 0, 0);
        let last = civil(2262, 12, 31, 23, 59, 59, 999_999_999);

        let texts = (
            written(&first, TimeTextOptions::new()),
            written(&last, TimeTextOptions::new()),
        );

        assert_eq!(texts.0, (*b"1677-01-01T00:00:00.000000000Z", 30));
        assert_eq!(texts.1, (*b"2262-12-31T23:59:59.999999999Z", 30));
    }

    /// The writer overwrites every byte of a reused buffer, so no character of an earlier text stays in the front.
    #[test]
    fn write_text_overwrites_earlier_text() {
        let mut text = [b'9'; Timestamp::MAX_TEXT_LEN];

        let length = write_text(&civil(1970, 1, 1, 0, 0, 0, 1), TimeTextOptions::new(), &mut text);

        assert_eq!((&text, length), (b"1970-01-01T00:00:00.000000001Z", 30));
    }
}

// endregion: Code tests
