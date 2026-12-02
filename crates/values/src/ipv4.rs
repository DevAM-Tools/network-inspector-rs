// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The IPv4 address: its binary form of 4 bytes, its integer form of 32 bits, zero, and its text in dotted decimal,
//! written and parsed.

use crate::bytes;
use crate::error::{LengthError, ParseError, ValueKind};
use crate::parse;
use crate::text;
use core::fmt;
use core::str::FromStr;

// region: Class prefixes

// Each class is one prefix: an address is in it when its integer form, masked to the prefix length, equals the prefix.
// Table: `docs/reference/values.md` § Classification; sources: `docs/domain/network-identifiers.md` § IPv4.

/// Prefix of the private range 10.0.0.0/8 (RFC 1918 § 3).
const PRIVATE_10_PREFIX: u32 = 0x0A00_0000;
/// Mask of the /8 prefix of 10.0.0.0/8 (RFC 1918 § 3): the first byte.
const PRIVATE_10_MASK: u32 = 0xFF00_0000;
/// Prefix of the private range 172.16.0.0/12 (RFC 1918 § 3).
const PRIVATE_172_PREFIX: u32 = 0xAC10_0000;
/// Mask of the /12 prefix of 172.16.0.0/12 (RFC 1918 § 3): the first byte and the high nibble of the second.
const PRIVATE_172_MASK: u32 = 0xFFF0_0000;
/// Prefix of the private range 192.168.0.0/16 (RFC 1918 § 3).
const PRIVATE_192_PREFIX: u32 = 0xC0A8_0000;
/// Mask of the /16 prefix of 192.168.0.0/16 (RFC 1918 § 3): the first two bytes.
const PRIVATE_192_MASK: u32 = 0xFFFF_0000;
/// Prefix of the loopback range 127.0.0.0/8 (RFC 1122 § 3.2.1.3).
const LOOPBACK_PREFIX: u32 = 0x7F00_0000;
/// Mask of the /8 prefix of 127.0.0.0/8 (RFC 1122 § 3.2.1.3): the first byte.
const LOOPBACK_MASK: u32 = 0xFF00_0000;
/// Prefix of the multicast range 224.0.0.0/4 (RFC 5771).
const MULTICAST_PREFIX: u32 = 0xE000_0000;
/// Mask of the /4 prefix of 224.0.0.0/4 (RFC 5771): the high nibble of the first byte.
const MULTICAST_MASK: u32 = 0xF000_0000;
/// Prefix of the link-local range 169.254.0.0/16 (RFC 3927).
const LINK_LOCAL_PREFIX: u32 = 0xA9FE_0000;
/// Mask of the /16 prefix of 169.254.0.0/16 (RFC 3927): the first two bytes.
const LINK_LOCAL_MASK: u32 = 0xFFFF_0000;
/// The limited broadcast address 255.255.255.255 (RFC 919, RFC 922): the prefix is the whole address and its mask all
/// 32 bits, so the class compare is exact and a directed broadcast such as 192.168.1.255 is not in it.
const BROADCAST: u32 = 0xFFFF_FFFF;

// endregion: Class prefixes

/// Returns the number of decimal digits of `octet` without leading zeros: 1 up to 9, 2 from 10 to 99, 3 from 100.
///
/// # Related
/// - [`write_octet`] — writes the same digits; both must agree, or `text_len` and `format_into` differ.
const fn decimal_len(octet: u8) -> usize {
    match octet {
        0..=9 => 1,
        10..=99 => 2,
        _ => 3,
    }
}

/// Writes the decimal digits of `octet` without leading zeros into `out` from offset `at` using [`text::dec2`] with
/// zero integer divisions, and returns the offset behind the last digit.
///
/// Omitted validation: the caller passes an `at` that leaves room for [`decimal_len`] digits; a digit that would fall
/// behind the end of `out` is skipped instead of panicking, and no caller reaches that case.
fn write_octet(out: &mut [u8], at: usize, octet: u8) -> usize {
    // Perf: branch on 1, 2, or 3 digits and read the two low digits from `text::dec2`; zero divisions.
    if octet < 10 {
        if let Some(slot) = out.get_mut(at) {
            *slot = b'0' + octet;
        }
        at + 1
    } else if octet < 100 {
        let pair = text::dec2(usize::from(octet));
        if let Some(dst) = out.get_mut(at..).and_then(<[u8]>::first_chunk_mut::<2>) {
            *dst = pair;
        }
        at + 2
    } else {
        let (hundreds, rem) = if octet >= 200 {
            (b'2', octet - 200)
        } else {
            (b'1', octet - 100)
        };
        let [tens, ones] = text::dec2(usize::from(rem));
        if let Some(dst) = out.get_mut(at..).and_then(<[u8]>::first_chunk_mut::<3>) {
            *dst = [hundreds, tens, ones];
        }
        at + 3
    }
}

/// An IPv4 address (RFC 791), as the source and destination fields of an IPv4 header carry it.
///
/// Holds one `u32` whose bytes in network byte order are the four bytes on the wire: the first byte is the most
/// significant, so 192.168.1.10 is `0xC0A8_010A`. Equality, order, and hash are those of the integer, so 10.0.0.2 sorts
/// before 10.0.0.10. The default is [`Ipv4Address::ZERO`]. Every `u32` is a valid address.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`crate::Ipv6Address`] — the other IP version; an IPv4-mapped IPv6 address `::FFFF:a.b.c.d` embeds an IPv4 address
///   in its last four bytes (RFC 4291 § 2.5.5.2).
/// - `bytes::read_array` (crate-private) — takes the four bytes of [`Ipv4Address::from_bytes`].
/// - [`LengthError`] — the refusal of too few bytes or a too-short text buffer.
/// - [`ParseError`] — the refusal of invalid text in `FromStr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Ipv4Address(u32);

impl Ipv4Address {
    /// Length of the binary form in bytes.
    pub const BYTE_LEN: usize = 4;

    /// The address 0.0.0.0, also the default.
    pub const ZERO: Self = Self(0);

    // region: Bytes

    /// Creates the address from its four bytes in network byte order. Every array is a valid address.
    #[inline]
    #[must_use]
    pub const fn from_array(bytes: [u8; 4]) -> Self {
        Self(u32::from_be_bytes(bytes))
    }

    /// Creates the address from the first 4 bytes of `bytes` in network byte order; the bytes behind them are ignored.
    ///
    /// `bytes` is untrusted: any length is valid input.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 4 when `bytes` holds fewer than 4 bytes.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Ipv4Address;
    ///
    /// // The source address sits at offset 12 of an IPv4 header; the destination behind it is ignored.
    /// let header = [
    ///     0x45, 0x00, 0x00, 0x14, 0x00, 0x01, 0x40, 0x00, 0x40, 0x06, 0x00, 0x00,
    ///     0xC0, 0xA8, 0x01, 0x0A, 0x0A, 0x00, 0x00, 0x01,
    /// ];
    /// let source = Ipv4Address::from_bytes(&header[12..])?;
    /// assert_eq!(source.to_u32(), 0xC0A8_010A);
    ///
    /// // Too few bytes are refused.
    /// assert!(Ipv4Address::from_bytes(&header[17..]).is_err());
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, LengthError> {
        let head = bytes::read_array::<4>(bytes)?;
        Ok(Self::from_array(head))
    }

    /// Returns the four bytes of the address in network byte order.
    #[inline]
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 4] {
        self.0.to_be_bytes()
    }

    /// Writes the four bytes of the address in network byte order into the first 4 bytes of `out` and returns 4, the
    /// number of bytes written. Bytes of `out` behind the first 4 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 4 when `out` is shorter than 4 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Ipv4Address;
    ///
    /// // The source address goes to offset 12 of an IPv4 header.
    /// let mut header = [0u8; 20];
    /// let written = Ipv4Address::from_u32(0xC0A8_010A).write_bytes(&mut header[12..])?;
    /// assert_eq!(written, 4);
    /// assert_eq!(header[12..16], [0xC0, 0xA8, 0x01, 0x0A]);
    ///
    /// // A buffer shorter than 4 bytes is refused and keeps its bytes.
    /// let mut short = [0u8; 3];
    /// assert!(Ipv4Address::from_u32(0xC0A8_010A).write_bytes(&mut short).is_err());
    /// assert_eq!(short, [0u8; 3]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn write_bytes(self, out: &mut [u8]) -> Result<usize, LengthError> {
        bytes::write_array(self.to_bytes(), out)
    }

    // endregion: Bytes

    // region: Integer form

    /// Creates the address from its integer form: the four bytes in network byte order. Every `u32` is valid.
    #[inline]
    #[must_use]
    pub const fn from_u32(value: u32) -> Self {
        Self(value)
    }

    /// Returns the integer form: the four bytes in network byte order, so 192.168.1.10 is `0xC0A8_010A`.
    #[inline]
    #[must_use]
    pub const fn to_u32(self) -> u32 {
        self.0
    }

    /// Returns whether this is [`Ipv4Address::ZERO`], the address 0.0.0.0.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    // endregion: Integer form

    // region: Classification

    /// Returns whether the address lies in a private range: 10.0.0.0/8, 172.16.0.0/12, or 192.168.0.0/16 (RFC 1918
    /// § 3), as in 192.168.1.10. 172.32.0.0 is outside.
    ///
    /// Cost: three masks and compares of the integer form, one per range.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Ipv4Address;
    ///
    /// assert!(Ipv4Address::from_array([172, 31, 255, 255]).is_private());
    /// assert!(!Ipv4Address::from_array([172, 32, 0, 0]).is_private());
    /// assert!(Ipv4Address::from_array([127, 0, 0, 1]).is_loopback());
    /// ```
    #[inline]
    #[must_use]
    pub const fn is_private(self) -> bool {
        (self.0 & PRIVATE_10_MASK) == PRIVATE_10_PREFIX
            || (self.0 & PRIVATE_172_MASK) == PRIVATE_172_PREFIX
            || (self.0 & PRIVATE_192_MASK) == PRIVATE_192_PREFIX
    }

    /// Returns whether the address lies in the loopback range 127.0.0.0/8 (RFC 1122 § 3.2.1.3), as in 127.0.0.1.
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_loopback(self) -> bool {
        (self.0 & LOOPBACK_MASK) == LOOPBACK_PREFIX
    }

    /// Returns whether the address lies in the multicast range 224.0.0.0/4 (RFC 5771), 224.0.0.0 to 239.255.255.255.
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_multicast(self) -> bool {
        (self.0 & MULTICAST_MASK) == MULTICAST_PREFIX
    }

    /// Returns whether the address lies in the link-local range 169.254.0.0/16 (RFC 3927), as in 169.254.1.1.
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_link_local(self) -> bool {
        (self.0 & LINK_LOCAL_MASK) == LINK_LOCAL_PREFIX
    }

    /// Returns whether this is the limited broadcast address 255.255.255.255 (RFC 919, RFC 922). A directed broadcast
    /// of a subnet, such as 192.168.1.255, is not: telling it needs the subnet mask, which the address does not carry.
    ///
    /// Cost: one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_broadcast(self) -> bool {
        self.0 == BROADCAST
    }

    // endregion: Classification

    // region: Text

    /// Length of the longest text in characters, `255.255.255.255`: four octets of three digits and three dots. A
    /// buffer of this length holds the text of every address.
    pub const MAX_TEXT_LEN: usize = 15;

    /// Returns the number of characters [`Ipv4Address::format_into`] writes for this address: the digits of the four
    /// octets (1 to 3 each) plus the three dots, so 7 for `0.0.0.0` to 15 for `255.255.255.255`.
    ///
    /// The text has no option, so the call takes none.
    #[inline]
    #[must_use]
    pub const fn text_len(self) -> usize {
        // Three dots plus the digits of each octet; the sum is at most 15, so it cannot overflow.
        let [b0, b1, b2, b3] = self.to_bytes();
        3 + decimal_len(b0) + decimal_len(b1) + decimal_len(b2) + decimal_len(b3)
    }

    /// Writes the text of the address into the front of `out` and returns that front as `&str`: the four bytes in
    /// network byte order as decimal numbers without leading zeros, separated by dots, as in `192.168.1.10`. The text
    /// is ASCII, so it is also the byte form; bytes of `out` behind the text stay unchanged.
    ///
    /// The text has no option: the call takes none, so a letter case, a format letter, or any other option does not
    /// build.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` = [`Ipv4Address::text_len`] when `out` is shorter than the text; `out` is then
    /// left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Ipv4Address;
    ///
    /// let address = Ipv4Address::from_array([0xC0, 0xA8, 0x01, 0x0A]);
    /// let mut buffer = [0u8; Ipv4Address::MAX_TEXT_LEN];
    /// assert_eq!(address.format_into(&mut buffer)?, "192.168.1.10");
    /// assert_eq!(address.text_len(), 12);
    ///
    /// // A buffer shorter than the text is refused and keeps its bytes.
    /// let mut short = [b'#'; 11];
    /// assert!(address.format_into(&mut short).is_err());
    /// assert_eq!(short, [b'#'; 11]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    pub fn format_into(self, out: &mut [u8]) -> Result<&str, LengthError> {
        // Reserve the exact length up front so a short `out` is refused untouched and valid buffers take zero copies.
        let octets = self.to_bytes();
        let needed =
            3 + decimal_len(octets[0]) + decimal_len(octets[1]) + decimal_len(octets[2]) + decimal_len(octets[3]);
        let front = text::take_buffer(out, needed)?;
        let mut at = write_octet(front, 0, octets[0]);
        for octet in &octets[1..] {
            if let Some(dot) = front.get_mut(at) {
                *dot = b'.';
            }
            at = write_octet(front, at + 1, *octet);
        }
        Ok(text::ascii_str(front))
    }

    // endregion: Text

    // region: Parse

    /// Length of the shortest text in characters, `0.0.0.0`: four octets of one digit and three dots.
    const MIN_TEXT_LEN: usize = 7;

    /// Reads the address from `rest`, the trimmed text as ASCII bytes: exactly four decimal octets separated by dots,
    /// each 0 to 255 with 1 to 3 digits and no leading zero except `0` itself, as in `192.168.1.10`. Returns `None`
    /// for any other bytes.
    ///
    /// # Related
    /// - [`Ipv4Address::format_into`] — writes the text this reads.
    fn parse_ascii(rest: &[u8]) -> Option<Self> {
        // Security: the length is checked before any character, so a hostile text costs no more than its trim and a
        // single pass of at most 15 bytes.
        if !(Self::MIN_TEXT_LEN..=Self::MAX_TEXT_LEN).contains(&rest.len()) {
            return None;
        }

        // Perf: single pass over `rest` — accumulate each octet directly without `split` scanning each byte twice.
        let mut octets = [0u8; 4];
        let mut index: usize = 0;
        let mut value: u16 = 0;
        let mut digits: u8 = 0;
        for &byte in rest {
            if byte == b'.' {
                if digits == 0 || index == 3 || value > 255 {
                    return None;
                }
                octets[index] = value as u8;
                index += 1;
                value = 0;
                digits = 0;
            } else if byte.is_ascii_digit() {
                // Leading zeros (`00`, `01`) are refused so `010` is never read as decimal 10 here and octal 8
                // elsewhere; a fourth digit is refused immediately so `value` stays below 1,000.
                if (digits == 1 && value == 0) || digits == 3 {
                    return None;
                }
                value = value * 10 + u16::from(byte - b'0');
                digits += 1;
            } else {
                return None;
            }
        }
        if index != 3 || digits == 0 || value > 255 {
            return None;
        }
        octets[3] = value as u8;
        Some(Self::from_array(octets))
    }

    // endregion: Parse
}

// region: Conversions

/// Same as [`Ipv4Address::from_array`].
impl From<[u8; 4]> for Ipv4Address {
    #[inline]
    fn from(bytes: [u8; 4]) -> Self {
        Self::from_array(bytes)
    }
}

/// Same as [`Ipv4Address::to_bytes`].
impl From<Ipv4Address> for [u8; 4] {
    #[inline]
    fn from(address: Ipv4Address) -> Self {
        address.to_bytes()
    }
}

/// Same as [`Ipv4Address::from_u32`].
impl From<u32> for Ipv4Address {
    #[inline]
    fn from(value: u32) -> Self {
        Self::from_u32(value)
    }
}

/// Same as [`Ipv4Address::to_u32`].
impl From<Ipv4Address> for u32 {
    #[inline]
    fn from(address: Ipv4Address) -> Self {
        address.to_u32()
    }
}

// endregion: Conversions

// region: Formatting

/// Writes the text in dotted decimal, as in `192.168.1.10`; width, fill, and alignment pad it.
///
/// Refuses precision, `+`, `-`, `#`, and `0` with [`fmt::Error`] before writing: they would change the characters.
/// The address has no hex form, so `{:x}` and `{:X}` do not build.
impl fmt::Display for Ipv4Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        text::check_flags(formatter)?;
        // A stack buffer of MAX_TEXT_LEN always holds the text; the unreachable refusal maps to `fmt::Error`, not to a
        // panic.
        let mut stack = [0u8; Self::MAX_TEXT_LEN];
        let Ok(text) = self.format_into(&mut stack) else {
            return Err(fmt::Error);
        };
        formatter.pad(text)
    }
}

// endregion: Formatting

// region: Parse

/// Parses the dotted decimal text of an IPv4 address: exactly four octets 0 to 255 separated by dots, each with 1 to 3
/// digits and no leading zero except `0` itself, as in `192.168.1.10`. Space, tab, carriage return, and line feed
/// around the text are ignored.
///
/// Every other spelling is refused: a leading zero (`010`), a sign, hex, a single integer, fewer or more than four
/// octets, any other character or white space. Cost: the trim, then at most 15 bytes; no allocation.
///
/// # Errors
/// [`ParseError`] of [`ValueKind::Ipv4Address`] for any other text; it quotes `text` as given.
///
/// # Examples
/// ```
/// use network_inspector_values::Ipv4Address;
///
/// let address: Ipv4Address = " 192.168.1.10\r\n".parse()?;
/// assert_eq!(address.to_u32(), 0xC0A8_010A);
///
/// let refusal = "192.168.001.010".parse::<Ipv4Address>().unwrap_err();
/// assert_eq!(refusal.to_string(), "input '192.168.001.010' is not a valid IPv4 address");
/// # Ok::<(), network_inspector_values::ParseError>(())
/// ```
impl FromStr for Ipv4Address {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // The refusal quotes the untrimmed text, so the caller sees what was given; it is built only on refusal.
        Self::parse_ascii(parse::trim_bytes(text)).ok_or_else(|| ParseError::new(ValueKind::Ipv4Address, text))
    }
}

// endregion: Parse

// region: Code tests

/// Code tests of every member: byte order of both forms, zero, the widest integer, the standard conversions, the
/// digit count of each octet in the text and its length, short buffers, `Display` with its flag rules, the parser's
/// length bounds, octet shapes, and refusal, and the classes in a `const` and of zero.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::{Ipv4Address, decimal_len};
    use crate::error::ValueKind;
    use core::fmt::{self, Write};
    use std::format;
    use std::string::{String, ToString};

    /// Fixture `ipv4-a` of `docs/reference/fixtures.md` § Values.
    const IPV4_A: [u8; 4] = [0xC0, 0xA8, 0x01, 0x0A];

    /// The constant length equals the length of the array the address writes.
    #[test]
    fn byte_len_equals_binary_form_length() {
        let lengths = (Ipv4Address::BYTE_LEN, Ipv4Address::ZERO.to_bytes().len());

        assert_eq!(lengths, (4, 4));
    }

    /// Zero is the default, has integer 0 and four zero bytes, and tests as zero.
    #[test]
    fn zero_is_default_with_zero_integer_and_bytes() {
        let zero = Ipv4Address::ZERO;

        let facts = (
            zero == Ipv4Address::default(),
            zero.to_u32(),
            zero.to_bytes(),
            zero.is_zero(),
        );

        assert_eq!(facts, (true, 0, [0; 4], true));
    }

    /// The first byte is the most significant of the integer, and the bytes read back are the creation bytes.
    #[test]
    fn from_array_first_byte_is_most_significant() {
        let address = Ipv4Address::from_array(IPV4_A);

        let forms = (address.to_u32(), address.to_bytes());

        assert_eq!(forms, (0xC0A8_010A, IPV4_A));
    }

    /// Exactly 4 bytes and 5 bytes both create the fixture address; the fifth byte is ignored.
    #[test]
    fn from_bytes_exact_and_longer_create_address() {
        let longer = [0xC0, 0xA8, 0x01, 0x0A, 0xFF];

        let created = (Ipv4Address::from_bytes(&IPV4_A), Ipv4Address::from_bytes(&longer));

        let expected = Ok(Ipv4Address::from_array(IPV4_A));
        assert_eq!(created, (expected, expected));
    }

    /// The widest integer keeps its top bit: it reads back unchanged and writes four FF bytes.
    #[test]
    fn from_u32_widest_reads_back_unchanged() {
        let address = Ipv4Address::from_u32(u32::MAX);

        let forms = (address.to_u32(), address.to_bytes());

        assert_eq!(forms, (u32::MAX, [0xFF; 4]));
    }

    /// An address with only its lowest or only its highest bit set is not zero.
    #[test]
    fn is_zero_single_bit_set_is_false() {
        let zero = (
            Ipv4Address::from_u32(1).is_zero(),
            Ipv4Address::from_u32(1 << 31).is_zero(),
        );

        assert_eq!(zero, (false, false));
    }

    /// The standard conversions give the same results as the inherent calls.
    #[test]
    fn conversions_match_inherent_calls() {
        let address = Ipv4Address::from(IPV4_A);

        let bytes: [u8; 4] = address.into();
        let integer: u32 = address.into();
        let from_integer = Ipv4Address::from(0xC0A8_010A_u32);

        assert_eq!((bytes, integer, from_integer), (IPV4_A, 0xC0A8_010A, address));
    }

    /// The digit count steps from 1 to 2 between 9 and 10 and from 2 to 3 between 99 and 100; 0 and 255 are the
    /// extremes.
    #[test]
    fn decimal_len_steps_at_10_and_100() {
        let counts = [0, 9, 10, 99, 100, 255].map(decimal_len);

        assert_eq!(counts, [1, 1, 2, 2, 3, 3]);
    }

    /// Each digit-count and hundreds boundary value 0, 9, 10, 99, 100, 199, 200, and 255 in each of the four octet
    /// positions, the other octets 1: the text equals the decimal numbers joined by dots, and the length asked up
    /// front equals the text.
    #[test]
    fn format_into_each_octet_value_in_each_position() {
        for value in [0_u8, 9, 10, 99, 100, 199, 200, 255] {
            for position in 0..4 {
                let mut bytes = [1_u8; 4];
                bytes[position] = value;
                let address = Ipv4Address::from_array(bytes);
                let mut out = [0u8; Ipv4Address::MAX_TEXT_LEN];

                let text = address.format_into(&mut out).map(String::from);

                let [a, b, c, d] = bytes;
                let want = format!("{a}.{b}.{c}.{d}");
                assert_eq!(address.text_len(), want.len(), "{want}");
                assert_eq!(text, Ok(want));
            }
        }
    }

    /// A buffer longer than the text gets the text in front; the bytes behind it stay unchanged.
    #[test]
    fn format_into_longer_buffer_writes_front_only() {
        let address = Ipv4Address::from_array([10, 0, 0, 1]);
        let mut out = [b'#'; 10];

        let length = address.format_into(&mut out).map(str::len);

        assert_eq!((length, &out), (Ok(8), b"10.0.0.1##"));
    }

    /// A buffer one byte short, and an empty one, are refused with the text length and the buffer length, and stay
    /// unchanged.
    #[test]
    fn format_into_short_buffer_is_refused_and_writes_nothing() {
        let address = Ipv4Address::from_array(IPV4_A);
        let mut short = [b'#'; 11];

        let lengths = address
            .format_into(&mut short)
            .map(str::len)
            .map_err(|error| (error.needed(), error.available()));
        let empty = address
            .format_into(&mut [])
            .map_err(|error| (error.needed(), error.available()));

        assert_eq!((lengths, short), (Err((12, 11)), [b'#'; 11]));
        assert_eq!(empty, Err((12, 0)));
    }

    /// `{}` writes the dotted decimal text, and width, fill, and alignment pad it.
    #[test]
    fn display_writes_text_and_pads_by_width() {
        let address = Ipv4Address::from_array(IPV4_A);

        let texts = (
            format!("{address}"),
            format!("{address:>14}"),
            format!("{address:*<13}"),
        );

        assert_eq!(
            texts,
            (
                String::from("192.168.1.10"),
                String::from("  192.168.1.10"),
                String::from("192.168.1.10*")
            )
        );
    }

    /// A flag that would change the characters is refused, and nothing is written.
    #[test]
    fn display_refuses_character_flags() {
        let address = Ipv4Address::from_array(IPV4_A);
        let mut out = String::new();

        let refused = [
            write!(out, "{address:.3}"),
            write!(out, "{address:#}"),
            write!(out, "{address:+}"),
            write!(out, "{address:020}"),
        ];

        assert_eq!(refused, [Err(fmt::Error); 4]);
        assert_eq!(out, "");
    }

    /// Octets read 0, 9, 10, 99, 100, 199, 249, and 255 at the digit-count and range steps; the values 256, 299, and
    /// 999 above 255 are refused both in the first and the last octet position.
    #[test]
    fn parse_ascii_octet_values_at_each_step() {
        let accepted = [
            ("0", 0),
            ("9", 9),
            ("10", 10),
            ("99", 99),
            ("100", 100),
            ("199", 199),
            ("249", 249),
            ("255", 255),
        ];
        let too_large = ["256", "299", "999"];

        for (part, value) in accepted {
            let head = format!("{part}.0.0.0");
            let tail = format!("0.0.0.{part}");
            assert_eq!(
                Ipv4Address::parse_ascii(head.as_bytes()),
                Some(Ipv4Address::from_array([value, 0, 0, 0])),
                "{head}"
            );
            assert_eq!(
                Ipv4Address::parse_ascii(tail.as_bytes()),
                Some(Ipv4Address::from_array([0, 0, 0, value])),
                "{tail}"
            );
        }
        for part in too_large {
            let head = format!("{part}.0.0.0");
            let tail = format!("0.0.0.{part}");
            assert_eq!(Ipv4Address::parse_ascii(head.as_bytes()), None, "{head}");
            assert_eq!(Ipv4Address::parse_ascii(tail.as_bytes()), None, "{tail}");
        }
    }

    /// Empty octets, leading/double/trailing dots, four digits, leading zeros, non-digits, and 3 or 5 octets are
    /// refused.
    #[test]
    fn parse_ascii_refuses_each_bad_shape() {
        let refused: [&[u8]; 12] = [
            b".1.2.3",
            b"1..2.3",
            b"1.2.3.",
            b"1000.0.0.0",
            b"0255.0.0.0",
            b"00.0.0.0",
            b"012.0.0.0",
            b"/12.0.0.0",
            b"1:2.0.0.0",
            b"12\xC2.0.0.0",
            b"1.2.3",
            b"1.2.3.4.5",
        ];

        for text in refused {
            assert_eq!(Ipv4Address::parse_ascii(text), None, "{text:?}");
        }
    }

    /// Texts of 7 and 15 characters are the shortest and longest accepted; 6 and 16 characters are refused before a
    /// character is read.
    #[test]
    fn parse_length_bounds() {
        let shortest = "1.2.3.4".parse::<Ipv4Address>();
        let longest = "100.200.250.255".parse::<Ipv4Address>();
        let too_short = "1.2.3.".parse::<Ipv4Address>().map_err(|error| error.kind());
        let too_long = "100.200.250.2555".parse::<Ipv4Address>().map_err(|error| error.kind());

        assert_eq!(shortest, Ok(Ipv4Address::from_array([1, 2, 3, 4])));
        assert_eq!(longest, Ok(Ipv4Address::from_array([100, 200, 250, 255])));
        assert_eq!(
            (too_short, too_long),
            (Err(ValueKind::Ipv4Address), Err(ValueKind::Ipv4Address))
        );
    }

    /// Each octet position is read into its own byte and checked: a value above 255 in each position is refused.
    #[test]
    fn parse_each_octet_position() {
        let parsed = "1.22.133.244".parse::<Ipv4Address>();
        let refused = ["256.1.1.1", "1.256.1.1", "1.1.256.1", "1.1.1.256"]
            .map(|text| text.parse::<Ipv4Address>().map_err(|error| error.kind()));

        assert_eq!(parsed, Ok(Ipv4Address::from_array([1, 22, 133, 244])));
        assert_eq!(refused, [Err(ValueKind::Ipv4Address); 4]);
    }

    /// A refusal quotes the untrimmed text, a tab replaced, and names the type.
    #[test]
    fn parse_refusal_quotes_untrimmed_text() {
        let refused = "\t1.2.3.4.5".parse::<Ipv4Address>();

        assert_eq!(
            refused.map_err(|error| error.to_string()),
            Err(String::from("input '\u{FFFD}1.2.3.4.5' is not a valid IPv4 address"))
        );
    }

    /// The five class answers in the order private, loopback, multicast, link-local, broadcast.
    const fn classes(address: Ipv4Address) -> [bool; 5] {
        [
            address.is_private(),
            address.is_loopback(),
            address.is_multicast(),
            address.is_link_local(),
            address.is_broadcast(),
        ]
    }

    /// The classes evaluate in a `const`: 172.16.0.1 answers private only, so the second of the three private ranges
    /// is read there.
    #[test]
    fn classification_evaluates_in_const() {
        const PRIVATE_172_CLASSES: [bool; 5] = classes(Ipv4Address::from_array([172, 16, 0, 1]));

        assert_eq!(PRIVATE_172_CLASSES, [true, false, false, false, false]);
    }

    /// 0.0.0.0 and the public address 8.8.8.8 are in no class.
    #[test]
    fn classification_zero_and_public_are_in_no_class() {
        let answers = [Ipv4Address::ZERO, Ipv4Address::from_array([8, 8, 8, 8])].map(classes);

        assert_eq!(answers, [[false; 5]; 2]);
    }
}

// endregion: Code tests
