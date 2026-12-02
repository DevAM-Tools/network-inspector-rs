// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The UUID: its binary form of 16 bytes, its integer form of 128 bits, zero, and its text of 32 hex digits in groups
//! 8-4-4-4-12, written and parsed.

use crate::bytes;
use crate::error::{LengthError, ParseError, ValueKind};
use crate::hex::{self, HexCase};
use crate::parse;
use crate::text;
use core::fmt;
use core::str::FromStr;

/// A 128-bit universally unique identifier (RFC 9562), in the byte order the RFC defines for the wire.
///
/// Holds one `u128` whose bytes in network byte order are the sixteen bytes of the binary form: the first byte is the
/// most significant, so `01020304-0506-0708-090A-0B0C0D0E0F10` is `0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10`.
/// Equality, order, and hash are those of the integer, so identifiers sort by their bytes from the first to the last.
/// The default is [`Uuid::ZERO`], the nil UUID. Every `u128` is a valid identifier; the version and variant fields are
/// not checked.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - `bytes::read_array` (crate-private) — takes the sixteen bytes of [`Uuid::from_bytes`].
/// - [`LengthError`] — the refusal of too few bytes or a too-short text buffer.
/// - [`ParseError`] — the refusal of invalid text in `FromStr`.
/// - [`HexCase`] — the letter case of the text, its only text option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Uuid(u128);

impl Uuid {
    /// Length of the binary form in bytes.
    pub const BYTE_LEN: usize = 16;

    /// The nil UUID `00000000-0000-0000-0000-000000000000`, also the default.
    pub const ZERO: Self = Self(0);

    // region: Bytes

    /// Creates the identifier from its sixteen bytes in network byte order. Every array is a valid identifier.
    #[inline]
    #[must_use]
    pub const fn from_array(bytes: [u8; 16]) -> Self {
        Self(u128::from_be_bytes(bytes))
    }

    /// Creates the identifier from the first 16 bytes of `bytes` in network byte order; the bytes behind them are
    /// ignored.
    ///
    /// `bytes` is untrusted: any length is valid input.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 16 when `bytes` holds fewer than 16 bytes.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Uuid;
    ///
    /// // Sixteen bytes that count up, followed by a byte that is ignored.
    /// let field = [
    ///     0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0xFF,
    /// ];
    /// let identifier = Uuid::from_bytes(&field)?;
    /// assert_eq!(identifier.to_u128(), 0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10);
    ///
    /// // Too few bytes are refused.
    /// assert!(Uuid::from_bytes(&field[..15]).is_err());
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, LengthError> {
        let head = bytes::read_array::<16>(bytes)?;
        Ok(Self::from_array(head))
    }

    /// Returns the sixteen bytes of the identifier in network byte order.
    #[inline]
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 16] {
        self.0.to_be_bytes()
    }

    /// Writes the sixteen bytes of the identifier in network byte order into the first 16 bytes of `out` and returns
    /// 16, the number of bytes written. Bytes of `out` behind the first 16 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 16 when `out` is shorter than 16 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Uuid;
    ///
    /// let mut record = [0u8; 20];
    /// let identifier = Uuid::from_u128(0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10);
    /// let written = identifier.write_bytes(&mut record[4..])?;
    /// assert_eq!(written, 16);
    /// assert_eq!((record[4], record[19]), (0x01, 0x10));
    ///
    /// // A buffer shorter than 16 bytes is refused and keeps its bytes.
    /// let mut short = [0u8; 15];
    /// assert!(identifier.write_bytes(&mut short).is_err());
    /// assert_eq!(short, [0u8; 15]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn write_bytes(self, out: &mut [u8]) -> Result<usize, LengthError> {
        bytes::write_array(self.to_bytes(), out)
    }

    // endregion: Bytes

    // region: Integer form

    /// Creates the identifier from its integer form: the sixteen bytes in network byte order. Every `u128` is valid.
    #[inline]
    #[must_use]
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }

    /// Returns the integer form: the sixteen bytes in network byte order.
    #[inline]
    #[must_use]
    pub const fn to_u128(self) -> u128 {
        self.0
    }

    /// Returns whether this is [`Uuid::ZERO`], the nil UUID.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    // endregion: Integer form

    // region: Text

    /// Length of the text in characters, the same for both letter cases: 32 hex digits and four hyphens.
    pub const MAX_TEXT_LEN: usize = 36;

    /// Returns the number of characters [`Uuid::format_into`] writes for `case`: always [`Uuid::MAX_TEXT_LEN`], 36.
    #[inline]
    #[must_use]
    pub const fn text_len(self, case: HexCase) -> usize {
        // Every hex digit is one character in both cases; the match keeps a new case from passing unseen.
        match case {
            HexCase::Upper | HexCase::Lower => Self::MAX_TEXT_LEN,
        }
    }

    /// Writes the text of the identifier into the front of `out` and returns that front as `&str`: the sixteen bytes in
    /// network byte order as two hex digits each, in `case`, in groups of 8-4-4-4-12 digits separated by hyphens, as in
    /// `01020304-0506-0708-090A-0B0C0D0E0F10`. No group is byte-swapped (unlike a platform GUID). The text is ASCII, so
    /// it is also the byte form; bytes of `out` behind the 36 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 36 when `out` is shorter than 36 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{HexCase, Uuid};
    ///
    /// let identifier = Uuid::from_u128(0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10);
    /// let mut buffer = [0u8; Uuid::MAX_TEXT_LEN];
    /// assert_eq!(identifier.format_into(&mut buffer, HexCase::Upper)?, "01020304-0506-0708-090A-0B0C0D0E0F10");
    /// assert_eq!(identifier.format_into(&mut buffer, HexCase::Lower)?, "01020304-0506-0708-090a-0b0c0d0e0f10");
    ///
    /// // A buffer shorter than the text is refused and keeps its bytes.
    /// let mut short = [b'#'; 35];
    /// assert!(identifier.format_into(&mut short, HexCase::Upper).is_err());
    /// assert_eq!(short, [b'#'; 35]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    pub fn format_into(self, out: &mut [u8], case: HexCase) -> Result<&str, LengthError> {
        let available = out.len();
        let Some(front) = out.first_chunk_mut::<{ Self::MAX_TEXT_LEN }>() else {
            return Err(LengthError::new(Self::MAX_TEXT_LEN, available));
        };
        let d = hex::digits(case);
        let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15] = self.to_bytes();
        // Perf: single bounds check above; every nibble index is 0..16 so table loads are bounds-check-free.
        *front = [
            d[usize::from(b0 >> 4)],
            d[usize::from(b0 & 0xF)],
            d[usize::from(b1 >> 4)],
            d[usize::from(b1 & 0xF)],
            d[usize::from(b2 >> 4)],
            d[usize::from(b2 & 0xF)],
            d[usize::from(b3 >> 4)],
            d[usize::from(b3 & 0xF)],
            b'-',
            d[usize::from(b4 >> 4)],
            d[usize::from(b4 & 0xF)],
            d[usize::from(b5 >> 4)],
            d[usize::from(b5 & 0xF)],
            b'-',
            d[usize::from(b6 >> 4)],
            d[usize::from(b6 & 0xF)],
            d[usize::from(b7 >> 4)],
            d[usize::from(b7 & 0xF)],
            b'-',
            d[usize::from(b8 >> 4)],
            d[usize::from(b8 & 0xF)],
            d[usize::from(b9 >> 4)],
            d[usize::from(b9 & 0xF)],
            b'-',
            d[usize::from(b10 >> 4)],
            d[usize::from(b10 & 0xF)],
            d[usize::from(b11 >> 4)],
            d[usize::from(b11 & 0xF)],
            d[usize::from(b12 >> 4)],
            d[usize::from(b12 & 0xF)],
            d[usize::from(b13 >> 4)],
            d[usize::from(b13 & 0xF)],
            d[usize::from(b14 >> 4)],
            d[usize::from(b14 & 0xF)],
            d[usize::from(b15 >> 4)],
            d[usize::from(b15 & 0xF)],
        ];
        Ok(text::ascii_str(front))
    }

    /// Writes the text in `case` for the formatting traits, checking flags via `text::check_flags` (crate-private)
    /// before formatting into a stack buffer.
    ///
    /// # Errors
    /// [`fmt::Error`] for a refused flag or a failing formatter.
    fn write_text(self, formatter: &mut fmt::Formatter<'_>, case: HexCase) -> fmt::Result {
        text::check_flags(formatter)?;
        // A stack buffer of MAX_TEXT_LEN always holds the text; the unreachable refusal maps to `fmt::Error`, not to a
        // panic.
        let mut stack = [0u8; Self::MAX_TEXT_LEN];
        let Ok(text) = self.format_into(&mut stack, case) else {
            return Err(fmt::Error);
        };
        formatter.pad(text)
    }

    // endregion: Text

    // region: Parse

    /// Reads the identifier from `rest`, the trimmed text as ASCII bytes: 32 hex digits in either letter case in
    /// groups of 8-4-4-4-12 separated by hyphens, as in `01020304-0506-0708-090a-0b0c0d0e0f10`. Returns `None` for any
    /// other bytes.
    ///
    /// # Related
    /// - [`Uuid::format_into`] — writes the exact hyphen-separated layout this reads.
    fn parse_ascii(rest: &[u8]) -> Option<Self> {
        // Security: the fixed 36-byte pattern rejects wrong lengths and wrong hyphens in one check, so hostile text
        // costs no more than its trim and 16 constant-time table lookups.
        let &[
            h0,
            l0,
            h1,
            l1,
            h2,
            l2,
            h3,
            l3,
            b'-',
            h4,
            l4,
            h5,
            l5,
            b'-',
            h6,
            l6,
            h7,
            l7,
            b'-',
            h8,
            l8,
            h9,
            l9,
            b'-',
            h10,
            l10,
            h11,
            l11,
            h12,
            l12,
            h13,
            l13,
            h14,
            l14,
            h15,
            l15,
        ] = rest
        else {
            return None;
        };
        let b0 = parse::hex_pair(h0, l0)?;
        let b1 = parse::hex_pair(h1, l1)?;
        let b2 = parse::hex_pair(h2, l2)?;
        let b3 = parse::hex_pair(h3, l3)?;
        let b4 = parse::hex_pair(h4, l4)?;
        let b5 = parse::hex_pair(h5, l5)?;
        let b6 = parse::hex_pair(h6, l6)?;
        let b7 = parse::hex_pair(h7, l7)?;
        let b8 = parse::hex_pair(h8, l8)?;
        let b9 = parse::hex_pair(h9, l9)?;
        let b10 = parse::hex_pair(h10, l10)?;
        let b11 = parse::hex_pair(h11, l11)?;
        let b12 = parse::hex_pair(h12, l12)?;
        let b13 = parse::hex_pair(h13, l13)?;
        let b14 = parse::hex_pair(h14, l14)?;
        let b15 = parse::hex_pair(h15, l15)?;
        Some(Self::from_array([
            b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15,
        ]))
    }

    // endregion: Parse
}

// region: Conversions

/// Same as [`Uuid::from_array`].
impl From<[u8; 16]> for Uuid {
    #[inline]
    fn from(bytes: [u8; 16]) -> Self {
        Self::from_array(bytes)
    }
}

/// Same as [`Uuid::to_bytes`].
impl From<Uuid> for [u8; 16] {
    #[inline]
    fn from(identifier: Uuid) -> Self {
        identifier.to_bytes()
    }
}

/// Same as [`Uuid::from_u128`].
impl From<u128> for Uuid {
    #[inline]
    fn from(value: u128) -> Self {
        Self::from_u128(value)
    }
}

/// Same as [`Uuid::to_u128`].
impl From<Uuid> for u128 {
    #[inline]
    fn from(identifier: Uuid) -> Self {
        identifier.to_u128()
    }
}

// endregion: Conversions

// region: Formatting

/// Writes the text in upper case, as in `01020304-0506-0708-090A-0B0C0D0E0F10`; width, fill, and alignment pad it.
///
/// Refuses precision, `+`, `-`, `#`, and `0` with [`fmt::Error`] before writing: they would change the characters.
impl fmt::Display for Uuid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Upper)
    }
}

/// `{:x}`: writes the text in lower case, as in `01020304-0506-0708-090a-0b0c0d0e0f10`; the same flag rules as
/// `Display`.
impl fmt::LowerHex for Uuid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Lower)
    }
}

/// `{:X}`: writes the text in upper case, the same as `Display`.
impl fmt::UpperHex for Uuid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Upper)
    }
}

// endregion: Formatting

// region: Parse

/// Parses the text of a UUID: 32 hex digits in either letter case in groups of 8-4-4-4-12 separated by hyphens, as in
/// `01020304-0506-0708-090A-0B0C0D0E0F10`, read in network byte order without swapping a group. Space, tab, carriage
/// return, and line feed around the text are ignored.
///
/// Every other spelling is refused: braces, a `urn:uuid:` prefix, no hyphens, hyphens in other places, any other
/// character or white space. Cost: the trim, then at most 36 bytes; no allocation.
///
/// # Errors
/// [`ParseError`] of [`ValueKind::Uuid`] for any other text; it quotes `text` as given.
///
/// # Examples
/// ```
/// use network_inspector_values::Uuid;
///
/// let identifier: Uuid = "01020304-0506-0708-090a-0b0c0d0e0f10".parse()?;
/// assert_eq!(identifier.to_u128(), 0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10);
///
/// // A refused text is quoted up to its 32nd character, then `…`.
/// let refusal = "{01020304-0506-0708-090a-0b0c0d0e0f10}".parse::<Uuid>().unwrap_err();
/// assert_eq!(refusal.to_string(), "input '{01020304-0506-0708-090a-0b0c0d0…' is not a valid UUID");
/// # Ok::<(), network_inspector_values::ParseError>(())
/// ```
impl FromStr for Uuid {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // The refusal quotes the untrimmed text, so the caller sees what was given; it is built only on refusal.
        Self::parse_ascii(parse::trim_bytes(text)).ok_or_else(|| ParseError::new(ValueKind::Uuid, text))
    }
}

// endregion: Parse

// region: Code tests

/// Code tests of every member: byte order of both forms across both 64-bit halves, zero, the widest integer, the
/// standard conversions, the text length, a short buffer, the pair order across every group, the formatting traits
/// with their flag rules, and the parser's pair order, hyphens, trim, and refusal.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::Uuid;
    use crate::error::ValueKind;
    use crate::hex::HexCase;
    use core::fmt::{self, Write};
    use std::format;
    use std::string::{String, ToString};

    /// An identifier whose digits run 0 to F twice, so a swapped pair, nibble, or group shows in the text.
    const UUID_DISTINCT: u128 = 0x0123_4567_89AB_CDEF_0123_4567_89AB_CDEF;

    /// Fixture `uuid-a` of `docs/reference/fixtures.md` § Values.
    const UUID_A: [u8; 16] = [
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10,
    ];

    /// The integer form of [`UUID_A`].
    const UUID_A_INTEGER: u128 = 0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10;

    /// The constant length equals the length of the array the identifier writes.
    #[test]
    fn byte_len_equals_binary_form_length() {
        let lengths = (Uuid::BYTE_LEN, Uuid::ZERO.to_bytes().len());

        assert_eq!(lengths, (16, 16));
    }

    /// Zero is the default, has integer 0 and sixteen zero bytes, and tests as zero.
    #[test]
    fn zero_is_default_with_zero_integer_and_bytes() {
        let zero = Uuid::ZERO;

        let facts = (zero == Uuid::default(), zero.to_u128(), zero.to_bytes(), zero.is_zero());

        assert_eq!(facts, (true, 0, [0; 16], true));
    }

    /// The first byte is the most significant of the integer (the halves are not swapped), and the bytes read back
    /// are the creation bytes.
    #[test]
    fn from_array_first_byte_is_most_significant() {
        let identifier = Uuid::from_array(UUID_A);

        let forms = (identifier.to_u128(), identifier.to_bytes());

        assert_eq!(forms, (UUID_A_INTEGER, UUID_A));
    }

    /// Exactly 16 bytes and 17 bytes both create the fixture identifier; the seventeenth byte is ignored.
    #[test]
    fn from_bytes_exact_and_longer_create_identifier() {
        let mut longer = [0xFF; 17];
        longer[..16].copy_from_slice(&UUID_A);

        let created = (Uuid::from_bytes(&UUID_A), Uuid::from_bytes(&longer));

        let expected = Ok(Uuid::from_array(UUID_A));
        assert_eq!(created, (expected, expected));
    }

    /// The widest integer keeps its top bit: it reads back unchanged and writes sixteen FF bytes.
    #[test]
    fn from_u128_widest_reads_back_unchanged() {
        let identifier = Uuid::from_u128(u128::MAX);

        let forms = (identifier.to_u128(), identifier.to_bytes());

        assert_eq!(forms, (u128::MAX, [0xFF; 16]));
    }

    /// An identifier with only its lowest bit, or only the lowest bit of its first half, or only its highest bit set
    /// is not zero.
    #[test]
    fn is_zero_single_bit_set_is_false() {
        let lowest = Uuid::from_u128(1).is_zero();
        let first_half = Uuid::from_u128(1 << 64).is_zero();
        let highest = Uuid::from_u128(1 << 127).is_zero();

        assert_eq!((lowest, first_half, highest), (false, false, false));
    }

    /// The standard conversions give the same results as the inherent calls.
    #[test]
    fn conversions_match_inherent_calls() {
        let identifier = Uuid::from(UUID_A);

        let bytes: [u8; 16] = identifier.into();
        let integer: u128 = identifier.into();
        let from_integer = Uuid::from(UUID_A_INTEGER);

        assert_eq!((bytes, integer, from_integer), (UUID_A, UUID_A_INTEGER, identifier));
    }

    /// The text length is 36 in both cases and equals the constant.
    #[test]
    fn text_len_is_max_text_len_in_both_cases() {
        let identifier = Uuid::from_array(UUID_A);

        let lengths = (identifier.text_len(HexCase::Upper), identifier.text_len(HexCase::Lower));

        assert_eq!(lengths, (36, 36));
        assert_eq!(Uuid::MAX_TEXT_LEN, 36);
    }

    /// Each byte becomes its own pair in order, high nibble first, in the case asked for, across all five groups.
    #[test]
    fn format_into_writes_pairs_in_byte_order() {
        let identifier = Uuid::from_u128(UUID_DISTINCT);
        let mut upper = [0u8; 36];
        let mut lower = [0u8; 36];

        let texts = (
            identifier.format_into(&mut upper, HexCase::Upper),
            identifier.format_into(&mut lower, HexCase::Lower),
        );

        assert_eq!(
            texts,
            (
                Ok("01234567-89AB-CDEF-0123-456789ABCDEF"),
                Ok("01234567-89ab-cdef-0123-456789abcdef")
            )
        );
    }

    /// A buffer one byte short, and an empty one, are refused with both lengths and stay unchanged.
    #[test]
    fn format_into_short_buffer_is_refused_and_writes_nothing() {
        let identifier = Uuid::from_array(UUID_A);
        let mut short = [b'#'; 35];

        let lengths = identifier
            .format_into(&mut short, HexCase::Upper)
            .map(str::len)
            .map_err(|error| (error.needed(), error.available()));
        let empty = identifier
            .format_into(&mut [], HexCase::Lower)
            .map_err(|error| (error.needed(), error.available()));

        assert_eq!((lengths, short), (Err((36, 35)), [b'#'; 35]));
        assert_eq!(empty, Err((36, 0)));
    }

    /// `{:X}` writes upper case like `{}`, and `{:x}` lower case.
    #[test]
    fn hex_traits_pick_the_case() {
        let identifier = Uuid::from_u128(UUID_DISTINCT);

        let texts = (
            format!("{identifier}"),
            format!("{identifier:X}"),
            format!("{identifier:x}"),
        );

        assert_eq!(
            texts,
            (
                String::from("01234567-89AB-CDEF-0123-456789ABCDEF"),
                String::from("01234567-89AB-CDEF-0123-456789ABCDEF"),
                String::from("01234567-89ab-cdef-0123-456789abcdef")
            )
        );
    }

    /// Width, fill, and alignment pad the text of each trait.
    #[test]
    fn formatting_traits_pad_by_width() {
        let identifier = Uuid::from_u128(UUID_DISTINCT);

        let texts = (
            format!("{identifier:>38}"),
            format!("{identifier:*<37x}"),
            format!("{identifier:^38X}"),
        );

        assert_eq!(
            texts,
            (
                String::from("  01234567-89AB-CDEF-0123-456789ABCDEF"),
                String::from("01234567-89ab-cdef-0123-456789abcdef*"),
                String::from(" 01234567-89AB-CDEF-0123-456789ABCDEF ")
            )
        );
    }

    /// A flag that would change the characters is refused by each trait, and nothing is written.
    #[test]
    fn formatting_traits_refuse_character_flags() {
        let identifier = Uuid::from_array(UUID_A);
        let mut out = String::new();

        let refused = [
            write!(out, "{identifier:.3}"),
            write!(out, "{identifier:#x}"),
            write!(out, "{identifier:+X}"),
            write!(out, "{identifier:040}"),
        ];

        assert_eq!(refused, [Err(fmt::Error); 4]);
        assert_eq!(out, "");
    }

    /// The text whose digits run 0 to F twice parses to its identifier in both letter cases: each pair lands in its
    /// byte across all five groups.
    #[test]
    fn parse_places_each_pair_in_its_byte() {
        let parsed = (
            "01234567-89AB-CDEF-0123-456789ABCDEF".parse(),
            "01234567-89ab-cdef-0123-456789abcdef".parse(),
        );

        let expected = Ok(Uuid::from_u128(UUID_DISTINCT));
        assert_eq!(parsed, (expected, expected));
    }

    /// A byte other than a hyphen at each of the four hyphen offsets is refused.
    #[test]
    fn parse_each_hyphen_offset_is_checked() {
        for offset in [8, 13, 18, 23] {
            let mut text = *b"01020304-0506-0708-090A-0B0C0D0E0F10";
            text[offset] = b':';

            let parsed = core::str::from_utf8(&text).map(str::parse::<Uuid>);

            assert_eq!(
                parsed.map(|result| result.map_err(|error| error.kind())),
                Ok(Err(ValueKind::Uuid))
            );
        }
    }

    /// Carriage return and line feed around the text are ignored; a refusal quotes the untrimmed text with each
    /// replaced and names the type.
    #[test]
    fn parse_trims_around_and_quotes_untrimmed_text() {
        let trimmed = "\r\n01020304-0506-0708-090A-0B0C0D0E0F10 ".parse::<Uuid>();
        let refused = "\r01020304-0506-0708-090A\n".parse::<Uuid>();

        assert_eq!(trimmed, Ok(Uuid::from_array(UUID_A)));
        assert_eq!(
            refused.map_err(|error| error.to_string()),
            Err(String::from(
                "input '\u{FFFD}01020304-0506-0708-090A\u{FFFD}' is not a valid UUID"
            ))
        );
    }
}

// endregion: Code tests
