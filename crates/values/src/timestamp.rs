// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The timestamp: a signed 64-bit count of nanoseconds since 1970-01-01T00:00:00Z. Creation from each unit, the parts
//! in each unit, its binary form of 8 bytes, its integer form, checked arithmetic with signed durations, its calendar
//! fields, its text, the reading of its text, and the current time.

use crate::bytes;
use crate::civil::{self, CivilTime};
use crate::error::{CivilField, LengthError, ParseError, RangeError, ValueKind};
use crate::parse;
use crate::text;
use crate::time_parse::{self, TimeParseOptions};
use crate::time_text::{self, TimeTextOptions};
use core::fmt;
use core::str::FromStr;

// region: Units

/// Nanoseconds per microsecond.
const NANOS_PER_MICRO: i64 = 1_000;

/// Nanoseconds per millisecond.
const NANOS_PER_MILLI: i64 = 1_000_000;

/// Nanoseconds per second.
pub(crate) const NANOS_PER_SEC: i64 = 1_000_000_000;

/// Nanoseconds per minute.
pub(crate) const NANOS_PER_MINUTE: i64 = 60 * NANOS_PER_SEC;

/// Nanoseconds per hour.
pub(crate) const NANOS_PER_HOUR: i64 = 60 * NANOS_PER_MINUTE;

/// Nanoseconds per day of the calendar; UTC as the timestamp counts it has no leap second, so every day is this long.
pub(crate) const NANOS_PER_DAY: i64 = 24 * NANOS_PER_HOUR;

/// The first year with an instant in the time range (1677-09-21T00:12:43.145224192Z is [`Timestamp::MIN`]).
const FIRST_YEAR: i32 = 1677;

/// The last year with an instant in the time range (2262-04-11T23:47:16.854775807Z is [`Timestamp::MAX`]).
const LAST_YEAR: i32 = 2262;

// endregion: Units

/// An instant in UTC as a signed 64-bit count of nanoseconds since 1970-01-01T00:00:00Z, as capture files stamp frames.
///
/// The count covers 1677-09-21T00:12:43.145224192Z ([`Timestamp::MIN`]) to 2262-04-11T23:47:16.854775807Z
/// ([`Timestamp::MAX`]); every `i64` is a valid timestamp, and every call that would leave the range returns
/// [`RangeError`] instead of wrapping. Equality, order, and hash are those of the count, so an earlier instant orders
/// first, also before 1970. The default is [`Timestamp::EPOCH`].
///
/// Durations are plain `i64` counts of nanoseconds, negative when the later instant is subtracted from the earlier.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`CivilTime`] — the calendar fields of an instant, from [`Timestamp::to_civil`] and for [`Timestamp::from_civil`].
/// - `bytes::read_array` (crate-private) — takes the eight bytes of [`Timestamp::from_bytes`].
/// - [`LengthError`], [`RangeError`] — the refusals of too few bytes or a too-short text buffer and of an instant or
///   duration out of range.
/// - [`ParseError`] — the refusal of invalid text in `FromStr` or [`Timestamp::parse_with`].
/// - [`TimeTextOptions`], [`TimeParseOptions`] — the options of writing and of reading its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Timestamp(i64);

impl Timestamp {
    /// Length of the binary form in bytes.
    pub const BYTE_LEN: usize = 8;

    /// The instant 1970-01-01T00:00:00Z, count 0; also the default.
    pub const EPOCH: Self = Self(0);

    /// The earliest instant, 1677-09-21T00:12:43.145224192Z: count −9,223,372,036,854,775,808 (`i64::MIN`).
    pub const MIN: Self = Self(i64::MIN);

    /// The latest instant, 2262-04-11T23:47:16.854775807Z: count 9,223,372,036,854,775,807 (`i64::MAX`).
    pub const MAX: Self = Self(i64::MAX);

    // region: Units

    /// Creates the timestamp `nanos` nanoseconds after 1970-01-01T00:00:00Z, before it when negative. Every count is in
    /// range.
    #[inline]
    #[must_use]
    pub const fn from_nanos(nanos: i64) -> Self {
        Self(nanos)
    }

    /// Creates the timestamp `micros` microseconds after 1970-01-01T00:00:00Z, before it when negative.
    ///
    /// # Errors
    /// [`RangeError::TimeOutOfRange`] when the instant lies outside the time range: `micros` beyond
    /// ±9,223,372,036,854,775.
    #[inline]
    pub const fn from_micros(micros: i64) -> Result<Self, RangeError> {
        match micros.checked_mul(NANOS_PER_MICRO) {
            Some(nanos) => Ok(Self(nanos)),
            None => Err(RangeError::TimeOutOfRange),
        }
    }

    /// Creates the timestamp `millis` milliseconds after 1970-01-01T00:00:00Z, before it when negative.
    ///
    /// # Errors
    /// [`RangeError::TimeOutOfRange`] when the instant lies outside the time range: `millis` beyond
    /// ±9,223,372,036,854.
    #[inline]
    pub const fn from_millis(millis: i64) -> Result<Self, RangeError> {
        match millis.checked_mul(NANOS_PER_MILLI) {
            Some(nanos) => Ok(Self(nanos)),
            None => Err(RangeError::TimeOutOfRange),
        }
    }

    /// Creates the timestamp `secs` seconds after 1970-01-01T00:00:00Z, before it when negative.
    ///
    /// # Errors
    /// [`RangeError::TimeOutOfRange`] when the instant lies outside the time range: `secs` beyond ±9,223,372,036.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{RangeError, Timestamp};
    ///
    /// let time = Timestamp::from_secs(1_700_000_000)?;
    /// assert_eq!(time.as_nanos(), 1_700_000_000_000_000_000);
    ///
    /// // 9,300,000,000 s lies beyond the year 2262.
    /// assert_eq!(Timestamp::from_secs(9_300_000_000), Err(RangeError::TimeOutOfRange));
    /// # Ok::<(), RangeError>(())
    /// ```
    #[inline]
    pub const fn from_secs(secs: i64) -> Result<Self, RangeError> {
        match secs.checked_mul(NANOS_PER_SEC) {
            Some(nanos) => Ok(Self(nanos)),
            None => Err(RangeError::TimeOutOfRange),
        }
    }

    /// Creates the timestamp `secs` seconds plus `nanos` nanoseconds after 1970-01-01T00:00:00Z. `nanos` is added as
    /// given: it may be negative or exceed one second, so 1 s plus 1,500,000,000 ns is 2.5 s.
    ///
    /// # Errors
    /// [`RangeError::TimeOutOfRange`] when the sum lies outside the time range, also when `secs` alone would not.
    #[inline]
    pub const fn from_secs_nanos(secs: i64, nanos: i64) -> Result<Self, RangeError> {
        // The sum is exact in 128 bits; only the result must fit 64 bits, so 1 s + 1.5e9 ns and the edges of the range
        // work. Invariant: widening `i64` to `i128` is lossless, and |secs| * 1e9 + |nanos| < 2^94 cannot overflow.
        let total = secs as i128 * NANOS_PER_SEC as i128 + nanos as i128;
        if total < i64::MIN as i128 || total > i64::MAX as i128 {
            return Err(RangeError::TimeOutOfRange);
        }
        // Invariant: the check above keeps `total` within `i64`, so the cast keeps its value.
        Ok(Self(total as i64))
    }

    /// Returns the count of nanoseconds since 1970-01-01T00:00:00Z; negative before 1970.
    #[inline]
    #[must_use]
    pub const fn as_nanos(self) -> i64 {
        self.0
    }

    /// Returns the whole microseconds since 1970-01-01T00:00:00Z, cut toward zero: −1,500 ns gives −1 µs.
    #[inline]
    #[must_use]
    pub const fn as_micros(self) -> i64 {
        self.0 / NANOS_PER_MICRO
    }

    /// Returns the whole milliseconds since 1970-01-01T00:00:00Z, cut toward zero: −1,500,000 ns gives −1 ms.
    #[inline]
    #[must_use]
    pub const fn as_millis(self) -> i64 {
        self.0 / NANOS_PER_MILLI
    }

    /// Returns the whole seconds since 1970-01-01T00:00:00Z, cut toward zero: −1.5 s gives −1 s.
    ///
    /// # Related
    /// - [`Timestamp::subsec_nanos`] — the rest within the second; `as_secs() * 1e9 + subsec_nanos()` is the count.
    #[inline]
    #[must_use]
    pub const fn as_secs(self) -> i64 {
        // `/` cuts toward zero rather than flooring, so the parts of an instant before 1970 are zero or negative and
        // the whole seconds of −0.5 s are 0, not −1.
        self.0 / NANOS_PER_SEC
    }

    /// Returns the nanoseconds within the second, −999,999,999 to 999,999,999, with the sign of the timestamp: −1.5 s
    /// gives −500,000,000. The calendar fields of [`Timestamp::to_civil`] are never negative instead.
    ///
    /// # Related
    /// - [`Timestamp::as_secs`] — the whole seconds this part completes.
    #[inline]
    #[must_use]
    pub const fn subsec_nanos(self) -> i64 {
        self.0 % NANOS_PER_SEC
    }

    // endregion: Units

    // region: Bytes

    /// Creates the timestamp from its eight bytes: the signed count in network byte order (big endian, two's
    /// complement). Every array is a valid timestamp.
    #[inline]
    #[must_use]
    pub const fn from_array(bytes: [u8; 8]) -> Self {
        Self(i64::from_be_bytes(bytes))
    }

    /// Creates the timestamp from the first 8 bytes of `bytes`: the signed count in network byte order; the bytes
    /// behind them are ignored.
    ///
    /// `bytes` is untrusted: any length is valid input.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 8 when `bytes` holds fewer than 8 bytes.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Timestamp;
    ///
    /// // Eight FF bytes are the count −1: one nanosecond before 1970.
    /// let time = Timestamp::from_bytes(&[0xFF; 9])?;
    /// assert_eq!(time.as_nanos(), -1);
    ///
    /// // Too few bytes are refused.
    /// assert!(Timestamp::from_bytes(&[0xFF; 7]).is_err());
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, LengthError> {
        let head = bytes::read_array::<8>(bytes)?;
        Ok(Self::from_array(head))
    }

    /// Returns the eight bytes of the timestamp: the signed count in network byte order.
    #[inline]
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 8] {
        self.0.to_be_bytes()
    }

    /// Writes the eight bytes of the timestamp (the signed count in network byte order) into the first 8 bytes of
    /// `out` and returns 8, the number of bytes written. Bytes of `out` behind the first 8 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 8 when `out` is shorter than 8 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Timestamp;
    ///
    /// let mut record = [0u8; 16];
    /// let written = Timestamp::from_secs(1_700_000_000)?.write_bytes(&mut record);
    /// assert_eq!(written, Ok(8));
    /// assert_eq!(record[..8], [0x17, 0x97, 0x9C, 0xFE, 0x36, 0x2A, 0x00, 0x00]);
    ///
    /// // A buffer shorter than 8 bytes is refused and keeps its bytes.
    /// let mut short = [0u8; 7];
    /// assert!(Timestamp::EPOCH.write_bytes(&mut short).is_err());
    /// # Ok::<(), network_inspector_values::RangeError>(())
    /// ```
    #[inline]
    pub fn write_bytes(self, out: &mut [u8]) -> Result<usize, LengthError> {
        bytes::write_array(self.to_bytes(), out)
    }

    // endregion: Bytes

    // region: Integer form

    /// Returns whether this is [`Timestamp::EPOCH`], the count 0.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    // endregion: Integer form

    // region: Arithmetic

    /// Returns the timestamp `nanos` nanoseconds later, earlier when `nanos` is negative; exact to the nanosecond.
    ///
    /// # Errors
    /// [`RangeError::TimeOutOfRange`] when the result lies outside the time range; it never wraps.
    #[inline]
    pub const fn checked_add_nanos(self, nanos: i64) -> Result<Self, RangeError> {
        match self.0.checked_add(nanos) {
            Some(sum) => Ok(Self(sum)),
            None => Err(RangeError::TimeOutOfRange),
        }
    }

    /// Returns the timestamp `nanos` nanoseconds earlier, later when `nanos` is negative; exact to the nanosecond.
    ///
    /// # Errors
    /// [`RangeError::TimeOutOfRange`] when the result lies outside the time range; it never wraps.
    #[inline]
    pub const fn checked_sub_nanos(self, nanos: i64) -> Result<Self, RangeError> {
        // Subtract directly: negating i64::MIN first would overflow although −1 ns − MIN is MAX.
        match self.0.checked_sub(nanos) {
            Some(difference) => Ok(Self(difference)),
            None => Err(RangeError::TimeOutOfRange),
        }
    }

    /// Returns the signed duration in nanoseconds from `earlier` to this timestamp: positive when this one is later,
    /// negative when it is earlier, exact to the nanosecond.
    ///
    /// # Errors
    /// [`RangeError::DurationOutOfRange`] when the duration lies outside the `i64` range of nanoseconds, as
    /// [`Timestamp::MAX`] minus −1 ns does.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Timestamp;
    ///
    /// let first = Timestamp::from_secs(1_700_000_000)?;
    /// let second = first.checked_add_nanos(150)?;
    /// assert_eq!(second.checked_nanos_since(first), Ok(150));
    /// assert_eq!(first.checked_nanos_since(second), Ok(-150));
    /// # Ok::<(), network_inspector_values::RangeError>(())
    /// ```
    #[inline]
    pub const fn checked_nanos_since(self, earlier: Self) -> Result<i64, RangeError> {
        match self.0.checked_sub(earlier.0) {
            Some(difference) => Ok(difference),
            None => Err(RangeError::DurationOutOfRange),
        }
    }

    // endregion: Arithmetic

    // region: Calendar fields

    /// Returns the calendar fields of the instant in UTC and the proleptic Gregorian calendar, with its day of the
    /// week through [`CivilTime::weekday`]. Every field lies in its range, also before 1970: −1 ns is
    /// 1969-12-31 23:59:59.999999999.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{CivilTime, Timestamp, Weekday};
    ///
    /// let fields = Timestamp::from_secs(1_700_000_000)?.to_civil();
    /// let expected = CivilTime { year: 2023, month: 11, day: 14, hour: 22, minute: 13, second: 20, nanosecond: 0 };
    /// assert_eq!(fields, expected);
    /// assert_eq!(fields.weekday(), Weekday::Tuesday);
    /// # Ok::<(), network_inspector_values::RangeError>(())
    /// ```
    ///
    /// # Related
    /// - [`Timestamp::from_civil`] — the inverse; it gives this timestamp back for the fields returned here.
    #[must_use]
    pub const fn to_civil(self) -> CivilTime {
        // Perf: compute `rest` via `days * NANOS_PER_DAY` (one multiply instead of a second 64-bit division), then
        // narrow to `u32` seconds-of-day (< 86,400) so hour/minute/second avoid 64-bit signed divisions on 32-bit/WASM.
        let days = self.0.div_euclid(NANOS_PER_DAY);
        // Invariant: `self.0` and `days * NANOS_PER_DAY` differ by `0..NANOS_PER_DAY`, so the wrapping difference
        // equals the exact non-negative remainder even at `Timestamp::MIN` (where `days * NANOS_PER_DAY < i64::MIN`).
        let rest = self.0.wrapping_sub(days.wrapping_mul(NANOS_PER_DAY)) as u64;
        let secs_of_day = (rest / 1_000_000_000) as u32;
        let nanosecond = (rest % 1_000_000_000) as i32;
        let hour = secs_of_day / 3_600;
        let rem_secs = secs_of_day % 3_600;
        let minute = rem_secs / 60;
        let second = rem_secs % 60;
        let (year, month, day) = civil::civil_from_days(days);

        // Invariant: year is 1677..=2262, month 1..=12, day 1..=31, hour < 24, minute < 60, second < 60, ns < 1e9.
        CivilTime {
            year: year as i32,
            month: month as i32,
            day: day as i32,
            hour: hour as i32,
            minute: minute as i32,
            second: second as i32,
            nanosecond,
        }
    }

    /// Creates the timestamp of the calendar fields `civil` in UTC and the proleptic Gregorian calendar.
    ///
    /// `civil` is untrusted: each field is checked before any arithmetic, in the order year, month, day, hour, minute,
    /// second, nanosecond, and the first field out of range is reported. The year alone does not decide: in 1677 and
    /// 2262 the instant must also lie in the time range.
    ///
    /// # Errors
    /// - [`RangeError::CivilField`] naming the first failing field: year outside 1677–2262, month outside 1–12, day
    ///   outside 1 to the length of the month (February 29 only in a leap year), hour outside 0–23, minute or second
    ///   outside 0–59, nanosecond outside 0–999,999,999.
    /// - [`RangeError::TimeOutOfRange`] when all fields are valid but the instant lies before [`Timestamp::MIN`] or
    ///   after [`Timestamp::MAX`].
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{CivilField, CivilTime, RangeError, Timestamp};
    ///
    /// let fields = CivilTime { year: 2023, month: 11, day: 14, hour: 22, minute: 13, second: 20, nanosecond: 1 };
    /// assert_eq!(Timestamp::from_civil(fields)?.as_nanos(), 1_700_000_000_000_000_001);
    ///
    /// // 2023 is no leap year.
    /// let february_29 = CivilTime { month: 2, day: 29, ..fields };
    /// assert_eq!(Timestamp::from_civil(february_29), Err(RangeError::CivilField(CivilField::Day)));
    /// # Ok::<(), RangeError>(())
    /// ```
    ///
    /// # Related
    /// - [`Timestamp::to_civil`] — the inverse.
    /// - [`CivilField`] — names the refused field.
    pub const fn from_civil(civil: CivilTime) -> Result<Self, RangeError> {
        // Check each field in the documented order, so the error names the first field out of range: the year of the
        // time range here, month to nanosecond in `check_fields`.
        if civil.year < FIRST_YEAR || civil.year > LAST_YEAR {
            return Err(RangeError::CivilField(CivilField::Year));
        }
        if let Err(error) = civil::check_fields(&civil) {
            return Err(error);
        }

        // The count is exact in 128 bits; in 1677 and 2262 only the count decides whether the instant is in range.
        let nanos = civil::local_nanos(&civil);
        if nanos < i64::MIN as i128 || nanos > i64::MAX as i128 {
            return Err(RangeError::TimeOutOfRange);
        }
        // Invariant: the check above keeps `nanos` within `i64`, so the cast keeps its value.
        Ok(Self(nanos as i64))
    }

    // endregion: Calendar fields

    // region: Text

    /// Length of the longest text in characters, `yyyy-MM-ddTHH:mm:ss.nnnnnnnnnZ`: the text in the default options. A
    /// buffer of this length holds the text of every instant in every option.
    pub const MAX_TEXT_LEN: usize = 30;

    /// Returns the number of characters [`Timestamp::format_into`] writes in `options`: 30, or 29 without the zone
    /// mark; the same for every instant.
    #[inline]
    #[must_use]
    pub const fn text_len(self, options: TimeTextOptions) -> usize {
        time_text::text_len(options)
    }

    /// Writes the text of the instant into the front of `out` and returns that front as `&str`: the UTC calendar fields
    /// of [`Timestamp::to_civil`] as `yyyy-MM-ddTHH:mm:ss.nnnnnnnnnZ`, with nine fraction digits and a four-digit year,
    /// as in `2023-11-14T22:13:20.000000000Z`. `options` asks for a space instead of `T`, or leaves out the `Z`. The
    /// text is ASCII, so it is also the byte form; bytes of `out` behind the text stay unchanged.
    ///
    /// Before 1970 the date and time of day are those of the earlier second and the fraction counts forward from it, so
    /// −1 ns is `1969-12-31T23:59:59.999999999Z`.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` = [`Timestamp::text_len`] when `out` is shorter than the text; `out` is then left
    /// unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{TimeTextOptions, Timestamp};
    ///
    /// let time = Timestamp::from_nanos(1_700_000_000_000_000_001);
    /// let mut buffer = [0u8; Timestamp::MAX_TEXT_LEN];
    /// assert_eq!(time.format_into(&mut buffer, TimeTextOptions::new())?, "2023-11-14T22:13:20.000000001Z");
    /// let options = TimeTextOptions::new().space_separator().no_zone_mark();
    /// assert_eq!(time.format_into(&mut buffer, options)?, "2023-11-14 22:13:20.000000001");
    ///
    /// // A buffer shorter than the text is refused and keeps its bytes.
    /// let mut short = [b'#'; 29];
    /// assert!(time.format_into(&mut short, TimeTextOptions::new()).is_err());
    /// assert_eq!(short, [b'#'; 29]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    ///
    /// # Related
    /// - [`TimeTextOptions`] — the two switches of the text.
    pub fn format_into(self, out: &mut [u8], options: TimeTextOptions) -> Result<&str, LengthError> {
        // Reserve the exact length before `to_civil`, so a short buffer pays no calendar math and stays untouched.
        let needed = time_text::text_len(options);
        let front = text::take_buffer(out, needed)?;
        let _ = time_text::write_text(&self.to_civil(), options, front);
        Ok(text::ascii_str(front))
    }

    // endregion: Text

    // region: Parse

    /// Parses the text of an instant in `options`: an RFC 3339 date-time `yyyy-MM-ddTHH:mm:ss`, then optionally `.`
    /// and 1 to 9 fraction digits, then `Z` or an offset `+HH:mm` / `-HH:mm`, as in `2023-11-14T23:13:20+01:00`. The
    /// letters `T` and `Z` may be lower case; fewer than nine fraction digits are filled with zeros on the right; the
    /// offset is subtracted to give UTC. With [`TimeParseOptions::SHORT_FORMS`] a space may stand for `T`, and a text
    /// without zone is read as UTC. Space, tab, carriage return, and line feed around the text are ignored.
    ///
    /// The fields are checked as [`Timestamp::from_civil`] checks them, except the year, which may be any four digits;
    /// the instant after the offset must lie in the time range, so `2262-04-12T00:30:00+01:00` is read although its
    /// fields lie past [`Timestamp::MAX`]. Cost: the trim, then at most 35 bytes; no allocation.
    ///
    /// # Errors
    /// [`ParseError`] of [`ValueKind::Timestamp`] for any other text: a field of another width, another separator,
    /// a tenth fraction digit, a comma, a missing zone without the short forms, a field out of range, a second of 60,
    /// or an instant outside the time range; it quotes `text` as given.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{TimeParseOptions, Timestamp};
    ///
    /// let time = Timestamp::parse_with("2023-11-14T23:13:20+01:00", TimeParseOptions::RFC3339)?;
    /// assert_eq!(time.to_string(), "2023-11-14T22:13:20.000000000Z");
    ///
    /// let short = Timestamp::parse_with("2023-11-14 22:13:20.5", TimeParseOptions::SHORT_FORMS)?;
    /// assert_eq!(short.to_string(), "2023-11-14T22:13:20.500000000Z");
    ///
    /// // The short form needs its option.
    /// let refusal = Timestamp::parse_with("2023-11-14 22:13:20.5", TimeParseOptions::RFC3339).unwrap_err();
    /// assert_eq!(refusal.to_string(), "input '2023-11-14 22:13:20.5' is not a valid timestamp");
    /// # Ok::<(), network_inspector_values::ParseError>(())
    /// ```
    ///
    /// # Related
    /// - [`TimeParseOptions`] — the two reading options.
    /// - [`Timestamp::format_into`] — writes texts this reads back in every [`TimeTextOptions`] (the forms with a space
    ///   or without `Z` with the short forms).
    pub fn parse_with(text: &str, options: TimeParseOptions) -> Result<Self, ParseError> {
        // The refusal quotes the untrimmed text, so the caller sees what was given; it is built only on refusal.
        time_parse::parse_ascii(parse::trim_bytes(text), options)
            .map(Self)
            .ok_or_else(|| ParseError::new(ValueKind::Timestamp, text))
    }

    // endregion: Parse

    // region: Clock

    /// Returns the current instant in UTC from the system clock, at the clock's resolution.
    ///
    /// Each call reads the clock anew and keeps no state, so any thread may call it at any time. A clock set before
    /// 1970 gives a negative count; a clock beyond the time range gives [`Timestamp::MIN`] or [`Timestamp::MAX`].
    /// The clock is the operating system's; on WebAssembly with WASI it is the clock the host grants.
    ///
    /// Available with the feature `std` on every target with a clock: not on `wasm32-unknown-unknown`, which has none.
    ///
    /// # Related
    /// - Sync: `README.md` § Usage and `docs/decisions/no-std-core.md` state the same feature and target condition.
    #[cfg(all(feature = "std", not(all(target_family = "wasm", target_os = "unknown"))))]
    #[must_use]
    pub fn now() -> Self {
        // Reads the system clock (UTC). A clock before 1970 gives a negative count. A clock beyond the time range
        // saturates at MIN or MAX instead of wrapping or panicking; the range ends in 2262.
        let nanos: i128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(after) => i128::try_from(after.as_nanos()).unwrap_or(i128::MAX),
            Err(before) => -i128::try_from(before.duration().as_nanos()).unwrap_or(i128::MAX),
        };
        // Invariant: `clamp` keeps the count within `i64`, so the cast keeps its value.
        Self(nanos.clamp(i64::MIN as i128, i64::MAX as i128) as i64)
    }

    // endregion: Clock
}

// region: Conversions

/// Same as [`Timestamp::from_nanos`].
impl From<i64> for Timestamp {
    #[inline]
    fn from(nanos: i64) -> Self {
        Self::from_nanos(nanos)
    }
}

/// Same as [`Timestamp::as_nanos`].
impl From<Timestamp> for i64 {
    #[inline]
    fn from(time: Timestamp) -> Self {
        time.as_nanos()
    }
}

/// Same as [`Timestamp::from_array`].
impl From<[u8; 8]> for Timestamp {
    #[inline]
    fn from(bytes: [u8; 8]) -> Self {
        Self::from_array(bytes)
    }
}

/// Same as [`Timestamp::to_bytes`].
impl From<Timestamp> for [u8; 8] {
    #[inline]
    fn from(time: Timestamp) -> Self {
        time.to_bytes()
    }
}

// endregion: Conversions

// region: Formatting

/// Writes the text in the default options, as in `2023-11-14T22:13:20.000000000Z`; width, fill, and alignment pad it.
///
/// Refuses precision, `+`, `-`, `#`, and `0` with [`fmt::Error`] before writing: they would change the characters.
/// The timestamp has no hex form, so `{:x}` and `{:X}` do not build; the other options need
/// [`Timestamp::format_into`].
impl fmt::Display for Timestamp {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        text::check_flags(formatter)?;
        // A stack buffer of MAX_TEXT_LEN always holds the text; the unreachable refusal maps to `fmt::Error`, not to a
        // panic.
        let mut stack = [0u8; Self::MAX_TEXT_LEN];
        let Ok(text) = self.format_into(&mut stack, TimeTextOptions::new()) else {
            return Err(fmt::Error);
        };
        formatter.pad(text)
    }
}

// endregion: Formatting

// region: Parse

/// Parses an RFC 3339 date-time, as in `2023-11-14T22:13:20.5Z` or `2023-11-14T23:13:20+01:00`: the same as
/// [`Timestamp::parse_with`] in [`TimeParseOptions::RFC3339`], so a space for `T` and a missing zone are refused.
///
/// # Errors
/// [`ParseError`] of [`ValueKind::Timestamp`] for any other text; it quotes `text` as given.
///
/// # Examples
/// ```
/// use network_inspector_values::Timestamp;
///
/// let time: Timestamp = "2023-11-14t22:13:20.000000001z".parse()?;
/// assert_eq!(time.as_nanos(), 1_700_000_000_000_000_001);
///
/// let refusal = "2023-11-14T22:13:20".parse::<Timestamp>().unwrap_err();
/// assert_eq!(refusal.to_string(), "input '2023-11-14T22:13:20' is not a valid timestamp");
/// # Ok::<(), network_inspector_values::ParseError>(())
/// ```
impl FromStr for Timestamp {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse_with(text, TimeParseOptions::RFC3339)
    }
}

// endregion: Parse

// region: Code tests

/// Code tests of what no card covers fully: constants and zero, seconds plus nanoseconds at both ends, the parts at the
/// range ends, a write into a longer buffer, arithmetic past the far end, day boundaries and the range ends in calendar
/// fields, each check of `from_civil` and their order, the standard conversions, the text length and the text in
/// buffers of each size, `Display` with its flag rules, and the trim, the quote, and `FromStr` of the reading.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::Timestamp;
    use crate::civil::{CivilTime, Weekday};
    use crate::error::{CivilField, RangeError, ValueKind};
    use crate::time_parse::TimeParseOptions;
    use crate::time_text::TimeTextOptions;
    use core::fmt::{self, Write};
    use std::format;
    use std::string::{String, ToString};

    /// Fixture `time-a` of `docs/reference/fixtures.md` § Values as nanoseconds.
    const TIME_A_NANOS: i64 = 1_700_000_000_000_000_000;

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

    /// The constant length equals the length of the array the timestamp writes.
    #[test]
    fn byte_len_equals_binary_form_length() {
        let lengths = (Timestamp::BYTE_LEN, Timestamp::EPOCH.to_bytes().len());

        assert_eq!(lengths, (8, 8));
    }

    /// The constants hold 0, `i64::MIN`, and `i64::MAX`; the epoch is the default and the only zero.
    #[test]
    fn constants_and_zero() {
        let counts = (
            Timestamp::EPOCH.as_nanos(),
            Timestamp::MIN.as_nanos(),
            Timestamp::MAX.as_nanos(),
        );
        let zero = [
            Timestamp::EPOCH.is_zero(),
            Timestamp::default().is_zero(),
            Timestamp::from_nanos(1).is_zero(),
            Timestamp::from_nanos(-1).is_zero(),
            Timestamp::MIN.is_zero(),
            Timestamp::MAX.is_zero(),
        ];

        assert_eq!(counts, (0, i64::MIN, i64::MAX));
        assert_eq!(zero, [true, true, false, false, false, false]);
    }

    /// Nanoseconds are added as given, also negative or beyond one second, and the sum may reach both ends exactly; a
    /// seconds count outside the range is accepted when the nanoseconds bring the sum back inside.
    #[test]
    fn from_secs_nanos_adds_nanos_as_given_up_to_both_ends() {
        let created = [
            Timestamp::from_secs_nanos(1, 1_500_000_000),
            Timestamp::from_secs_nanos(1, -500_000_000),
            Timestamp::from_secs_nanos(0, 3_000_000_000),
            Timestamp::from_secs_nanos(9_223_372_036, 854_775_807),
            Timestamp::from_secs_nanos(-9_223_372_036, -854_775_808),
            Timestamp::from_secs_nanos(9_223_372_037, i64::MIN),
        ];

        assert_eq!(
            created,
            [
                Ok(Timestamp::from_nanos(2_500_000_000)),
                Ok(Timestamp::from_nanos(500_000_000)),
                Ok(Timestamp::from_nanos(3_000_000_000)),
                Ok(Timestamp::MAX),
                Ok(Timestamp::MIN),
                Ok(Timestamp::from_nanos(145_224_192)),
            ]
        );
    }

    /// One nanosecond past either end is refused, and so are the extreme operands, whose product needs 128 bits.
    #[test]
    fn from_secs_nanos_past_either_end_is_refused() {
        let refused = [
            Timestamp::from_secs_nanos(9_223_372_036, 854_775_808),
            Timestamp::from_secs_nanos(-9_223_372_036, -854_775_809),
            Timestamp::from_secs_nanos(i64::MAX, i64::MAX),
            Timestamp::from_secs_nanos(i64::MIN, i64::MIN),
        ];

        assert_eq!(refused, [Err(RangeError::TimeOutOfRange); 4]);
    }

    /// The parts of both range ends are cut toward zero and recompose the count.
    #[test]
    fn parts_at_the_range_ends() {
        let min = Timestamp::MIN;
        let max = Timestamp::MAX;

        let min_parts = (min.as_secs(), min.subsec_nanos(), min.as_millis(), min.as_micros());
        let max_parts = (max.as_secs(), max.subsec_nanos(), max.as_millis(), max.as_micros());

        assert_eq!(
            min_parts,
            (-9_223_372_036, -854_775_808, -9_223_372_036_854, -9_223_372_036_854_775)
        );
        assert_eq!(
            max_parts,
            (9_223_372_036, 854_775_807, 9_223_372_036_854, 9_223_372_036_854_775)
        );
        assert_eq!(min.as_secs() * 1_000_000_000 + min.subsec_nanos(), i64::MIN);
    }

    /// The sign bit is the first bit of the first byte: MIN is 80 00 … 00, MAX is 7F FF … FF.
    #[test]
    fn from_array_reads_twos_complement_big_endian() {
        let mut max_bytes = [0xFF; 8];
        max_bytes[0] = 0x7F;
        let mut min_bytes = [0x00; 8];
        min_bytes[0] = 0x80;

        let created = (Timestamp::from_array(max_bytes), Timestamp::from_array(min_bytes));

        assert_eq!(created, (Timestamp::MAX, Timestamp::MIN));
        assert_eq!(
            (Timestamp::MAX.to_bytes(), Timestamp::MIN.to_bytes()),
            (max_bytes, min_bytes)
        );
    }

    /// A longer buffer gets the eight bytes in front; the bytes behind them stay unchanged.
    #[test]
    fn write_bytes_longer_buffer_writes_front_only() {
        let mut out = [0xAA; 10];

        let written = Timestamp::from_nanos(-1).write_bytes(&mut out);

        assert_eq!(
            (written, out),
            (Ok(8), [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xAA, 0xAA])
        );
    }

    /// Adding a negative count below MIN and subtracting a negative count above MAX are refused; within the range a
    /// negative count moves the other way.
    #[test]
    fn arithmetic_with_negative_counts() {
        let results = [
            Timestamp::MIN.checked_add_nanos(-1),
            Timestamp::EPOCH.checked_sub_nanos(i64::MIN),
            Timestamp::EPOCH.checked_add_nanos(-5),
            Timestamp::EPOCH.checked_sub_nanos(-5),
        ];

        assert_eq!(
            results,
            [
                Err(RangeError::TimeOutOfRange),
                Err(RangeError::TimeOutOfRange),
                Ok(Timestamp::from_nanos(-5)),
                Ok(Timestamp::from_nanos(5)),
            ]
        );
    }

    /// The last nanosecond of a day and the first of the next fall on two dates; a whole day before 1970 starts at
    /// midnight of 1969-12-31.
    #[test]
    fn to_civil_day_boundaries() {
        let day = 86_400_000_000_000;

        let fields = [
            Timestamp::from_nanos(day - 1).to_civil(),
            Timestamp::from_nanos(day).to_civil(),
            Timestamp::from_nanos(-day).to_civil(),
            Timestamp::from_nanos(-day - 1).to_civil(),
        ];

        assert_eq!(
            fields,
            [
                civil(1970, 1, 1, 23, 59, 59, 999_999_999),
                civil(1970, 1, 2, 0, 0, 0, 0),
                civil(1969, 12, 31, 0, 0, 0, 0),
                civil(1969, 12, 30, 23, 59, 59, 999_999_999),
            ]
        );
    }

    /// The fields of `Timestamp::MIN` and `Timestamp::MAX` are the range ends, a Tuesday and a Friday, and create the
    /// two ends again.
    #[test]
    fn to_civil_of_min_and_max() {
        let min = Timestamp::MIN.to_civil();
        let max = Timestamp::MAX.to_civil();

        assert_eq!(
            (min, min.weekday()),
            (civil(1677, 9, 21, 0, 12, 43, 145_224_192), Weekday::Tuesday)
        );
        assert_eq!(
            (max, max.weekday()),
            (civil(2262, 4, 11, 23, 47, 16, 854_775_807), Weekday::Friday)
        );
        assert_eq!(
            (Timestamp::from_civil(min), Timestamp::from_civil(max)),
            (Ok(Timestamp::MIN), Ok(Timestamp::MAX))
        );
    }

    /// Each field check refuses a value outside its range and accepts its last valid value; the year check refuses
    /// 1676 and 2263 and accepts instants of 1677 and 2262 inside the range; February 29 follows the century rule.
    #[test]
    fn from_civil_checks_each_field_range() {
        let field = |field| Err(RangeError::CivilField(field));
        let cases = [
            (
                "1676",
                civil(1676, 12, 31, 23, 59, 59, 999_999_999),
                field(CivilField::Year),
            ),
            ("2263", civil(2263, 1, 1, 0, 0, 0, 0), field(CivilField::Year)),
            (
                "1677-12-31",
                civil(1677, 12, 31, 0, 0, 0, 0),
                Timestamp::from_secs(-9_214_646_400),
            ),
            (
                "2262-01-01",
                civil(2262, 1, 1, 0, 0, 0, 0),
                Timestamp::from_secs(9_214_646_400),
            ),
            ("April 31", civil(2023, 4, 31, 0, 0, 0, 0), field(CivilField::Day)),
            ("1900-02-29", civil(1900, 2, 29, 0, 0, 0, 0), field(CivilField::Day)),
            (
                "2000-02-29",
                civil(2000, 2, 29, 0, 0, 0, 0),
                Timestamp::from_secs(951_782_400),
            ),
            ("hour -1", civil(2023, 11, 14, -1, 0, 0, 0), field(CivilField::Hour)),
            ("minute -1", civil(2023, 11, 14, 0, -1, 0, 0), field(CivilField::Minute)),
            ("second -1", civil(2023, 11, 14, 0, 0, -1, 0), field(CivilField::Second)),
            (
                "last nanosecond of 2023-11-14",
                civil(2023, 11, 14, 23, 59, 59, 999_999_999),
                Ok(Timestamp::from_nanos(TIME_A_NANOS + 6_399_999_999_999)),
            ),
        ];

        for (name, fields, expected) in cases {
            let created = Timestamp::from_civil(fields);

            assert_eq!(created, expected, "{name}");
        }
    }

    /// With every field out of range the year is reported; each field fixed in turn moves the report to the next one,
    /// and with all fixed the fields are `time-a`.
    #[test]
    fn from_civil_reports_the_first_failing_field_in_order() {
        let mut fields = civil(1600, 13, 32, 24, 60, 60, 1_000_000_000);
        let mut reported = [None; 7];

        for slot in &mut reported {
            if let Err(RangeError::CivilField(failed)) = Timestamp::from_civil(fields) {
                *slot = Some(failed);
                match failed {
                    CivilField::Year => fields.year = 2023,
                    CivilField::Month => fields.month = 11,
                    CivilField::Day => fields.day = 14,
                    CivilField::Hour => fields.hour = 22,
                    CivilField::Minute => fields.minute = 13,
                    CivilField::Second => fields.second = 20,
                    CivilField::Nanosecond => fields.nanosecond = 0,
                }
            }
        }

        assert_eq!(
            reported,
            [
                Some(CivilField::Year),
                Some(CivilField::Month),
                Some(CivilField::Day),
                Some(CivilField::Hour),
                Some(CivilField::Minute),
                Some(CivilField::Second),
                Some(CivilField::Nanosecond),
            ]
        );
        assert_eq!(Timestamp::from_civil(fields), Ok(Timestamp::from_nanos(TIME_A_NANOS)));
    }

    /// The standard conversions give the same results as the inherent calls.
    #[test]
    fn conversions_match_inherent_calls() {
        let bytes_a = [0x17, 0x97, 0x9C, 0xFE, 0x36, 0x2A, 0x00, 0x00];
        let time = Timestamp::from(TIME_A_NANOS);

        let nanos: i64 = time.into();
        let bytes: [u8; 8] = time.into();
        let from_bytes = Timestamp::from(bytes_a);

        assert_eq!((nanos, bytes, from_bytes), (TIME_A_NANOS, bytes_a, time));
    }

    /// The length asked up front is 30 or 29 for every instant, the range ends included, and equals the count written.
    #[test]
    fn text_len_equals_written_count_at_range_ends() {
        for time in [Timestamp::MIN, Timestamp::EPOCH, Timestamp::MAX] {
            for options in [TimeTextOptions::new(), TimeTextOptions::new().no_zone_mark()] {
                let mut out = [0u8; Timestamp::MAX_TEXT_LEN];

                let written = time.format_into(&mut out, options).map(str::len);

                assert_eq!(written, Ok(time.text_len(options)), "{time:?} {options:?}");
            }
        }
        assert_eq!(
            (
                Timestamp::EPOCH.text_len(TimeTextOptions::new()),
                Timestamp::EPOCH.text_len(TimeTextOptions::new().space_separator().no_zone_mark()),
            ),
            (Timestamp::MAX_TEXT_LEN, 29)
        );
    }

    /// A buffer longer than the text gets the text in front; the bytes behind it stay unchanged.
    #[test]
    fn format_into_longer_buffer_writes_front_only() {
        let mut out = [b'#'; 32];

        let length = Timestamp::EPOCH
            .format_into(&mut out, TimeTextOptions::new())
            .map(str::len);

        assert_eq!((length, &out), (Ok(30), b"1970-01-01T00:00:00.000000000Z##"));
    }

    /// A buffer one byte short of each length, and an empty one, are refused with the text length and the buffer
    /// length, and stay unchanged.
    #[test]
    fn format_into_short_buffer_is_refused_and_writes_nothing() {
        let mut short = [b'#'; 29];
        let mut short_no_zone = [b'#'; 28];

        let refused = [
            Timestamp::EPOCH
                .format_into(&mut short, TimeTextOptions::new())
                .map(str::len),
            Timestamp::EPOCH
                .format_into(&mut short_no_zone, TimeTextOptions::new().no_zone_mark())
                .map(str::len),
            Timestamp::EPOCH
                .format_into(&mut [], TimeTextOptions::new())
                .map(str::len),
        ]
        .map(|result| result.map_err(|error| (error.needed(), error.available())));

        assert_eq!(refused, [Err((30, 29)), Err((29, 28)), Err((30, 0))]);
        assert_eq!((short, short_no_zone), ([b'#'; 29], [b'#'; 28]));
    }

    /// `{}` writes the text in the default options, and width, fill, and alignment pad it.
    #[test]
    fn display_writes_default_text_and_pads_by_width() {
        let time = Timestamp::from_nanos(TIME_A_NANOS);

        let texts = (format!("{time}"), format!("{time:>32}"), format!("{time:*<31}"));

        assert_eq!(
            texts,
            (
                String::from("2023-11-14T22:13:20.000000000Z"),
                String::from("  2023-11-14T22:13:20.000000000Z"),
                String::from("2023-11-14T22:13:20.000000000Z*")
            )
        );
    }

    /// A flag that would change the characters is refused, and nothing is written.
    #[test]
    fn display_refuses_character_flags() {
        let time = Timestamp::from_nanos(TIME_A_NANOS);
        let mut out = String::new();

        let refused = [
            write!(out, "{time:.3}"),
            write!(out, "{time:#}"),
            write!(out, "{time:+}"),
            write!(out, "{time:-}"),
            write!(out, "{time:040}"),
        ];

        assert_eq!(refused, [Err(fmt::Error); 5]);
        assert_eq!(out, "");
    }

    /// The four whitespace characters around the text are removed before reading, in both options.
    #[test]
    fn parse_with_trims_the_four_whitespace_characters() {
        let parsed = [
            Timestamp::parse_with(" \t2023-11-14T22:13:20Z\r\n", TimeParseOptions::RFC3339),
            Timestamp::parse_with("\n2023-11-14 22:13:20 ", TimeParseOptions::SHORT_FORMS),
        ];

        assert_eq!(parsed, [Ok(Timestamp::from_nanos(TIME_A_NANOS)); 2]);
    }

    /// A refusal names the timestamp and quotes the text as given, before the trim, with the tab replaced.
    #[test]
    fn parse_with_refusal_quotes_the_untrimmed_text() {
        let refusal = Timestamp::parse_with("\t2023-11-14 22:13:20 ", TimeParseOptions::RFC3339);

        let facts = refusal.map_err(|error| (error.kind(), error.to_string()));

        assert_eq!(
            facts,
            Err((
                ValueKind::Timestamp,
                String::from("input '\u{FFFD}2023-11-14 22:13:20 ' is not a valid timestamp")
            ))
        );
    }

    /// `FromStr` reads as `parse_with` in RFC 3339: the same value for a date-time, the same refusal for a short form.
    #[test]
    fn from_str_equals_parse_with_rfc3339() {
        let texts = ["2023-11-14T23:13:20.5+01:00", "2023-11-14 22:13:20"];

        let pairs = texts.map(|text| {
            (
                text.parse::<Timestamp>(),
                Timestamp::parse_with(text, TimeParseOptions::RFC3339),
            )
        });

        assert_eq!(pairs[0].0, Ok(Timestamp::from_nanos(TIME_A_NANOS + 500_000_000)));
        assert_eq!(pairs[0].0, pairs[0].1);
        assert_eq!(pairs[1].0.map_err(|error| error.kind()), Err(ValueKind::Timestamp));
        assert_eq!(pairs[1].0, pairs[1].1);
    }
}

// endregion: Code tests
