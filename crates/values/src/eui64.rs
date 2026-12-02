// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The 64-bit IEEE extended unique identifier EUI-64: its binary form of 8 bytes, its integer form of 64 bits, zero,
//! and its text of eight hex pairs separated by colons, written and parsed.

use crate::bytes;
use crate::error::{LengthError, ParseError, ValueKind};
use crate::hex::{self, HexCase};
use crate::parse;
use crate::text;
use core::fmt;
use core::str::FromStr;

/// The I/G bit: bit 0 of the first byte, the first bit on the wire, which is bit 56 of the integer form. Set marks a
/// group identifier, clear an individual one. Mask and prefix of the group class at once (IEEE Std 802 § 8, the same
/// bit as in a MAC address).
///
/// Table: `docs/reference/values.md` § Classification. [`crate::MacAddress`] keeps the same bit in its first byte.
const GROUP_BIT: u64 = 0x0100_0000_0000_0000;

/// The U/L bit: bit 1 of the first byte, bit 57 of the integer form. Set marks a locally administered identifier,
/// clear a universally administered one. Mask and prefix of the locally administered class at once (IEEE Std 802 § 8).
///
/// Table: `docs/reference/values.md` § Classification. [`crate::MacAddress`] keeps the same bit in its first byte.
const LOCAL_BIT: u64 = 0x0200_0000_0000_0000;

/// A 64-bit IEEE extended unique identifier (EUI-64), as IEEE 802.15.4 frames and IEEE 1394 devices carry it.
///
/// Holds one `u64` whose bytes in network byte order are the eight bytes on the wire: the first byte is the most
/// significant. Equality, order, and hash are those of the integer, so identifiers sort by their bytes from the first
/// to the last. The default is [`Eui64::ZERO`]. Every `u64` is a valid identifier.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`crate::MacAddress`] — the 48-bit address of the same IEEE family; its first byte carries the same classification
///   bits (individual or group, universal or local).
/// - `bytes::read_array` (crate-private) — takes the eight bytes of [`Eui64::from_bytes`].
/// - [`LengthError`] — the refusal of too few bytes or a too-short text buffer.
/// - [`ParseError`] — the refusal of invalid text in `FromStr`.
/// - [`HexCase`] — the letter case of the text, its only text option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Eui64(u64);

impl Eui64 {
    /// Length of the binary form in bytes.
    pub const BYTE_LEN: usize = 8;

    /// The identifier `00:00:00:00:00:00:00:00`, also the default.
    pub const ZERO: Self = Self(0);

    // region: Bytes

    /// Creates the identifier from its eight bytes in network byte order. Every array is a valid identifier.
    #[inline]
    #[must_use]
    pub const fn from_array(bytes: [u8; 8]) -> Self {
        Self(u64::from_be_bytes(bytes))
    }

    /// Creates the identifier from the first 8 bytes of `bytes` in network byte order; the bytes behind them are
    /// ignored.
    ///
    /// `bytes` is untrusted: any length is valid input.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 8 when `bytes` holds fewer than 8 bytes.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Eui64;
    ///
    /// // The bytes behind the eighth are ignored.
    /// let field = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0xFF];
    /// let identifier = Eui64::from_bytes(&field)?;
    /// assert_eq!(identifier.to_u64(), 0x0011_2233_4455_6677);
    ///
    /// // Too few bytes are refused.
    /// assert!(Eui64::from_bytes(&field[..7]).is_err());
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, LengthError> {
        let head = bytes::read_array::<8>(bytes)?;
        Ok(Self::from_array(head))
    }

    /// Returns the eight bytes of the identifier in network byte order.
    #[inline]
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 8] {
        self.0.to_be_bytes()
    }

    /// Writes the eight bytes of the identifier in network byte order into the first 8 bytes of `out` and returns 8,
    /// the number of bytes written. Bytes of `out` behind the first 8 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 8 when `out` is shorter than 8 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Eui64;
    ///
    /// let mut buffer = [0u8; 10];
    /// let identifier = Eui64::from_u64(0x0011_2233_4455_6677);
    /// let written = identifier.write_bytes(&mut buffer[2..])?;
    /// assert_eq!(written, 8);
    /// assert_eq!(buffer[2..], [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77]);
    ///
    /// // A buffer shorter than 8 bytes is refused and keeps its bytes.
    /// let mut short = [0u8; 7];
    /// assert!(identifier.write_bytes(&mut short).is_err());
    /// assert_eq!(short, [0u8; 7]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn write_bytes(self, out: &mut [u8]) -> Result<usize, LengthError> {
        bytes::write_array(self.to_bytes(), out)
    }

    // endregion: Bytes

    // region: Integer form

    /// Creates the identifier from its integer form: the eight bytes in network byte order. Every `u64` is valid.
    #[inline]
    #[must_use]
    pub const fn from_u64(value: u64) -> Self {
        Self(value)
    }

    /// Returns the integer form: the eight bytes in network byte order.
    #[inline]
    #[must_use]
    pub const fn to_u64(self) -> u64 {
        self.0
    }

    /// Returns whether this is [`Eui64::ZERO`], the identifier `00:00:00:00:00:00:00:00`.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    // endregion: Integer form

    // region: Classification

    /// Returns whether this is a group identifier: bit 0 of the first byte, the I/G bit, is set, as in
    /// `01:00:00:00:00:00:00:00`. The opposite of [`Eui64::is_individual`]. An EUI-64 has no broadcast class.
    ///
    /// Cost: one mask and one compare of the integer form.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Eui64;
    ///
    /// let local = Eui64::from_u64(0x0200_0000_0000_0001);
    /// assert!(local.is_locally_administered() && local.is_individual());
    /// assert!(Eui64::from_u64(0x0100_0000_0000_0000).is_group());
    /// ```
    #[inline]
    #[must_use]
    pub const fn is_group(self) -> bool {
        (self.0 & GROUP_BIT) == GROUP_BIT
    }

    /// Returns whether this is an individual identifier: bit 0 of the first byte, the I/G bit, is clear. The opposite
    /// of [`Eui64::is_group`].
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_individual(self) -> bool {
        (self.0 & GROUP_BIT) == 0
    }

    /// Returns whether this identifier is locally administered: bit 1 of the first byte, the U/L bit, is set, as in
    /// `02:00:00:00:00:00:00:01`. The opposite of [`Eui64::is_universal`].
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_locally_administered(self) -> bool {
        (self.0 & LOCAL_BIT) == LOCAL_BIT
    }

    /// Returns whether this identifier is universally administered: bit 1 of the first byte, the U/L bit, is clear, as
    /// in `00:11:22:33:44:55:66:77`. The opposite of [`Eui64::is_locally_administered`].
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_universal(self) -> bool {
        (self.0 & LOCAL_BIT) == 0
    }

    // endregion: Classification

    // region: Text

    /// Length of the text in characters, the same for both letter cases: eight pairs and seven colons.
    pub const MAX_TEXT_LEN: usize = 23;

    /// Returns the number of characters [`Eui64::format_into`] writes for `case`: always [`Eui64::MAX_TEXT_LEN`], 23.
    #[inline]
    #[must_use]
    pub const fn text_len(self, case: HexCase) -> usize {
        // Every hex digit is one character in both cases; the match keeps a new case from passing unseen.
        match case {
            HexCase::Upper | HexCase::Lower => Self::MAX_TEXT_LEN,
        }
    }

    /// Writes the text of the identifier into the front of `out` and returns that front as `&str`: the eight bytes in
    /// network byte order as two hex digits each, in `case`, separated by colons, as in `00:11:22:33:44:55:66:77`. The
    /// text is ASCII, so it is also the byte form; bytes of `out` behind the 23 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 23 when `out` is shorter than 23 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{Eui64, HexCase};
    ///
    /// let identifier = Eui64::from_u64(0xAABB_CCDD_EEFF_0011);
    /// let mut buffer = [0u8; Eui64::MAX_TEXT_LEN];
    /// assert_eq!(identifier.format_into(&mut buffer, HexCase::Upper)?, "AA:BB:CC:DD:EE:FF:00:11");
    /// assert_eq!(identifier.format_into(&mut buffer, HexCase::Lower)?, "aa:bb:cc:dd:ee:ff:00:11");
    ///
    /// // A buffer shorter than the text is refused and keeps its bytes.
    /// let mut short = [b'#'; 22];
    /// assert!(identifier.format_into(&mut short, HexCase::Upper).is_err());
    /// assert_eq!(short, [b'#'; 22]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    pub fn format_into(self, out: &mut [u8], case: HexCase) -> Result<&str, LengthError> {
        let available = out.len();
        let Some(front) = out.first_chunk_mut::<{ Self::MAX_TEXT_LEN }>() else {
            return Err(LengthError::new(Self::MAX_TEXT_LEN, available));
        };
        let d = hex::digits(case);
        let [b0, b1, b2, b3, b4, b5, b6, b7] = self.to_bytes();
        // Perf: single bounds check above; every nibble index is 0..16 so table loads are bounds-check-free.
        *front = [
            d[usize::from(b0 >> 4)],
            d[usize::from(b0 & 0xF)],
            b':',
            d[usize::from(b1 >> 4)],
            d[usize::from(b1 & 0xF)],
            b':',
            d[usize::from(b2 >> 4)],
            d[usize::from(b2 & 0xF)],
            b':',
            d[usize::from(b3 >> 4)],
            d[usize::from(b3 & 0xF)],
            b':',
            d[usize::from(b4 >> 4)],
            d[usize::from(b4 & 0xF)],
            b':',
            d[usize::from(b5 >> 4)],
            d[usize::from(b5 & 0xF)],
            b':',
            d[usize::from(b6 >> 4)],
            d[usize::from(b6 & 0xF)],
            b':',
            d[usize::from(b7 >> 4)],
            d[usize::from(b7 & 0xF)],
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

    /// Reads the identifier from `rest`, the trimmed text as ASCII bytes: eight pairs of hex digits in either letter
    /// case separated by colons, as in `00:11:22:33:44:55:66:77`. Returns `None` for any other bytes.
    ///
    /// # Related
    /// - [`Eui64::format_into`] — writes the exact colon-separated layout this reads.
    fn parse_ascii(rest: &[u8]) -> Option<Self> {
        // Security: the fixed 23-byte pattern rejects wrong lengths and wrong separators in one check, so hostile text
        // costs no more than its trim and 8 constant-time table lookups.
        let &[
            h0,
            l0,
            b':',
            h1,
            l1,
            b':',
            h2,
            l2,
            b':',
            h3,
            l3,
            b':',
            h4,
            l4,
            b':',
            h5,
            l5,
            b':',
            h6,
            l6,
            b':',
            h7,
            l7,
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
        Some(Self::from_array([b0, b1, b2, b3, b4, b5, b6, b7]))
    }

    // endregion: Parse
}

// region: Conversions

/// Same as [`Eui64::from_array`].
impl From<[u8; 8]> for Eui64 {
    #[inline]
    fn from(bytes: [u8; 8]) -> Self {
        Self::from_array(bytes)
    }
}

/// Same as [`Eui64::to_bytes`].
impl From<Eui64> for [u8; 8] {
    #[inline]
    fn from(identifier: Eui64) -> Self {
        identifier.to_bytes()
    }
}

/// Same as [`Eui64::from_u64`].
impl From<u64> for Eui64 {
    #[inline]
    fn from(value: u64) -> Self {
        Self::from_u64(value)
    }
}

/// Same as [`Eui64::to_u64`].
impl From<Eui64> for u64 {
    #[inline]
    fn from(identifier: Eui64) -> Self {
        identifier.to_u64()
    }
}

// endregion: Conversions

// region: Formatting

/// Writes the text in upper case, as in `00:11:22:33:44:55:66:77`; width, fill, and alignment pad it.
///
/// Refuses precision, `+`, `-`, `#`, and `0` with [`fmt::Error`] before writing: they would change the characters.
impl fmt::Display for Eui64 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Upper)
    }
}

/// `{:x}`: writes the text in lower case, as in `aa:bb:cc:dd:ee:ff:00:11`; the same flag rules as `Display`.
impl fmt::LowerHex for Eui64 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Lower)
    }
}

/// `{:X}`: writes the text in upper case, the same as `Display`.
impl fmt::UpperHex for Eui64 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Upper)
    }
}

// endregion: Formatting

// region: Parse

/// Parses the text of an EUI-64: eight pairs of hex digits in either letter case separated by colons, as in
/// `00:11:22:33:44:55:66:77`. Space, tab, carriage return, and line feed around the text are ignored.
///
/// Every other spelling is refused: the six pairs of a MAC address, hyphens, no separators, a pair of one digit, any
/// other character or white space. Cost: the trim, then at most 23 bytes; no allocation.
///
/// # Errors
/// [`ParseError`] of [`ValueKind::Eui64`] for any other text; it quotes `text` as given.
///
/// # Examples
/// ```
/// use network_inspector_values::Eui64;
///
/// let identifier: Eui64 = "00:11:22:33:44:55:66:77\n".parse()?;
/// assert_eq!(identifier.to_u64(), 0x0011_2233_4455_6677);
///
/// let refusal = "00:11:22:33:44:55".parse::<Eui64>().unwrap_err();
/// assert_eq!(refusal.to_string(), "input '00:11:22:33:44:55' is not a valid EUI-64");
/// # Ok::<(), network_inspector_values::ParseError>(())
/// ```
impl FromStr for Eui64 {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // The refusal quotes the untrimmed text, so the caller sees what was given; it is built only on refusal.
        Self::parse_ascii(parse::trim_bytes(text)).ok_or_else(|| ParseError::new(ValueKind::Eui64, text))
    }
}

// endregion: Parse

// region: Code tests

/// Code tests of every member: byte order of both forms, zero, the widest integer, the standard conversions, the text
/// length, a short buffer, the pair order, the formatting traits with their flag rules, the parser's pair order,
/// separators, length bounds, trim, and refusal, and the class bits in a `const` and next to their place.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::Eui64;
    use crate::error::ValueKind;
    use crate::hex::HexCase;
    use core::fmt::{self, Write};
    use std::format;
    use std::string::{String, ToString};

    /// An identifier whose sixteen hex digits all differ, so a swapped pair or nibble shows in the text.
    const EUI_DISTINCT: u64 = 0x0123_4567_89AB_CDEF;

    /// Fixture `eui-a` of `docs/reference/fixtures.md` § Values.
    const EUI_A: [u8; 8] = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];

    /// The constant length equals the length of the array the identifier writes.
    #[test]
    fn byte_len_equals_binary_form_length() {
        let lengths = (Eui64::BYTE_LEN, Eui64::ZERO.to_bytes().len());

        assert_eq!(lengths, (8, 8));
    }

    /// Zero is the default, has integer 0 and eight zero bytes, and tests as zero.
    #[test]
    fn zero_is_default_with_zero_integer_and_bytes() {
        let zero = Eui64::ZERO;

        let facts = (zero == Eui64::default(), zero.to_u64(), zero.to_bytes(), zero.is_zero());

        assert_eq!(facts, (true, 0, [0; 8], true));
    }

    /// The first byte is the most significant of the integer, and the bytes read back are the creation bytes.
    #[test]
    fn from_array_first_byte_is_most_significant() {
        let identifier = Eui64::from_array(EUI_A);

        let forms = (identifier.to_u64(), identifier.to_bytes());

        assert_eq!(forms, (0x0011_2233_4455_6677, EUI_A));
    }

    /// Exactly 8 bytes and 9 bytes both create the fixture identifier; the ninth byte is ignored.
    #[test]
    fn from_bytes_exact_and_longer_create_identifier() {
        let longer = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0xFF];

        let created = (Eui64::from_bytes(&EUI_A), Eui64::from_bytes(&longer));

        let expected = Ok(Eui64::from_array(EUI_A));
        assert_eq!(created, (expected, expected));
    }

    /// The widest integer keeps its top bit: it reads back unchanged and writes eight FF bytes.
    #[test]
    fn from_u64_widest_reads_back_unchanged() {
        let identifier = Eui64::from_u64(u64::MAX);

        let forms = (identifier.to_u64(), identifier.to_bytes());

        assert_eq!(forms, (u64::MAX, [0xFF; 8]));
    }

    /// An identifier with only its lowest or only its highest bit set is not zero.
    #[test]
    fn is_zero_single_bit_set_is_false() {
        let zero = (Eui64::from_u64(1).is_zero(), Eui64::from_u64(1 << 63).is_zero());

        assert_eq!(zero, (false, false));
    }

    /// The standard conversions give the same results as the inherent calls.
    #[test]
    fn conversions_match_inherent_calls() {
        let identifier = Eui64::from(EUI_A);

        let bytes: [u8; 8] = identifier.into();
        let integer: u64 = identifier.into();
        let from_integer = Eui64::from(0x0011_2233_4455_6677_u64);

        assert_eq!(
            (bytes, integer, from_integer),
            (EUI_A, 0x0011_2233_4455_6677, identifier)
        );
    }

    /// The text length is 23 in both cases and equals the constant.
    #[test]
    fn text_len_is_max_text_len_in_both_cases() {
        let identifier = Eui64::from_array(EUI_A);

        let lengths = (identifier.text_len(HexCase::Upper), identifier.text_len(HexCase::Lower));

        assert_eq!(lengths, (23, 23));
        assert_eq!(Eui64::MAX_TEXT_LEN, 23);
    }

    /// Each byte becomes its own pair in order, high nibble first, in the case asked for; the last pair keeps both
    /// digits.
    #[test]
    fn format_into_writes_pairs_in_byte_order() {
        let identifier = Eui64::from_u64(EUI_DISTINCT);
        let mut upper = [0u8; 23];
        let mut lower = [0u8; 23];

        let texts = (
            identifier.format_into(&mut upper, HexCase::Upper),
            identifier.format_into(&mut lower, HexCase::Lower),
        );

        assert_eq!(texts, (Ok("01:23:45:67:89:AB:CD:EF"), Ok("01:23:45:67:89:ab:cd:ef")));
    }

    /// A buffer one byte short, and an empty one, are refused with both lengths and stay unchanged.
    #[test]
    fn format_into_short_buffer_is_refused_and_writes_nothing() {
        let identifier = Eui64::from_array(EUI_A);
        let mut short = [b'#'; 22];

        let lengths = identifier
            .format_into(&mut short, HexCase::Upper)
            .map(str::len)
            .map_err(|error| (error.needed(), error.available()));
        let empty = identifier
            .format_into(&mut [], HexCase::Lower)
            .map_err(|error| (error.needed(), error.available()));

        assert_eq!((lengths, short), (Err((23, 22)), [b'#'; 22]));
        assert_eq!(empty, Err((23, 0)));
    }

    /// `{:X}` writes upper case like `{}`, and `{:x}` lower case.
    #[test]
    fn hex_traits_pick_the_case() {
        let identifier = Eui64::from_u64(EUI_DISTINCT);

        let texts = (
            format!("{identifier}"),
            format!("{identifier:X}"),
            format!("{identifier:x}"),
        );

        assert_eq!(
            texts,
            (
                String::from("01:23:45:67:89:AB:CD:EF"),
                String::from("01:23:45:67:89:AB:CD:EF"),
                String::from("01:23:45:67:89:ab:cd:ef")
            )
        );
    }

    /// Width, fill, and alignment pad the text of each trait.
    #[test]
    fn formatting_traits_pad_by_width() {
        let identifier = Eui64::from_u64(EUI_DISTINCT);

        let texts = (
            format!("{identifier:>25}"),
            format!("{identifier:*<24x}"),
            format!("{identifier:^25X}"),
        );

        assert_eq!(
            texts,
            (
                String::from("  01:23:45:67:89:AB:CD:EF"),
                String::from("01:23:45:67:89:ab:cd:ef*"),
                String::from(" 01:23:45:67:89:AB:CD:EF ")
            )
        );
    }

    /// A flag that would change the characters is refused by each trait, and nothing is written.
    #[test]
    fn formatting_traits_refuse_character_flags() {
        let identifier = Eui64::from_array(EUI_A);
        let mut out = String::new();

        let refused = [
            write!(out, "{identifier:.3}"),
            write!(out, "{identifier:#x}"),
            write!(out, "{identifier:+X}"),
            write!(out, "{identifier:030}"),
        ];

        assert_eq!(refused, [Err(fmt::Error); 4]);
        assert_eq!(out, "");
    }

    /// The text with sixteen distinct digits parses to its identifier in both letter cases: each pair lands in its
    /// byte.
    #[test]
    fn parse_places_each_pair_in_its_byte() {
        let parsed = ("01:23:45:67:89:AB:CD:EF".parse(), "01:23:45:67:89:ab:cd:ef".parse());

        let expected = Ok(Eui64::from_u64(EUI_DISTINCT));
        assert_eq!(parsed, (expected, expected));
    }

    /// A byte other than a colon at each of the seven separator offsets is refused.
    #[test]
    fn parse_each_separator_offset_is_checked() {
        for offset in [2, 5, 8, 11, 14, 17, 20] {
            let mut text = *b"00:11:22:33:44:55:66:77";
            text[offset] = b'-';

            let parsed = core::str::from_utf8(&text).map(str::parse::<Eui64>);

            assert_eq!(
                parsed.map(|result| result.map_err(|error| error.kind())),
                Ok(Err(ValueKind::Eui64))
            );
        }
    }

    /// One character short and one character long are refused; a refusal quotes the untrimmed text and names the
    /// type.
    #[test]
    fn parse_length_bounds_and_message() {
        let short = "00:11:22:33:44:55:66:7".parse::<Eui64>().map_err(|error| error.kind());
        let long = " 00:11:22:33:44:55:66:770"
            .parse::<Eui64>()
            .map_err(|error| error.to_string());

        assert_eq!(short, Err(ValueKind::Eui64));
        assert_eq!(
            long,
            Err(String::from("input ' 00:11:22:33:44:55:66:770' is not a valid EUI-64"))
        );
    }

    /// The four class answers in the order group, individual, locally administered, universal.
    const fn classes(identifier: Eui64) -> [bool; 4] {
        [
            identifier.is_group(),
            identifier.is_individual(),
            identifier.is_locally_administered(),
            identifier.is_universal(),
        ]
    }

    /// The classes evaluate in a `const`: all 64 bits set answer group and locally administered.
    #[test]
    fn classification_evaluates_in_const() {
        const ALL_ONES_CLASSES: [bool; 4] = classes(Eui64::from_u64(u64::MAX));

        assert_eq!(ALL_ONES_CLASSES, [true, false, true, false]);
    }

    /// Zero, the two class bits in the third byte (the first byte of the low 48 bits, where a MAC address keeps them)
    /// and in the last byte, and the bits next to them in the first byte (bits 2 and 7) leave the identifier
    /// individual and universal: only bits 0 and 1 of the first of the eight bytes count.
    #[test]
    fn classification_reads_only_bits_0_and_1_of_first_byte() {
        let identifiers = [
            Eui64::ZERO,
            Eui64::from_array([0, 0, 0x03, 0, 0, 0, 0, 0]),
            Eui64::from_array([0, 0, 0, 0, 0, 0, 0, 0x03]),
            Eui64::from_array([0x04, 0, 0, 0, 0, 0, 0, 0]),
            Eui64::from_array([0x80, 0, 0, 0, 0, 0, 0, 0]),
        ];

        let answers = identifiers.map(classes);

        assert_eq!(answers, [[false, true, false, true]; 5]);
    }
}

// endregion: Code tests
