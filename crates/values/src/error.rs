// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Errors of the value types: a byte sequence or buffer that is too short ([`LengthError`]), an integer, instant,
//! duration, or calendar field outside the range of its value type ([`RangeError`], [`CivilField`]), and a text that
//! is no valid value ([`ParseError`], [`ValueKind`]).
//!
//! Every error is plain `Copy` data without heap memory, so a refusal costs no allocation and the errors work without
//! `std`. Their `Display` texts are lower case without a trailing period. They contain only numbers and fixed words,
//! except the refusal of a text, which quotes at most 32 characters of the input with every character replaced that
//! could break or reorder a log line.

use core::fmt::{self, Write};

// region: Length

/// A byte sequence or a caller buffer is shorter than the value needs. Nothing was read or written.
///
/// Returned by the calls that read a value from bytes (`from_bytes`), write its binary form into a buffer
/// (`write_bytes`), or format its text into a buffer (`format_into`). The error carries both lengths, so the caller
/// can grow its buffer or report how many bytes were missing.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`RangeError`] — refusal when an integer, instant, duration, or calendar field lies outside its range.
/// - [`ParseError`] — refusal when a text is no valid value of its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LengthError {
    /// Bytes the value needs: the length of its binary form or of its ASCII text form.
    needed: usize,
    /// Bytes the caller gave: the length of the input or of the buffer, always less than `needed`.
    available: usize,
}

impl LengthError {
    /// Creates the refusal of a binary or text form of `needed` bytes when the caller gave `available` bytes.
    ///
    /// Omitted validation: `available < needed` is not checked; the caller guarantees it, because it creates the error
    /// only after its own length check failed.
    #[inline]
    pub(crate) const fn new(needed: usize, available: usize) -> Self {
        Self { needed, available }
    }

    /// Returns the number of bytes the value needs: the length of its binary form (for example 6 for a MAC address)
    /// or of its text form (for example 17 for a MAC address, or `text_len` for IPv4, IPv6, and timestamps).
    #[inline]
    #[must_use]
    pub const fn needed(&self) -> usize {
        self.needed
    }

    /// Returns the number of bytes the caller gave: the length of the input or of the buffer; less than
    /// [`LengthError::needed`].
    #[inline]
    #[must_use]
    pub const fn available(&self) -> usize {
        self.available
    }
}

/// Writes `{needed} bytes needed, {available} given`, for example `6 bytes needed, 2 given`.
impl fmt::Display for LengthError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} bytes needed, {} given", self.needed, self.available)
    }
}

/// A leaf error: [`core::error::Error::source`] returns `None`.
impl core::error::Error for LengthError {}

// endregion: Length

// region: Range

/// An integer, an instant, a duration, or a calendar field lies outside the range of its value type. No value was
/// created.
///
/// Out-of-range input is refused, never cut or wrapped: a MAC address refuses an integer with bits above 48, a
/// timestamp refuses an instant outside the signed 64-bit range of nanoseconds since 1970-01-01T00:00:00Z.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`CivilField`] — names the calendar field of [`RangeError::CivilField`].
/// - [`LengthError`] — the refusal of input that is too short.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RangeError {
    /// The integer has a bit set above the width of the value type.
    IntegerTooWide {
        /// Bits the value type holds, for example 48 for a MAC address.
        bits: u32,
    },
    /// The instant lies outside the timestamp range 1677-09-21T00:12:43.145224192Z to
    /// 2262-04-11T23:47:16.854775807Z: the signed 64-bit range of nanoseconds since 1970-01-01T00:00:00Z.
    TimeOutOfRange,
    /// The duration between two timestamps lies outside the signed 64-bit range of nanoseconds.
    DurationOutOfRange,
    /// A calendar field lies outside its range, for example month 13 or February 30; the value names the first field
    /// that failed.
    CivilField(CivilField),
}

/// Writes one fixed sentence per case, for example `integer wider than 48 bits` or
/// `calendar field month out of range`.
impl fmt::Display for RangeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IntegerTooWide { bits } => write!(formatter, "integer wider than {bits} bits"),
            Self::TimeOutOfRange => formatter.write_str(
                "instant outside the timestamp range 1677-09-21T00:12:43.145224192Z to 2262-04-11T23:47:16.854775807Z",
            ),
            Self::DurationOutOfRange => formatter.write_str("duration outside the signed 64-bit range of nanoseconds"),
            Self::CivilField(field) => write!(formatter, "calendar field {field} out of range"),
        }
    }
}

/// A leaf error: [`core::error::Error::source`] returns `None`.
impl core::error::Error for RangeError {}

// endregion: Range

// region: Calendar field

/// A field of a calendar date and time of day in UTC, named by [`RangeError::CivilField`] when its value is out of
/// range.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`RangeError`] — the error that carries the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CivilField {
    /// The year; valid from 1677 to 2262, the years of the timestamp range.
    Year,
    /// The month of the year; valid from 1 to 12.
    Month,
    /// The day of the month; valid from 1 to the length of the month (28 to 31).
    Day,
    /// The hour of the day; valid from 0 to 23.
    Hour,
    /// The minute of the hour; valid from 0 to 59.
    Minute,
    /// The second of the minute; valid from 0 to 59 (no leap second).
    Second,
    /// The nanosecond of the second; valid from 0 to 999,999,999.
    Nanosecond,
}

/// Writes the lower-case field name: `year`, `month`, `day`, `hour`, `minute`, `second`, or `nanosecond`.
impl fmt::Display for CivilField {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Year => "year",
            Self::Month => "month",
            Self::Day => "day",
            Self::Hour => "hour",
            Self::Minute => "minute",
            Self::Second => "second",
            Self::Nanosecond => "nanosecond",
        };
        formatter.write_str(name)
    }
}

// endregion: Calendar field

// region: Parse

/// The value type a text was parsed as, named by a [`ParseError`].
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`ParseError`] — the refusal that carries the kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValueKind {
    /// A [`crate::MacAddress`].
    MacAddress,
    /// An [`crate::Eui64`].
    Eui64,
    /// An [`crate::Ipv4Address`].
    Ipv4Address,
    /// An [`crate::Ipv6Address`].
    Ipv6Address,
    /// A [`crate::Uuid`].
    Uuid,
    /// A [`crate::Timestamp`].
    Timestamp,
}

impl ValueKind {
    /// Returns the name of the value type as the refusal text writes it: `MAC address`, `EUI-64`, `IPv4 address`,
    /// `IPv6 address`, `UUID`, or `timestamp`.
    #[inline]
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::MacAddress => "MAC address",
            Self::Eui64 => "EUI-64",
            Self::Ipv4Address => "IPv4 address",
            Self::Ipv6Address => "IPv6 address",
            Self::Uuid => "UUID",
            Self::Timestamp => "timestamp",
        }
    }
}

/// A text is no valid value of its type. No value was created.
///
/// Returned by the `FromStr` of each value type and by [`crate::Timestamp::parse_with`]. The error names the value
/// type ([`ParseError::kind`]) and keeps a
/// bounded, cleaned quote of the refused input for its `Display` text: `input '{quote}' is not a valid {name}`, as in
/// `input '00-1A-2B-3C-4D-5E' is not a valid MAC address`. The quote is the input as given, before the whitespace
/// around it is removed.
///
/// Invariant: the quote holds at most 32 characters of the input and no character that breaks or reorders a line (see
/// `Quote`, crate-private), so the text quotes at most 32 characters and `…`, whatever the input. The error is plain
/// `Copy` data of fewer than 128 bytes, without heap memory.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Examples
/// ```
/// use network_inspector_values::{MacAddress, ValueKind};
///
/// let refusal = "00-1A-2B-3C-4D-5E".parse::<MacAddress>().unwrap_err();
/// assert_eq!(refusal.kind(), ValueKind::MacAddress);
/// assert_eq!(refusal.to_string(), "input '00-1A-2B-3C-4D-5E' is not a valid MAC address");
/// ```
///
/// # Related
/// - [`ValueKind`] — names the value type.
/// - `Quote` (crate-private) — the cleaned quote of the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ParseError {
    /// The value type the text was parsed as.
    kind: ValueKind,
    /// The quote of the refused input, as given.
    quote: Quote,
}

impl ParseError {
    /// Creates the refusal of `input` as a value of `kind`, quoting at most its first 32 characters.
    ///
    /// `input` is the text as the caller gave it, before any trim; any text is valid input. Cost: walks at most 33
    /// characters of `input`. Marked cold and non-inlined so the happy path of `FromStr` stays compact.
    #[cold]
    #[inline(never)]
    #[must_use]
    pub(crate) fn new(kind: ValueKind, input: &str) -> Self {
        Self {
            kind,
            quote: Quote::of(input),
        }
    }

    /// Returns the value type the text was parsed as.
    #[inline]
    #[must_use]
    pub const fn kind(&self) -> ValueKind {
        self.kind
    }
}

/// Writes `input '{quote}' is not a valid {name}`: the quote of the input and the name of [`ValueKind::name`].
impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "input '{}' is not a valid {}", self.quote, self.kind.name())
    }
}

/// A leaf error: [`core::error::Error::source`] returns `None`.
impl core::error::Error for ParseError {}

/// Characters a quote keeps of its input at most.
const QUOTE_MAX_CHARS: usize = 32;

/// The quote of a refused input: at most its first 32 characters (Unicode scalar values), each character that could
/// break or reorder a log line replaced by U+FFFD, and a flag whether the input was longer.
///
/// Each character is stored as its code point in three big-endian bytes, the width of the largest scalar value
/// U+10FFFF; a `char` of four bytes would make [`ParseError`] 132 bytes and trip `clippy::result_large_err` at every
/// `Result` that carries it.
///
/// Invariant: `len` is at most 32; the entries from `len` on are zero, so the derived equality and hash are those of
/// the quoted text.
///
/// Rules: `docs/reference/values.md` § Failure texts; characters: `docs/domain/text.md` § Characters.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Quote {
    /// The kept characters in input order, each as its code point in three big-endian bytes.
    scalars: [[u8; 3]; QUOTE_MAX_CHARS],
    /// Number of kept characters, 0 to 32.
    len: u8,
    /// Whether the input has more than 32 characters; the text then ends with `…`.
    cut: bool,
}

impl Quote {
    /// Quotes `input`: keeps its first 32 characters, replaces each control character (category Cc), U+2028, U+2029,
    /// U+202A to U+202E, and U+2066 to U+2069 by U+FFFD, and records whether a 33rd character exists.
    ///
    /// Any text is valid input. Cost: walks at most 33 characters, whatever the length of `input`.
    #[cold]
    #[inline(never)]
    #[must_use]
    pub(crate) fn of(input: &str) -> Self {
        // Security: the input is untrusted text that ends up in logs and on terminals. Threat: a line feed forges a
        // log line, an escape starts a terminal control sequence, a bidirectional control reorders what follows, a
        // long input floods the log. Mitigation: every such character becomes U+FFFD and at most 32 characters are
        // kept, counted as scalar values so a cut never splits one. Rejected: keeping the input itself (grows with
        // the input, carries the controls). Residual risk: a quote may end in the middle of a word.
        let mut scalars = [[0u8; 3]; QUOTE_MAX_CHARS];
        let mut len: u8 = 0;
        let mut chars = input.chars();
        // `zip` asks the slots first, so the 33rd character is left in `chars` for the cut test below.
        for (slot, character) in scalars.iter_mut().zip(chars.by_ref()) {
            let [_, high, middle, low] = u32::from(clean(character)).to_be_bytes();
            *slot = [high, middle, low];
            // At most 32 slots, so the count cannot overflow `u8`.
            len += 1;
        }
        let cut = chars.next().is_some();
        Self { scalars, len, cut }
    }
}

/// Returns U+FFFD for a character that could break or reorder a log line, else `character` unchanged: the control
/// characters (category Cc), the line and paragraph separators U+2028 and U+2029, and the bidirectional formatting
/// characters U+202A to U+202E and U+2066 to U+2069.
fn clean(character: char) -> char {
    if character.is_control()
        || matches!(
            character,
            '\u{2028}' | '\u{2029}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
    {
        char::REPLACEMENT_CHARACTER
    } else {
        character
    }
}

/// Writes the kept characters and, when the input was longer, `…` (U+2026).
impl fmt::Display for Quote {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for &[high, middle, low] in self.scalars.iter().take(usize::from(self.len)) {
            // Invariant: `of` stores only scalar values, so the decode succeeds; U+FFFD stands in for the impossible
            // `None` instead of a panic.
            let character = char::from_u32(u32::from_be_bytes([0, high, middle, low]));
            formatter.write_char(character.unwrap_or(char::REPLACEMENT_CHARACTER))?;
        }
        if self.cut {
            formatter.write_char('…')?;
        }
        Ok(())
    }
}

/// Writes `Quote(` and `)` around the quoted text as `Display` writes it, instead of 32 byte triples.
impl fmt::Debug for Quote {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Quote").field(&format_args!("{self}")).finish()
    }
}

// endregion: Parse

// region: Code tests

/// Code tests of the error types: accessors, every `Display` text, the leaf `source`, the value-type names, the size of
/// the parse refusal, and the quote at its cut and with each replaced character.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::{CivilField, LengthError, ParseError, Quote, RangeError, ValueKind};
    use core::error::Error;
    use std::format;
    use std::string::{String, ToString};

    /// The accessors return the two lengths the error was created with, in their roles.
    #[test]
    fn length_error_accessors_return_needed_and_available() {
        let error = LengthError::new(6, 2);

        let lengths = (error.needed(), error.available());

        assert_eq!(lengths, (6, 2));
    }

    /// The text names both lengths in the order needed, then given.
    #[test]
    fn length_error_display_names_needed_then_given() {
        let error = LengthError {
            needed: 16,
            available: 0,
        };

        let text = error.to_string();

        assert_eq!(text, "16 bytes needed, 0 given");
    }

    /// The text of a too-wide integer names the width of the value type.
    #[test]
    fn range_error_display_integer_too_wide_names_bits() {
        let error = RangeError::IntegerTooWide { bits: 48 };

        let text = error.to_string();

        assert_eq!(text, "integer wider than 48 bits");
    }

    /// The text of an instant out of range names both ends of the timestamp range.
    #[test]
    fn range_error_display_time_out_of_range_names_range() {
        let text = RangeError::TimeOutOfRange.to_string();

        assert_eq!(
            text,
            "instant outside the timestamp range 1677-09-21T00:12:43.145224192Z to 2262-04-11T23:47:16.854775807Z"
        );
    }

    /// The text of a duration out of range names the 64-bit nanosecond range.
    #[test]
    fn range_error_display_duration_out_of_range_names_range() {
        let text = RangeError::DurationOutOfRange.to_string();

        assert_eq!(text, "duration outside the signed 64-bit range of nanoseconds");
    }

    /// The text of a calendar field out of range names the field in lower case.
    #[test]
    fn range_error_display_civil_field_names_field() {
        let error = RangeError::CivilField(CivilField::Month);

        let text = error.to_string();

        assert_eq!(text, "calendar field month out of range");
    }

    /// Every calendar field writes its own lower-case name.
    #[test]
    fn civil_field_display_writes_lower_case_name() {
        let fields = [
            (CivilField::Year, "year"),
            (CivilField::Month, "month"),
            (CivilField::Day, "day"),
            (CivilField::Hour, "hour"),
            (CivilField::Minute, "minute"),
            (CivilField::Second, "second"),
            (CivilField::Nanosecond, "nanosecond"),
        ];

        for (field, expected) in fields {
            assert_eq!(field.to_string(), expected, "{field:?}");
        }
    }

    /// Both error types are leaf errors: no cause behind them.
    #[test]
    fn errors_source_is_none() {
        let length = LengthError {
            needed: 4,
            available: 3,
        };
        let range = RangeError::TimeOutOfRange;

        let sources = (length.source().is_none(), range.source().is_none());

        assert_eq!(sources, (true, true));
    }

    /// Every value kind writes its own name.
    #[test]
    fn value_kind_name_of_all_six() {
        let names = [
            ValueKind::MacAddress,
            ValueKind::Eui64,
            ValueKind::Ipv4Address,
            ValueKind::Ipv6Address,
            ValueKind::Uuid,
            ValueKind::Timestamp,
        ]
        .map(ValueKind::name);

        assert_eq!(
            names,
            [
                "MAC address",
                "EUI-64",
                "IPv4 address",
                "IPv6 address",
                "UUID",
                "timestamp"
            ]
        );
    }

    /// The refusal keeps its kind, writes the quote and the name in the fixed sentence, and has no cause.
    #[test]
    fn parse_error_kind_display_and_source() {
        let error = ParseError::new(ValueKind::Timestamp, "x");

        let facts = (error.kind(), error.to_string(), error.source().is_none());

        assert_eq!(
            facts,
            (
                ValueKind::Timestamp,
                String::from("input 'x' is not a valid timestamp"),
                true
            )
        );
    }

    /// The refusal stays below the 128 bytes at which `clippy::result_large_err` warns about every `Result` carrying
    /// it.
    #[test]
    fn parse_error_is_smaller_than_128_bytes() {
        let size = size_of::<ParseError>();

        assert!(size < 128, "{size} bytes");
    }

    /// Two refusals of the same input are equal; another input or another kind is not.
    #[test]
    fn parse_error_equality_follows_kind_and_quote() {
        let first = ParseError::new(ValueKind::Uuid, "abc");

        let equal = (
            first == ParseError::new(ValueKind::Uuid, "abc"),
            first == ParseError::new(ValueKind::Uuid, "abd"),
            first == ParseError::new(ValueKind::MacAddress, "abc"),
        );

        assert_eq!(equal, (true, false, false));
    }

    /// The empty input, one character, 32 characters, and 33 characters: the first three are quoted whole, the last
    /// as 32 characters and `…`.
    #[test]
    fn quote_lengths_at_the_cut() {
        let a32 = "a".repeat(32);
        let a33 = "a".repeat(33);

        let quotes = [Quote::of(""), Quote::of("b"), Quote::of(&a32), Quote::of(&a33)].map(|quote| quote.to_string());

        assert_eq!(
            quotes,
            [String::new(), String::from("b"), a32.clone(), format!("{a32}…")]
        );
    }

    /// Each replaced class becomes U+FFFD: C0 controls, delete, C1 controls with next line U+0085, the line and
    /// paragraph separators, and both ranges of bidirectional formatting characters at their ends.
    #[test]
    fn quote_replaces_each_class() {
        let replaced = [
            '\u{0000}', '\u{001B}', '\u{001F}', '\u{007F}', '\u{0080}', '\u{0085}', '\u{009F}', '\u{2028}', '\u{2029}',
            '\u{202A}', '\u{202E}', '\u{2066}', '\u{2069}',
        ];

        for character in replaced {
            let quote = Quote::of(character.encode_utf8(&mut [0u8; 4]));

            assert_eq!(quote.to_string(), "\u{FFFD}", "{character:?}");
        }
    }

    /// The neighbours of each replaced range stay: space, `~`, no-break space, U+2027, U+202F, U+2065, U+206A, the
    /// largest scalar value U+10FFFF, and a four-byte character.
    #[test]
    fn quote_keeps_neighbours_of_replaced_ranges() {
        let kept = " ~\u{00A0}\u{2027}\u{202F}\u{2065}\u{206A}\u{10FFFF}\u{1F600}";

        let quote = Quote::of(kept);

        assert_eq!(quote.to_string(), kept);
    }

    /// A four-byte character as the 32nd character is kept whole; as the 33rd it is cut, never split.
    #[test]
    fn quote_four_byte_character_at_the_cut() {
        let a31 = "a".repeat(31);
        let a32 = "a".repeat(32);

        let quotes = (
            Quote::of(&format!("{a31}\u{1F600}")).to_string(),
            Quote::of(&format!("{a32}\u{1F600}")).to_string(),
        );

        assert_eq!(quotes, (format!("{a31}\u{1F600}"), format!("{a32}…")));
    }

    /// A stored triple that is no scalar value — a surrogate, or a code point above U+10FFFF — writes U+FFFD instead
    /// of failing; `of` never stores one.
    #[test]
    fn quote_display_of_impossible_scalar_writes_replacement() {
        let mut scalars = [[0u8; 3]; 32];
        scalars[0] = [0x00, 0xD8, 0x00];
        scalars[1] = [0xFF, 0xFF, 0xFF];
        let quote = Quote {
            scalars,
            len: 2,
            cut: false,
        };

        let text = quote.to_string();

        assert_eq!(text, "\u{FFFD}\u{FFFD}");
    }

    /// `Debug` writes the quoted text, not the stored triples.
    #[test]
    fn quote_debug_writes_text() {
        let text = format!("{:?}", Quote::of("a\nb"));

        assert_eq!(text, "Quote(a\u{FFFD}b)");
    }
}

// endregion: Code tests
