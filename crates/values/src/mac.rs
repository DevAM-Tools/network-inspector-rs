// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The 48-bit IEEE 802 MAC address: its binary form of 6 bytes, its integer form of 48 bits, zero, and its text of six
//! hex pairs separated by colons, written and parsed.

use crate::bytes;
use crate::error::{LengthError, ParseError, RangeError, ValueKind};
use crate::hex::{self, HexCase};
use crate::parse;
use crate::text;
use core::fmt;
use core::str::FromStr;

/// Bits a MAC address uses: the low 48 bits of its integer form. Bits 48–63 stay zero.
const MAC_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

/// The I/G bit: bit 0 of the first byte, the first bit on the wire, which is bit 40 of the integer form. Set marks a
/// group (multicast) address, clear an individual (unicast) one. Mask and prefix of the group class at once (IEEE Std
/// 802 § 8, universal addresses and protocol identifiers).
///
/// Table: `docs/reference/values.md` § Classification. [`crate::Eui64`] keeps the same bit in its first byte.
const GROUP_BIT: u64 = 0x0000_0100_0000_0000;

/// The U/L bit: bit 1 of the first byte, bit 41 of the integer form. Set marks a locally administered address, clear a
/// universally administered one. Mask and prefix of the locally administered class at once (IEEE Std 802 § 8).
///
/// Table: `docs/reference/values.md` § Classification. [`crate::Eui64`] keeps the same bit in its first byte.
const LOCAL_BIT: u64 = 0x0000_0200_0000_0000;

/// The broadcast address `FF:FF:FF:FF:FF:FF`: all 48 bits set (IEEE Std 802 § 8). Its mask is [`MAC_MASK`], all 48
/// bits, so the class compare is exact.
const BROADCAST: u64 = MAC_MASK;

/// A 48-bit IEEE 802 MAC address, as Ethernet, Wi-Fi, and Bluetooth frames carry it.
///
/// Holds one `u64` whose low 48 bits are the six bytes in network byte order: the first byte on the wire is the most
/// significant of the 48. Equality, order, and hash are those of the integer, so addresses sort by their bytes from the
/// first to the last. The default is [`MacAddress::ZERO`].
///
/// Invariant: bits 48–63 of the integer are zero. [`MacAddress::try_from_u64`] refuses an integer with any of them set;
/// every other constructor fills only 48 bits.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`crate::Eui64`] — the 64-bit identifier of the same IEEE family; its first byte carries the same classification
///   bits (individual or group, universal or local).
/// - `bytes::read_array` (crate-private) — takes the six bytes of [`MacAddress::from_bytes`].
/// - [`LengthError`], [`RangeError`] — the refusals of too few bytes, a too-short text buffer, and a too-wide integer.
/// - [`ParseError`] — the refusal of invalid text in `FromStr`.
/// - [`HexCase`] — the letter case of the text, its only text option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct MacAddress(u64);

impl MacAddress {
    /// Length of the binary form in bytes.
    pub const BYTE_LEN: usize = 6;

    /// The address `00:00:00:00:00:00`, also the default.
    pub const ZERO: Self = Self(0);

    // region: Bytes

    /// Creates the address from its six bytes in network byte order. Every array is a valid address.
    #[inline]
    #[must_use]
    pub const fn from_array(bytes: [u8; 6]) -> Self {
        // Invariant: the two zero bytes in front keep bits 48–63 clear.
        let [b0, b1, b2, b3, b4, b5] = bytes;
        Self(u64::from_be_bytes([0, 0, b0, b1, b2, b3, b4, b5]))
    }

    /// Creates the address from the first 6 bytes of `bytes` in network byte order; the bytes behind them are ignored.
    ///
    /// `bytes` is untrusted: any length is valid input.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 6 when `bytes` holds fewer than 6 bytes.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::MacAddress;
    ///
    /// // An Ethernet frame starts with the destination address; the bytes behind it are ignored.
    /// let frame = [0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E, 0xFF];
    /// let destination = MacAddress::from_bytes(&frame)?;
    /// assert_eq!(destination.to_u64(), 0x001A_2B3C_4D5E);
    ///
    /// // Too few bytes are refused.
    /// assert!(MacAddress::from_bytes(&frame[..5]).is_err());
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, LengthError> {
        let head = bytes::read_array::<6>(bytes)?;
        Ok(Self::from_array(head))
    }

    /// Returns the six bytes of the address in network byte order.
    #[inline]
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 6] {
        // The two leading bytes are bits 48–63, zero by the type invariant.
        let [_, _, b0, b1, b2, b3, b4, b5] = self.0.to_be_bytes();
        [b0, b1, b2, b3, b4, b5]
    }

    /// Writes the six bytes of the address in network byte order into the first 6 bytes of `out` and returns 6, the
    /// number of bytes written. Bytes of `out` behind the first 6 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 6 when `out` is shorter than 6 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::MacAddress;
    ///
    /// // The source address sits at offset 6 of an Ethernet header.
    /// let mut header = [0u8; 14];
    /// let source = MacAddress::from_array([0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E]);
    /// let written = source.write_bytes(&mut header[6..])?;
    /// assert_eq!(written, 6);
    /// assert_eq!(header[6..12], [0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E]);
    ///
    /// // A buffer shorter than 6 bytes is refused and keeps its bytes.
    /// let mut short = [0u8; 5];
    /// assert!(source.write_bytes(&mut short).is_err());
    /// assert_eq!(short, [0u8; 5]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn write_bytes(self, out: &mut [u8]) -> Result<usize, LengthError> {
        bytes::write_array(self.to_bytes(), out)
    }

    // endregion: Bytes

    // region: Integer form

    /// Creates the address from its integer form: the six bytes in network byte order in the low 48 bits.
    ///
    /// `value` is untrusted: an integer with a bit above 48 set is refused, never cut to 48 bits.
    ///
    /// # Errors
    /// [`RangeError::IntegerTooWide`] with `bits` 48 when any of bits 48–63 of `value` is set.
    #[inline]
    pub const fn try_from_u64(value: u64) -> Result<Self, RangeError> {
        // Invariant: bits 48–63 stay zero; an integer with any of them set is refused, never cut.
        if value & !MAC_MASK != 0 {
            return Err(RangeError::IntegerTooWide { bits: 48 });
        }
        Ok(Self(value))
    }

    /// Returns the integer form: the six bytes in network byte order in the low 48 bits; bits 48–63 are zero.
    #[inline]
    #[must_use]
    pub const fn to_u64(self) -> u64 {
        self.0
    }

    /// Returns whether this is [`MacAddress::ZERO`], the address `00:00:00:00:00:00`.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    // endregion: Integer form

    // region: Classification

    /// Returns whether this is the broadcast address `FF:FF:FF:FF:FF:FF`, all 48 bits set. The broadcast address is
    /// also a group address and locally administered: the classes are independent tests.
    ///
    /// Cost: one mask and one compare of the integer form.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::MacAddress;
    ///
    /// let broadcast = MacAddress::from_array([0xFF; 6]);
    /// assert!(broadcast.is_broadcast() && broadcast.is_group() && broadcast.is_locally_administered());
    /// assert!(!MacAddress::from_array([0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE]).is_broadcast());
    /// ```
    ///
    /// # Related
    /// - [`MacAddress::is_group`] — holds for the broadcast address too.
    #[inline]
    #[must_use]
    pub const fn is_broadcast(self) -> bool {
        (self.0 & MAC_MASK) == BROADCAST
    }

    /// Returns whether this is a group (multicast) address: bit 0 of the first byte, the I/G bit, is set, as in
    /// `01:00:5E:00:00:01`. The opposite of [`MacAddress::is_individual`].
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_group(self) -> bool {
        (self.0 & GROUP_BIT) == GROUP_BIT
    }

    /// Returns whether this is an individual (unicast) address: bit 0 of the first byte, the I/G bit, is clear. The
    /// opposite of [`MacAddress::is_group`].
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_individual(self) -> bool {
        (self.0 & GROUP_BIT) == 0
    }

    /// Returns whether this address is locally administered: bit 1 of the first byte, the U/L bit, is set, as in
    /// `02:00:00:00:00:01`. The opposite of [`MacAddress::is_universal`].
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_locally_administered(self) -> bool {
        (self.0 & LOCAL_BIT) == LOCAL_BIT
    }

    /// Returns whether this address is universally administered (global): bit 1 of the first byte, the U/L bit, is
    /// clear, as in `00:1A:2B:3C:4D:5E`. The opposite of [`MacAddress::is_locally_administered`].
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_universal(self) -> bool {
        (self.0 & LOCAL_BIT) == 0
    }

    // endregion: Classification

    // region: Text

    /// Length of the text in characters, the same for both letter cases: six pairs and five colons.
    pub const MAX_TEXT_LEN: usize = 17;

    /// Returns the number of characters [`MacAddress::format_into`] writes for `case`: always
    /// [`MacAddress::MAX_TEXT_LEN`], 17.
    #[inline]
    #[must_use]
    pub const fn text_len(self, case: HexCase) -> usize {
        // Every hex digit is one character in both cases; the match keeps a new case from passing unseen.
        match case {
            HexCase::Upper | HexCase::Lower => Self::MAX_TEXT_LEN,
        }
    }

    /// Writes the text of the address into the front of `out` and returns that front as `&str`: the six bytes in
    /// network byte order as two hex digits each, in `case`, separated by colons, as in `00:1A:2B:3C:4D:5E`. The text
    /// is ASCII, so it is also the byte form; bytes of `out` behind the 17 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 17 when `out` is shorter than 17 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{HexCase, MacAddress};
    ///
    /// let mac = MacAddress::from_array([0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E]);
    /// let mut buffer = [0u8; MacAddress::MAX_TEXT_LEN];
    /// assert_eq!(mac.format_into(&mut buffer, HexCase::Upper)?, "00:1A:2B:3C:4D:5E");
    /// assert_eq!(mac.format_into(&mut buffer, HexCase::Lower)?, "00:1a:2b:3c:4d:5e");
    /// assert_eq!(&buffer, b"00:1a:2b:3c:4d:5e");
    ///
    /// // A buffer shorter than the text is refused and keeps its bytes.
    /// let mut short = [b'#'; 16];
    /// assert!(mac.format_into(&mut short, HexCase::Upper).is_err());
    /// assert_eq!(short, [b'#'; 16]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    pub fn format_into(self, out: &mut [u8], case: HexCase) -> Result<&str, LengthError> {
        let available = out.len();
        let Some(front) = out.first_chunk_mut::<{ Self::MAX_TEXT_LEN }>() else {
            return Err(LengthError::new(Self::MAX_TEXT_LEN, available));
        };
        let d = hex::digits(case);
        let [b0, b1, b2, b3, b4, b5] = self.to_bytes();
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

    /// Reads the address from `rest`, the trimmed text as ASCII bytes: six pairs of hex digits in either letter case
    /// separated by colons, as in `00:1a:2B:3c:4D:5e`. Returns `None` for any other bytes.
    ///
    /// # Related
    /// - [`MacAddress::format_into`] — writes the exact colon-separated layout this reads.
    fn parse_ascii(rest: &[u8]) -> Option<Self> {
        // Security: the fixed 17-byte pattern rejects wrong lengths and wrong separators in one check, so hostile text
        // costs no more than its trim and 6 constant-time table lookups.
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
        Some(Self::from_array([b0, b1, b2, b3, b4, b5]))
    }

    // endregion: Parse
}

// region: Conversions

/// Same as [`MacAddress::from_array`].
impl From<[u8; 6]> for MacAddress {
    #[inline]
    fn from(bytes: [u8; 6]) -> Self {
        Self::from_array(bytes)
    }
}

/// Same as [`MacAddress::to_bytes`].
impl From<MacAddress> for [u8; 6] {
    #[inline]
    fn from(address: MacAddress) -> Self {
        address.to_bytes()
    }
}

/// Same as [`MacAddress::try_from_u64`]: an integer with a bit above 48 set is refused.
impl TryFrom<u64> for MacAddress {
    type Error = RangeError;

    #[inline]
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        Self::try_from_u64(value)
    }
}

/// Same as [`MacAddress::to_u64`].
impl From<MacAddress> for u64 {
    #[inline]
    fn from(address: MacAddress) -> Self {
        address.to_u64()
    }
}

// endregion: Conversions

// region: Formatting

/// Writes the text in upper case, as in `00:1A:2B:3C:4D:5E`; width, fill, and alignment pad it.
///
/// Refuses precision, `+`, `-`, `#`, and `0` with [`fmt::Error`] before writing: they would change the characters.
impl fmt::Display for MacAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Upper)
    }
}

/// `{:x}`: writes the text in lower case, as in `00:1a:2b:3c:4d:5e`; the same flag rules as `Display`.
impl fmt::LowerHex for MacAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Lower)
    }
}

/// `{:X}`: writes the text in upper case, the same as `Display`.
impl fmt::UpperHex for MacAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Upper)
    }
}

// endregion: Formatting

// region: Parse

/// Parses the text of a MAC address: six pairs of hex digits in either letter case separated by colons, as in
/// `00:1A:2B:3C:4D:5E`. Space, tab, carriage return, and line feed around the text are ignored.
///
/// Every other spelling is refused: hyphens, dots, no separators, a pair of one digit, any other character or white
/// space. Cost: the trim, then at most 17 bytes; no allocation.
///
/// # Errors
/// [`ParseError`] of [`ValueKind::MacAddress`] for any other text; it quotes `text` as given.
///
/// # Examples
/// ```
/// use network_inspector_values::MacAddress;
///
/// let mac: MacAddress = " 00:1a:2b:3c:4d:5e\r\n".parse()?;
/// assert_eq!(mac.to_string(), "00:1A:2B:3C:4D:5E");
///
/// let refusal = "00-1A-2B-3C-4D-5E".parse::<MacAddress>().unwrap_err();
/// assert_eq!(refusal.to_string(), "input '00-1A-2B-3C-4D-5E' is not a valid MAC address");
/// # Ok::<(), network_inspector_values::ParseError>(())
/// ```
impl FromStr for MacAddress {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // The refusal quotes the untrimmed text, so the caller sees what was given; it is built only on refusal.
        Self::parse_ascii(parse::trim_bytes(text)).ok_or_else(|| ParseError::new(ValueKind::MacAddress, text))
    }
}

// endregion: Parse

// region: Code tests

/// Code tests of every member: byte order of both forms, zero, the 48-bit check, the standard conversions, the text
/// length, a short buffer, the pair order, the formatting traits with their flag rules, the parser's length bounds,
/// separators, digits, trim, and refusal, and the class bits in a `const` and next to their place.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::MacAddress;
    use crate::error::{RangeError, ValueKind};
    use crate::hex::HexCase;
    use core::fmt::{self, Write};
    use std::format;
    use std::string::{String, ToString};

    /// An address whose twelve hex digits all differ, so a swapped pair or nibble shows in the text.
    const MAC_DISTINCT: [u8; 6] = [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB];

    /// Fixture `mac-a` of `docs/reference/fixtures.md` § Values.
    const MAC_A: [u8; 6] = [0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E];

    /// The constant length equals the length of the array the address writes.
    #[test]
    fn byte_len_equals_binary_form_length() {
        let lengths = (MacAddress::BYTE_LEN, MacAddress::ZERO.to_bytes().len());

        assert_eq!(lengths, (6, 6));
    }

    /// Zero is the default, has integer 0 and six zero bytes, and tests as zero.
    #[test]
    fn zero_is_default_with_zero_integer_and_bytes() {
        let zero = MacAddress::ZERO;

        let facts = (
            zero == MacAddress::default(),
            zero.to_u64(),
            zero.to_bytes(),
            zero.is_zero(),
        );

        assert_eq!(facts, (true, 0, [0; 6], true));
    }

    /// The first byte is the most significant of the 48 bits; bits 48–63 stay zero even when the first byte is FF.
    #[test]
    fn from_array_first_byte_is_most_significant() {
        let fixture = MacAddress::from_array(MAC_A);
        let top = MacAddress::from_array([0xFF, 0, 0, 0, 0, 0]);

        let integers = (fixture.to_u64(), top.to_u64());

        assert_eq!(integers, (0x001A_2B3C_4D5E, 0xFF00_0000_0000));
    }

    /// The bytes read back are the bytes the address was created from.
    #[test]
    fn to_bytes_returns_creation_bytes() {
        let address = MacAddress::from_array(MAC_A);

        let bytes = address.to_bytes();

        assert_eq!(bytes, MAC_A);
    }

    /// Exactly 6 bytes and 7 bytes both create the fixture address; the seventh byte is ignored.
    #[test]
    fn from_bytes_exact_and_longer_create_address() {
        let longer = [0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E, 0xFF];

        let created = (MacAddress::from_bytes(&MAC_A), MacAddress::from_bytes(&longer));

        let expected = Ok(MacAddress::from_array(MAC_A));
        assert_eq!(created, (expected, expected));
    }

    /// The widest 48-bit integer is accepted and reads back unchanged.
    #[test]
    fn try_from_u64_48_bits_is_accepted() {
        let address = MacAddress::try_from_u64(0xFFFF_FFFF_FFFF);

        let read_back = address.map(|accepted| (accepted.to_u64(), accepted.to_bytes()));

        assert_eq!(read_back, Ok((0xFFFF_FFFF_FFFF, [0xFF; 6])));
    }

    /// An integer with bit 48 set, and one with every bit set, are refused as wider than 48 bits.
    #[test]
    fn try_from_u64_bit_48_or_above_is_refused() {
        let refused = (
            MacAddress::try_from_u64(0x1_0000_0000_0000),
            MacAddress::try_from_u64(u64::MAX),
        );

        let error = Err(RangeError::IntegerTooWide { bits: 48 });
        assert_eq!(refused, (error, error));
    }

    /// An address with only its lowest or only its highest bit set is not zero.
    #[test]
    fn is_zero_single_bit_set_is_false() {
        let lowest = MacAddress::from_array([0, 0, 0, 0, 0, 0x01]);
        let highest = MacAddress::from_array([0x80, 0, 0, 0, 0, 0]);

        let zero = (lowest.is_zero(), highest.is_zero());

        assert_eq!(zero, (false, false));
    }

    /// Addresses order by their first differing byte: the first byte outweighs all later ones.
    #[test]
    fn order_first_byte_outweighs_later_bytes() {
        let low = MacAddress::from_array([0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        let high = MacAddress::from_array([0x01, 0, 0, 0, 0, 0]);

        let ordered = low < high;

        assert!(ordered);
    }

    /// The standard conversions give the same results as the inherent calls, including the refusal.
    #[test]
    fn conversions_match_inherent_calls() {
        let address = MacAddress::from(MAC_A);

        let bytes: [u8; 6] = address.into();
        let integer: u64 = address.into();
        let from_integer = MacAddress::try_from(0x001A_2B3C_4D5E_u64);
        let too_wide = MacAddress::try_from(0x1_0000_0000_0000_u64);

        assert_eq!((bytes, integer), (MAC_A, 0x001A_2B3C_4D5E));
        assert_eq!(
            (from_integer, too_wide),
            (Ok(address), Err(RangeError::IntegerTooWide { bits: 48 }))
        );
    }

    /// The text length is 17 in both cases and equals the constant.
    #[test]
    fn text_len_is_max_text_len_in_both_cases() {
        let address = MacAddress::from_array(MAC_A);

        let lengths = (address.text_len(HexCase::Upper), address.text_len(HexCase::Lower));

        assert_eq!(lengths, (17, 17));
        assert_eq!(MacAddress::MAX_TEXT_LEN, 17);
    }

    /// Each byte becomes its own pair in order, high nibble first, in the case asked for.
    #[test]
    fn format_into_writes_pairs_in_byte_order() {
        let address = MacAddress::from_array(MAC_DISTINCT);
        let mut upper = [0u8; 17];
        let mut lower = [0u8; 17];

        let texts = (
            address.format_into(&mut upper, HexCase::Upper),
            address.format_into(&mut lower, HexCase::Lower),
        );

        assert_eq!(texts, (Ok("01:23:45:67:89:AB"), Ok("01:23:45:67:89:ab")));
    }

    /// A buffer one byte short, and an empty one, are refused with both lengths and stay unchanged.
    #[test]
    fn format_into_short_buffer_is_refused_and_writes_nothing() {
        let address = MacAddress::from_array(MAC_A);
        let mut short = [b'#'; 16];

        let lengths = address
            .format_into(&mut short, HexCase::Upper)
            .map(str::len)
            .map_err(|error| (error.needed(), error.available()));
        let empty = address
            .format_into(&mut [], HexCase::Lower)
            .map_err(|error| (error.needed(), error.available()));

        assert_eq!((lengths, short), (Err((17, 16)), [b'#'; 16]));
        assert_eq!(empty, Err((17, 0)));
    }

    /// `{:X}` writes upper case like `{}`, and `{:x}` lower case.
    #[test]
    fn hex_traits_pick_the_case() {
        let address = MacAddress::from_array(MAC_DISTINCT);

        let texts = (format!("{address}"), format!("{address:X}"), format!("{address:x}"));

        assert_eq!(
            texts,
            (
                String::from("01:23:45:67:89:AB"),
                String::from("01:23:45:67:89:AB"),
                String::from("01:23:45:67:89:ab")
            )
        );
    }

    /// Width, fill, and alignment pad the text of each trait.
    #[test]
    fn formatting_traits_pad_by_width() {
        let address = MacAddress::from_array(MAC_A);

        let texts = (
            format!("{address:>19}"),
            format!("{address:*<18x}"),
            format!("{address:^19X}"),
        );

        assert_eq!(
            texts,
            (
                String::from("  00:1A:2B:3C:4D:5E"),
                String::from("00:1a:2b:3c:4d:5e*"),
                String::from(" 00:1A:2B:3C:4D:5E ")
            )
        );
    }

    /// A flag that would change the characters is refused by each trait, and nothing is written.
    #[test]
    fn formatting_traits_refuse_character_flags() {
        let address = MacAddress::from_array(MAC_A);
        let mut out = String::new();

        let refused = [
            write!(out, "{address:.3}"),
            write!(out, "{address:#x}"),
            write!(out, "{address:+X}"),
            write!(out, "{address:020}"),
        ];

        assert_eq!(refused, [Err(fmt::Error); 4]);
        assert_eq!(out, "");
    }

    /// The text with twelve distinct digits parses to its address in both letter cases: each pair lands in its byte.
    #[test]
    fn parse_places_each_pair_in_its_byte() {
        let parsed = ("01:23:45:67:89:AB".parse(), "01:23:45:67:89:ab".parse());

        let expected = Ok(MacAddress::from_array(MAC_DISTINCT));
        assert_eq!(parsed, (expected, expected));
    }

    /// A byte other than a colon at each of the five separator offsets is refused.
    #[test]
    fn parse_each_separator_offset_is_checked() {
        for offset in [2, 5, 8, 11, 14] {
            let mut text = *b"00:1A:2B:3C:4D:5E";
            text[offset] = b'.';

            let parsed = core::str::from_utf8(&text).map(str::parse::<MacAddress>);

            assert_eq!(
                parsed.map(|result| result.map_err(|error| error.kind())),
                Ok(Err(ValueKind::MacAddress))
            );
        }
    }

    /// A text of 17 bytes with a two-byte character in the last pair is refused at the digit, not read as two bytes.
    #[test]
    fn parse_non_ascii_byte_is_refused() {
        let parsed = "00:1A:2B:3C:4D:\u{E9}".parse::<MacAddress>();

        assert_eq!(parsed.map_err(|error| error.kind()), Err(ValueKind::MacAddress));
    }

    /// Tab, carriage return, and line feed around the text are ignored; a refusal quotes the untrimmed text with its
    /// line feed replaced.
    #[test]
    fn parse_trims_around_and_quotes_untrimmed_text() {
        let trimmed = "\t00:1A:2B:3C:4D:5E\r\n".parse::<MacAddress>();
        let refused = " 00-1A-2B-3C-4D-5E\n".parse::<MacAddress>();

        assert_eq!(trimmed, Ok(MacAddress::from_array(MAC_A)));
        assert_eq!(
            refused.map_err(|error| error.to_string()),
            Err(String::from(
                "input ' 00-1A-2B-3C-4D-5E\u{FFFD}' is not a valid MAC address"
            ))
        );
    }

    /// The five class answers in the order broadcast, group, individual, locally administered, universal.
    const fn classes(address: MacAddress) -> [bool; 5] {
        [
            address.is_broadcast(),
            address.is_group(),
            address.is_individual(),
            address.is_locally_administered(),
            address.is_universal(),
        ]
    }

    /// The classes evaluate in a `const`: the broadcast address answers broadcast, group, and locally administered.
    #[test]
    fn classification_evaluates_in_const() {
        const BROADCAST_CLASSES: [bool; 5] = classes(MacAddress::from_array([0xFF; 6]));

        assert_eq!(BROADCAST_CLASSES, [true, true, false, true, false]);
    }

    /// Zero, the two class bits in the last byte, and the bits next to them in the first byte (bits 2 and 7) leave
    /// the address individual and universal: only bits 0 and 1 of the first byte count.
    #[test]
    fn classification_reads_only_bits_0_and_1_of_first_byte() {
        let addresses = [
            MacAddress::ZERO,
            MacAddress::from_array([0, 0, 0, 0, 0, 0x03]),
            MacAddress::from_array([0x04, 0, 0, 0, 0, 0]),
            MacAddress::from_array([0x80, 0, 0, 0, 0, 0]),
            MacAddress::from_array([0xFC, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
        ];

        let answers = addresses.map(classes);

        assert_eq!(answers, [[false, false, true, false, true]; 5]);
    }
}

// endregion: Code tests
