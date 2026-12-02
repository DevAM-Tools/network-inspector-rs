// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The IPv6 address: its binary form of 16 bytes, its integer form of 128 bits, zero, and its text of compressed hex
//! groups, written and parsed.
//!
//! Text rules and examples: `docs/reference/values.md` § IPv6 text and § Parse rules.

use crate::bytes;
use crate::error::{LengthError, ParseError, ValueKind};
use crate::hex::{self, HexCase};
use crate::parse;
use crate::text;
use core::fmt;
use core::str::FromStr;

// region: Class prefixes

// Each class is one prefix: an address is in it when its integer form, masked to the prefix length, equals the prefix.
// Table: `docs/reference/values.md` § Classification; sources: `docs/domain/network-identifiers.md` § IPv6.

/// The loopback address `::1` (RFC 4291 § 2.5.3): the prefix is the whole address and its mask all 128 bits, so the
/// class compare is exact.
const LOOPBACK: u128 = 1;
/// Prefix of the multicast range ff00::/8 (RFC 4291 § 2.7).
const MULTICAST_PREFIX: u128 = 0xFF00_0000_0000_0000_0000_0000_0000_0000;
/// Mask of the /8 prefix of ff00::/8 (RFC 4291 § 2.7): the first byte.
const MULTICAST_MASK: u128 = 0xFF00_0000_0000_0000_0000_0000_0000_0000;
/// Prefix of the link-local range fe80::/10 (RFC 4291 § 2.5.6).
const LINK_LOCAL_PREFIX: u128 = 0xFE80_0000_0000_0000_0000_0000_0000_0000;
/// Mask of the /10 prefix of fe80::/10 (RFC 4291 § 2.5.6): the first byte and the two high bits of the second.
const LINK_LOCAL_MASK: u128 = 0xFFC0_0000_0000_0000_0000_0000_0000_0000;
/// Prefix of the unique local range fc00::/7 (RFC 4193 § 3.1).
const UNIQUE_LOCAL_PREFIX: u128 = 0xFC00_0000_0000_0000_0000_0000_0000_0000;
/// Mask of the /7 prefix of fc00::/7 (RFC 4193 § 3.1): the seven high bits of the first byte.
const UNIQUE_LOCAL_MASK: u128 = 0xFE00_0000_0000_0000_0000_0000_0000_0000;
/// Prefix of the IPv4-mapped range ::ffff:0:0/96 (RFC 4291 § 2.5.5.2): 80 zero bits, 16 one bits, then the IPv4
/// address.
const IPV4_MAPPED_PREFIX: u128 = 0x0000_0000_0000_0000_0000_FFFF_0000_0000;
/// Mask of the /96 prefix of ::ffff:0:0/96 (RFC 4291 § 2.5.5.2): every bit but the 32 of the IPv4 address.
const IPV4_MAPPED_MASK: u128 = 0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_0000_0000;

// endregion: Class prefixes

/// An IPv6 address (RFC 4291), as the source and destination fields of an IPv6 header carry it.
///
/// Holds one `u128` whose bytes in network byte order are the sixteen bytes on the wire: the first byte is the most
/// significant, so `2001:DB8::1` is `0x2001_0DB8_0000_0000_0000_0000_0000_0001`. Equality, order, and hash are those of
/// the integer, so addresses sort by their bytes from the first to the last. The default is [`Ipv6Address::ZERO`], the
/// unspecified address `::`. Every `u128` is a valid address.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`crate::Ipv4Address`] — the other IP version; an IPv4-mapped IPv6 address `::FFFF:a.b.c.d` embeds an IPv4 address
///   in its last four bytes (RFC 4291 § 2.5.5.2).
/// - `bytes::read_array` (crate-private) — takes the sixteen bytes of [`Ipv6Address::from_bytes`].
/// - [`LengthError`] — the refusal of too few bytes or a too-short text buffer.
/// - [`ParseError`] — the refusal of invalid text in `FromStr`.
/// - [`HexCase`] — the letter case of the text, its only text option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Ipv6Address(u128);

impl Ipv6Address {
    /// Length of the binary form in bytes.
    pub const BYTE_LEN: usize = 16;

    /// The unspecified address `::`, also the default.
    pub const ZERO: Self = Self(0);

    // region: Bytes

    /// Creates the address from its sixteen bytes in network byte order. Every array is a valid address.
    #[inline]
    #[must_use]
    pub const fn from_array(bytes: [u8; 16]) -> Self {
        Self(u128::from_be_bytes(bytes))
    }

    /// Creates the address from the first 16 bytes of `bytes` in network byte order; the bytes behind them are
    /// ignored.
    ///
    /// `bytes` is untrusted: any length is valid input.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 16 when `bytes` holds fewer than 16 bytes.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Ipv6Address;
    ///
    /// // The documentation address 2001:DB8::1, followed by a byte that is ignored.
    /// let field = [
    ///     0x20, 0x01, 0x0D, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0xFF,
    /// ];
    /// let address = Ipv6Address::from_bytes(&field)?;
    /// assert_eq!(address.to_u128(), 0x2001_0DB8_0000_0000_0000_0000_0000_0001);
    ///
    /// // Too few bytes are refused.
    /// assert!(Ipv6Address::from_bytes(&field[..15]).is_err());
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, LengthError> {
        let head = bytes::read_array::<16>(bytes)?;
        Ok(Self::from_array(head))
    }

    /// Returns the sixteen bytes of the address in network byte order.
    #[inline]
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 16] {
        self.0.to_be_bytes()
    }

    /// Writes the sixteen bytes of the address in network byte order into the first 16 bytes of `out` and returns 16,
    /// the number of bytes written. Bytes of `out` behind the first 16 stay unchanged.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` 16 when `out` is shorter than 16 bytes; `out` is then left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Ipv6Address;
    ///
    /// // The source address goes to offset 8 of an IPv6 header.
    /// let mut header = [0u8; 40];
    /// let source = Ipv6Address::from_u128(0x2001_0DB8_0000_0000_0000_0000_0000_0001);
    /// let written = source.write_bytes(&mut header[8..])?;
    /// assert_eq!(written, 16);
    /// assert_eq!(header[8..12], [0x20, 0x01, 0x0D, 0xB8]);
    /// assert_eq!(header[23], 0x01);
    ///
    /// // A buffer shorter than 16 bytes is refused and keeps its bytes.
    /// let mut short = [0u8; 15];
    /// assert!(source.write_bytes(&mut short).is_err());
    /// assert_eq!(short, [0u8; 15]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    #[inline]
    pub fn write_bytes(self, out: &mut [u8]) -> Result<usize, LengthError> {
        bytes::write_array(self.to_bytes(), out)
    }

    // endregion: Bytes

    // region: Integer form

    /// Creates the address from its integer form: the sixteen bytes in network byte order. Every `u128` is valid.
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

    /// Returns whether this is [`Ipv6Address::ZERO`], the unspecified address `::`.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Returns the eight 16-bit groups of the address, first group first: group 0 holds bytes 0 and 1, the most
    /// significant of the address, each group big-endian. `2001:DB8::1` gives 0x2001, 0x0DB8, 0, 0, 0, 0, 0, 1.
    ///
    /// The one source of the group split: the text layout takes its groups from here.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Ipv6Address;
    ///
    /// let address = Ipv6Address::from_u128(0x2001_0DB8_0000_0000_0000_0000_0000_0001);
    /// assert_eq!(address.groups(), [0x2001, 0x0DB8, 0, 0, 0, 0, 0, 1]);
    /// ```
    ///
    /// # Related
    /// - `Ipv6Address::from_groups` (crate-private) — the inverse, which the parser builds the address with.
    #[inline]
    #[must_use]
    pub const fn groups(self) -> [u16; 8] {
        // Byte pairs in network byte order; `from_be_bytes` keeps each group unsigned, so 0xFFFF stays 0xFFFF.
        let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15] = self.to_bytes();
        [
            u16::from_be_bytes([b0, b1]),
            u16::from_be_bytes([b2, b3]),
            u16::from_be_bytes([b4, b5]),
            u16::from_be_bytes([b6, b7]),
            u16::from_be_bytes([b8, b9]),
            u16::from_be_bytes([b10, b11]),
            u16::from_be_bytes([b12, b13]),
            u16::from_be_bytes([b14, b15]),
        ]
    }

    // endregion: Integer form

    // region: Classification

    /// Returns whether this is the loopback address `::1` (RFC 4291 § 2.5.3); `::`, `::2`, and `1::1` are not.
    ///
    /// Cost: one compare of the integer form.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::Ipv6Address;
    ///
    /// assert!(Ipv6Address::from_u128(1).is_loopback());
    /// assert!(Ipv6Address::from_u128(0xFEBF_0000_0000_0000_0000_0000_0000_0001).is_link_local());
    /// assert!(!Ipv6Address::from_u128(0xFEC0_0000_0000_0000_0000_0000_0000_0001).is_link_local());
    /// ```
    #[inline]
    #[must_use]
    pub const fn is_loopback(self) -> bool {
        self.0 == LOOPBACK
    }

    /// Returns whether the address lies in the multicast range ff00::/8 (RFC 4291 § 2.7), as in `ff02::1`.
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_multicast(self) -> bool {
        (self.0 & MULTICAST_MASK) == MULTICAST_PREFIX
    }

    /// Returns whether the address lies in the link-local range fe80::/10 (RFC 4291 § 2.5.6), `fe80::` to
    /// `febf:ffff:ffff:ffff:ffff:ffff:ffff:ffff`.
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_link_local(self) -> bool {
        (self.0 & LINK_LOCAL_MASK) == LINK_LOCAL_PREFIX
    }

    /// Returns whether the address lies in the unique local range fc00::/7 (RFC 4193 § 3.1), `fc00::` to
    /// `fdff:ffff:ffff:ffff:ffff:ffff:ffff:ffff`, as in `fd00::1`.
    ///
    /// Cost: one mask and one compare of the integer form.
    #[inline]
    #[must_use]
    pub const fn is_unique_local(self) -> bool {
        (self.0 & UNIQUE_LOCAL_MASK) == UNIQUE_LOCAL_PREFIX
    }

    /// Returns whether the address lies in the IPv4-mapped range ::ffff:0:0/96 (RFC 4291 § 2.5.5.2): 80 zero bits and
    /// 16 one bits in front of an IPv4 address in the last four bytes, as in `::FFFF:C000:201` for 192.0.2.1.
    ///
    /// Cost: one mask and one compare of the integer form.
    ///
    /// # Related
    /// - [`crate::Ipv4Address`] — the address the last four bytes hold.
    #[inline]
    #[must_use]
    pub const fn is_ipv4_mapped(self) -> bool {
        (self.0 & IPV4_MAPPED_MASK) == IPV4_MAPPED_PREFIX
    }

    // endregion: Classification

    // region: Text

    /// Length of the longest text in characters: eight groups of four hex digits and seven colons, as in
    /// `1234:5678:9ABC:DEF0:FEDC:BA98:7654:3210`. A buffer of this length holds the text of every address.
    pub const MAX_TEXT_LEN: usize = 39;

    /// Returns the number of characters [`Ipv6Address::format_into`] writes for this address and `case`: 2 for `::` to
    /// 39 for eight groups of four digits; the same for both letter cases.
    ///
    /// Cost: one scan of the eight groups for the zero run, the same scan `format_into` makes.
    #[inline]
    #[must_use]
    pub const fn text_len(self, case: HexCase) -> usize {
        // Every hex digit is one character in both cases; the match keeps a new case from passing unseen.
        match case {
            HexCase::Upper | HexCase::Lower => Ipv6Layout::of(self).text_len(),
        }
    }

    /// Writes the text of the address into the front of `out` and returns that front as `&str`: the eight 16-bit
    /// groups in hex without leading zeros, in `case`, separated by colons, with the longest run of two or more zero
    /// groups written as `::`, as in `2001:DB8::1`. The text is ASCII, so it is also the byte form; bytes of `out`
    /// behind the text stay unchanged.
    ///
    /// Of two equally long zero runs the first becomes `::`; a single zero group stays `0`; an IPv4-mapped address
    /// keeps hex groups, as in `::FFFF:C000:201`, never a dotted IPv4 part.
    ///
    /// # Errors
    /// [`LengthError`] with `needed` = [`Ipv6Address::text_len`] when `out` is shorter than the text; `out` is then
    /// left unchanged.
    ///
    /// # Examples
    /// ```
    /// use network_inspector_values::{HexCase, Ipv6Address};
    ///
    /// let address = Ipv6Address::from_u128(0x2001_0DB8_0000_0000_0000_0000_0000_0001);
    /// let mut buffer = [0u8; Ipv6Address::MAX_TEXT_LEN];
    /// assert_eq!(address.format_into(&mut buffer, HexCase::Upper)?, "2001:DB8::1");
    /// assert_eq!(address.format_into(&mut buffer, HexCase::Lower)?, "2001:db8::1");
    /// assert_eq!(address.text_len(HexCase::Lower), 11);
    ///
    /// // A buffer shorter than the text is refused and keeps its bytes.
    /// let mut short = [b'#'; 10];
    /// assert!(address.format_into(&mut short, HexCase::Upper).is_err());
    /// assert_eq!(short, [b'#'; 10]);
    /// # Ok::<(), network_inspector_values::LengthError>(())
    /// ```
    pub fn format_into(self, out: &mut [u8], case: HexCase) -> Result<&str, LengthError> {
        // One layout per call: write directly into `out` when it holds every IPv6 text (no stack copy or second walk);
        // otherwise check exact length first so a short buffer stays completely untouched.
        let layout = Ipv6Layout::of(self);
        let written = if out.len() >= Self::MAX_TEXT_LEN {
            let length = layout.write(out, case);
            out.get(..length).unwrap_or_default()
        } else {
            let needed = layout.text_len();
            let front = text::take_buffer(out, needed)?;
            let _ = layout.write(front, case);
            front
        };
        Ok(text::ascii_str(written))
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

    /// Length of the shortest text in characters, `::`.
    const MIN_TEXT_LEN: usize = 2;

    /// Reads the address from `rest`, the trimmed text as ASCII bytes: groups of 1 to 4 hex digits in either letter
    /// case separated by colons, exactly eight of them, or fewer with exactly one `::` that stands for at least one
    /// zero group, as in `2001:db8::1`. Returns `None` for any other bytes: a single colon at either end, a second
    /// `::`, more than eight groups, eight groups with `::`, fewer than eight without it, a five-digit group, a dotted
    /// IPv4 tail, a zone (`%`), or brackets.
    ///
    /// # Related
    /// - [`read_group`] — reads one group.
    /// - [`Ipv6Address::format_into`] — writes the text this reads.
    fn parse_ascii(rest: &[u8]) -> Option<Self> {
        // Security: the length is checked before any character, so a hostile text costs no more than its trim and a
        // walk of 39 bytes. Rejected: walking first, whose cost would grow with the input.
        if !(Self::MIN_TEXT_LEN..=Self::MAX_TEXT_LEN).contains(&rest.len()) {
            return None;
        }

        // One walk: the groups go into `groups` in text order, and `gap` remembers how many stood before the `::`.
        // A leading `::` is taken first, because a single leading colon is refused.
        let mut groups = [0u16; 8];
        let mut count = 0;
        let mut gap: Option<usize> = None;
        let mut index = 0;
        if rest.starts_with(b"::") {
            gap = Some(0);
            index = 2;
        }
        while index < rest.len() {
            // A group, then the end, a `:` before the next group, or a `::`. Any other byte ends the group and is
            // refused here: `.`, `%`, `[`, `]`, white space, a letter above F.
            let (group, next) = read_group(rest, index)?;
            let slot = groups.get_mut(count)?;
            *slot = group;
            count += 1;
            index = next;
            if index == rest.len() {
                break;
            }
            if rest.get(index) != Some(&b':') {
                return None;
            }
            index += 1;
            if rest.get(index) == Some(&b':') {
                // A second `::` is refused; a `::` at the end stands for the zero groups behind the last group.
                if gap.is_some() {
                    return None;
                }
                gap = Some(count);
                index += 1;
            } else if index == rest.len() {
                // A single colon at the end.
                return None;
            }
        }

        // Without `::` the text names all eight groups; with it at most seven, so `::` stands for at least one zero
        // group. The groups behind the `::` move to the end by the number of zero groups; those stay zero.
        match gap {
            None if count == 8 => Some(Self::from_groups(groups)),
            Some(before) if count <= 7 => {
                let zeros = 8 - count;
                let mut placed = [0u16; 8];
                for (offset, &group) in groups.iter().take(count).enumerate() {
                    let target = if offset < before { offset } else { offset + zeros };
                    // Invariant: `target` is at most `count - 1 + zeros` = 7, so the slot exists; the skipped `None`
                    // is never taken.
                    if let Some(slot) = placed.get_mut(target) {
                        *slot = group;
                    }
                }
                Some(Self::from_groups(placed))
            }
            _ => None,
        }
    }

    /// Creates the address from its eight 16-bit groups in text order: group 0 holds the two most significant bytes.
    ///
    /// # Related
    /// - [`Ipv6Address::groups`] — the inverse: `from_groups(address.groups())` is `address`.
    #[must_use]
    fn from_groups(groups: [u16; 8]) -> Self {
        let value = groups
            .into_iter()
            .fold(0_u128, |value, group| (value << 16) | u128::from(group));
        Self(value)
    }

    // endregion: Parse
}

/// Reads one group of an IPv6 text from `rest` at offset `start`: 1 to 4 hex digits in either letter case. Returns
/// the group value and the offset behind its last digit, or `None` when no digit stands at `start` or a fifth digit
/// follows.
fn read_group(rest: &[u8], start: usize) -> Option<(u16, usize)> {
    let mut value: u16 = 0;
    let mut index = start;
    while let Some(digit) = rest.get(index).copied().and_then(parse::hex_digit) {
        // A fifth digit is refused before the shift, so the value never needs more than 16 bits.
        if index - start == 4 {
            return None;
        }
        value = (value << 4) | u16::from(digit);
        index += 1;
    }
    (index > start).then_some((value, index))
}

// region: Text layout

/// The text layout of one IPv6 address: its eight 16-bit groups and the longest run of zero groups, which the text
/// writes as `::`.
///
/// Built once per text call; [`Ipv6Layout::text_len`] (a `const fn` loop) and [`Ipv6Layout::write`] (through
/// [`Ipv6Layout::for_each_piece`]) walk the same group and zero-run layout in sync, so [`Ipv6Address::text_len`]
/// always equals the count [`Ipv6Address::format_into`] writes.
///
/// Invariant: `run_len` is 0 (no run) or 2 to 8, and `run_start + run_len` is at most 8.
///
/// # Related
/// - [`Piece`] — the parts of the text the walk hands out.
/// - Architecture: `docs/architecture.md` § Values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Ipv6Layout {
    /// The eight groups in text order, as [`Ipv6Address::groups`] gives them: group 0 holds bytes 0 and 1, the most
    /// significant of the address.
    groups: [u16; 8],
    /// Index of the first zero group of the run written as `::`; 0 when `run_len` is 0.
    run_start: usize,
    /// Number of zero groups written as `::`; 0 when the address has no run of two or more zero groups.
    run_len: usize,
}

/// One part of the text of an IPv6 address, handed out in writing order by [`Ipv6Layout::for_each_piece`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece {
    /// A group outside the zero run, written in hex without leading zeros: 1 to 4 digits, `0` for zero.
    Group(u16),
    /// The `:` between two groups outside the zero run.
    Colon,
    /// The `::` that stands for the zero run.
    DoubleColon,
}

impl Ipv6Layout {
    /// Takes the eight groups of `address` from [`Ipv6Address::groups`] and finds the zero run of its text in one scan:
    /// the longest run of two or more zero groups, the first one on a tie; none when no two zero groups are adjacent.
    ///
    /// The run rules are those of RFC 5952 § 4.2.2 (never `::` for a single zero group) and § 4.2.3 (the longest run,
    /// the first of equal ones).
    ///
    /// # Related
    /// - [`Ipv6Address::groups`] — the one source of the group split; the text writes the groups it gives.
    const fn of(address: Ipv6Address) -> Self {
        let groups = address.groups();

        // One scan: `current` is the zero run that ends at the group just read, `longest` the best run so far. Only a
        // strictly longer run replaces it, so of two equal runs the first stays. Counts stay at most 8.
        let (mut longest_start, mut longest_len) = (0, 0);
        let (mut current_start, mut current_len) = (0, 0);
        let mut index = 0;
        while index < 8 {
            if groups[index] != 0 {
                current_len = 0;
            } else {
                if current_len == 0 {
                    current_start = index;
                }
                current_len += 1;
                if current_len > longest_len {
                    longest_start = current_start;
                    longest_len = current_len;
                }
            }
            index += 1;
        }

        // A single zero group is written as `0`, not as `::`.
        let (run_start, run_len) = if longest_len >= 2 {
            (longest_start, longest_len)
        } else {
            (0, 0)
        };
        Self {
            groups,
            run_start,
            run_len,
        }
    }

    /// Hands each part of the text to `visit`, in writing order: the groups before the run joined by colons, `::` when
    /// a run exists, then the groups after it joined by colons.
    ///
    /// # Related
    /// - [`Ipv6Layout::text_len`], [`Ipv6Layout::write`] — count and write the same parts; Sync: the characters each
    ///   counts per [`Piece`] must equal what the other writes.
    fn for_each_piece(&self, mut visit: impl FnMut(Piece)) {
        // `run_end` is at most 8 by the type invariant. A colon goes only between two written groups: never next to
        // `::`, which carries its own colons.
        let run_end = self.run_start + self.run_len;
        let mut after_group = false;
        for (index, &group) in self.groups.iter().enumerate() {
            if (self.run_start..run_end).contains(&index) {
                if index == self.run_start {
                    visit(Piece::DoubleColon);
                }
                after_group = false;
                continue;
            }
            if after_group {
                visit(Piece::Colon);
            }
            visit(Piece::Group(group));
            after_group = true;
        }
    }

    /// Returns the number of characters of the text: the digits of each group outside the run, one per colon, and two
    /// for `::`; 2 to 39.
    const fn text_len(&self) -> usize {
        // Sync: the counts per piece match `for_each_piece` and what `write` writes per piece.
        let run_end = self.run_start + self.run_len;
        let mut length = 0;
        let mut after_group = false;
        let mut index = 0;
        while index < 8 {
            if index >= self.run_start && index < run_end {
                if index == self.run_start {
                    length += 2;
                }
                after_group = false;
            } else {
                if after_group {
                    length += 1;
                }
                length += group_len(self.groups[index]);
                after_group = true;
            }
            index += 1;
        }
        length
    }

    /// Writes the text into the front of `out` with the hex letters in `case` and returns the number of characters
    /// written, the same as [`Ipv6Layout::text_len`].
    fn write(&self, out: &mut [u8], case: HexCase) -> usize {
        let digits = hex::digits(case);
        let mut length = 0;
        // Invariant: callers pass `out` with at least `self.text_len()` bytes, so every offset lies inside `out`; the
        // skipped `None` is never taken.
        let mut push = |byte: u8| {
            if let Some(slot) = out.get_mut(length) {
                *slot = byte;
            }
            length += 1;
        };

        // Sync: the characters per piece match the counts of `text_len`. A group writes its significant nibbles from
        // the highest down. Perf: each nibble is below 16 by the mask, so the table read cannot fail its bounds check.
        self.for_each_piece(|piece| match piece {
            Piece::Group(group) => {
                for position in (0..group_len(group)).rev() {
                    let nibble = (group >> (4 * position)) & 0xF;
                    push(digits[usize::from(nibble)]);
                }
            }
            Piece::Colon => push(b':'),
            Piece::DoubleColon => {
                push(b':');
                push(b':');
            }
        });
        length
    }
}

/// Returns the number of hex digits of `group` without leading zeros: 1 up to `F` (also for zero), 2 up to `FF`, 3 up
/// to `FFF`, else 4.
const fn group_len(group: u16) -> usize {
    match group {
        0..=0xF => 1,
        0x10..=0xFF => 2,
        0x100..=0xFFF => 3,
        _ => 4,
    }
}

// endregion: Text layout

// region: Conversions

/// Same as [`Ipv6Address::from_array`].
impl From<[u8; 16]> for Ipv6Address {
    #[inline]
    fn from(bytes: [u8; 16]) -> Self {
        Self::from_array(bytes)
    }
}

/// Same as [`Ipv6Address::to_bytes`].
impl From<Ipv6Address> for [u8; 16] {
    #[inline]
    fn from(address: Ipv6Address) -> Self {
        address.to_bytes()
    }
}

/// Same as [`Ipv6Address::from_u128`].
impl From<u128> for Ipv6Address {
    #[inline]
    fn from(value: u128) -> Self {
        Self::from_u128(value)
    }
}

/// Same as [`Ipv6Address::to_u128`].
impl From<Ipv6Address> for u128 {
    #[inline]
    fn from(address: Ipv6Address) -> Self {
        address.to_u128()
    }
}

// endregion: Conversions

// region: Formatting

/// Writes the text in upper case, as in `2001:DB8::1`; width, fill, and alignment pad it.
///
/// Refuses precision, `+`, `-`, `#`, and `0` with [`fmt::Error`] before writing: they would change the characters.
impl fmt::Display for Ipv6Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Upper)
    }
}

/// `{:x}`: writes the text in lower case, as in `2001:db8::1`; the same flag rules as `Display`.
impl fmt::LowerHex for Ipv6Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Lower)
    }
}

/// `{:X}`: writes the text in upper case, the same as `Display`.
impl fmt::UpperHex for Ipv6Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_text(formatter, HexCase::Upper)
    }
}

// endregion: Formatting

// region: Parse

/// Parses the text of an IPv6 address: groups of 1 to 4 hex digits in either letter case separated by colons, eight
/// of them, or fewer with one `::` for one or more zero groups, as in `2001:db8::1` or
/// `2001:0DB8:0000:0000:0000:0000:0000:0001`. Space, tab, carriage return, and line feed around the text are ignored.
///
/// Every other spelling is refused: a second `::`, a `::` where no zero group is left, a single colon at either end,
/// a five-digit group, a dotted IPv4 tail (`::ffff:192.0.2.1`), a zone (`fe80::1%eth0`), brackets, any other character
/// or white space. Cost: the trim, then at most 39 bytes; no allocation.
///
/// # Errors
/// [`ParseError`] of [`ValueKind::Ipv6Address`] for any other text; it quotes `text` as given.
///
/// # Examples
/// ```
/// use network_inspector_values::Ipv6Address;
///
/// let address: Ipv6Address = "2001:db8::1".parse()?;
/// assert_eq!(address.to_string(), "2001:DB8::1");
///
/// let refusal = "fe80::1%eth0".parse::<Ipv6Address>().unwrap_err();
/// assert_eq!(refusal.to_string(), "input 'fe80::1%eth0' is not a valid IPv6 address");
/// # Ok::<(), network_inspector_values::ParseError>(())
/// ```
impl FromStr for Ipv6Address {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // The refusal quotes the untrimmed text, so the caller sees what was given; it is built only on refusal.
        Self::parse_ascii(parse::trim_bytes(text)).ok_or_else(|| ParseError::new(ValueKind::Ipv6Address, text))
    }
}

// endregion: Parse

// region: Code tests

/// Code tests of every member: byte order of both forms across both 64-bit halves, zero, the widest integer, the
/// standard conversions, the zero-run search of the layout, the digit count of a group, the text length against the
/// text in both cases, short buffers, the formatting traits with their flag rules, the groups and their inverse, and
/// the classes in a `const`, of zero, and with a bit just above the IPv4-mapped prefix.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::{Ipv6Address, Ipv6Layout, group_len, read_group};
    use crate::error::ValueKind;
    use crate::hex::HexCase;
    use core::fmt::{self, Write};
    use std::format;
    use std::string::{String, ToString};

    /// Returns the run of the layout of `groups` as (start, length).
    fn run_of(groups: [u16; 8]) -> (usize, usize) {
        let layout = Ipv6Layout::of(Ipv6Address::from_groups(groups));
        (layout.run_start, layout.run_len)
    }

    /// Formats `address` in `case` into a buffer of the maximum length and returns the text as an owned string.
    fn text_of(address: Ipv6Address, case: HexCase) -> String {
        let mut out = [0u8; Ipv6Address::MAX_TEXT_LEN];
        address.format_into(&mut out, case).map(String::from).unwrap()
    }

    /// Fixture `ipv6-doc` of `docs/reference/fixtures.md` § Values.
    const IPV6_DOC: [u8; 16] = [
        0x20, 0x01, 0x0D, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    ];

    /// The integer form of [`IPV6_DOC`].
    const IPV6_DOC_INTEGER: u128 = 0x2001_0DB8_0000_0000_0000_0000_0000_0001;

    /// The constant length equals the length of the array the address writes.
    #[test]
    fn byte_len_equals_binary_form_length() {
        let lengths = (Ipv6Address::BYTE_LEN, Ipv6Address::ZERO.to_bytes().len());

        assert_eq!(lengths, (16, 16));
    }

    /// Zero is the default, has integer 0 and sixteen zero bytes, and tests as zero.
    #[test]
    fn zero_is_default_with_zero_integer_and_bytes() {
        let zero = Ipv6Address::ZERO;

        let facts = (
            zero == Ipv6Address::default(),
            zero.to_u128(),
            zero.to_bytes(),
            zero.is_zero(),
        );

        assert_eq!(facts, (true, 0, [0; 16], true));
    }

    /// The first byte is the most significant of the integer (the halves are not swapped), and the bytes read back
    /// are the creation bytes.
    #[test]
    fn from_array_first_byte_is_most_significant() {
        let address = Ipv6Address::from_array(IPV6_DOC);

        let forms = (address.to_u128(), address.to_bytes());

        assert_eq!(forms, (IPV6_DOC_INTEGER, IPV6_DOC));
    }

    /// Exactly 16 bytes and 17 bytes both create the fixture address; the seventeenth byte is ignored.
    #[test]
    fn from_bytes_exact_and_longer_create_address() {
        let mut longer = [0xFF; 17];
        longer[..16].copy_from_slice(&IPV6_DOC);

        let created = (Ipv6Address::from_bytes(&IPV6_DOC), Ipv6Address::from_bytes(&longer));

        let expected = Ok(Ipv6Address::from_array(IPV6_DOC));
        assert_eq!(created, (expected, expected));
    }

    /// The widest integer keeps its top bit: it reads back unchanged and writes sixteen FF bytes.
    #[test]
    fn from_u128_widest_reads_back_unchanged() {
        let address = Ipv6Address::from_u128(u128::MAX);

        let forms = (address.to_u128(), address.to_bytes());

        assert_eq!(forms, (u128::MAX, [0xFF; 16]));
    }

    /// An address with only its lowest bit, or only the lowest bit of its first half, or only its highest bit set is
    /// not zero.
    #[test]
    fn is_zero_single_bit_set_is_false() {
        let lowest = Ipv6Address::from_u128(1).is_zero();
        let first_half = Ipv6Address::from_u128(1 << 64).is_zero();
        let highest = Ipv6Address::from_u128(1 << 127).is_zero();

        assert_eq!((lowest, first_half, highest), (false, false, false));
    }

    /// The standard conversions give the same results as the inherent calls.
    #[test]
    fn conversions_match_inherent_calls() {
        let address = Ipv6Address::from(IPV6_DOC);

        let bytes: [u8; 16] = address.into();
        let integer: u128 = address.into();
        let from_integer = Ipv6Address::from(IPV6_DOC_INTEGER);

        assert_eq!((bytes, integer, from_integer), (IPV6_DOC, IPV6_DOC_INTEGER, address));
    }

    /// The layout splits the address into its groups in byte order: group 0 holds the first two bytes.
    #[test]
    fn layout_groups_follow_byte_order() {
        let layout = Ipv6Layout::of(Ipv6Address::from_array(IPV6_DOC));

        assert_eq!(layout.groups, [0x2001, 0x0DB8, 0, 0, 0, 0, 0, 0x0001]);
    }

    /// No zero group, and a single zero group, give no run.
    #[test]
    fn layout_no_run_or_single_zero_group_gives_none() {
        let runs = (run_of([1, 2, 3, 4, 5, 6, 7, 8]), run_of([1, 2, 3, 0, 5, 6, 7, 8]));

        assert_eq!(runs, ((0, 0), (0, 0)));
    }

    /// Two zero groups are the shortest run; of two equally long runs the first wins, and a longer later run wins over
    /// an earlier shorter one.
    #[test]
    fn layout_run_of_two_first_on_tie_longer_later_wins() {
        let runs = (
            run_of([1, 0, 0, 2, 3, 4, 5, 6]),
            run_of([1, 0, 0, 2, 0, 0, 3, 4]),
            run_of([1, 0, 0, 2, 0, 0, 0, 3]),
        );

        assert_eq!(runs, ((1, 2), (1, 2), (4, 3)));
    }

    /// A run at the start, a run at the end, and eight zero groups are found with their exact bounds.
    #[test]
    fn layout_run_at_start_at_end_and_all_zero() {
        let runs = (
            run_of([0, 0, 0, 0, 0, 0, 0, 1]),
            run_of([1, 0, 0, 0, 0, 0, 0, 0]),
            run_of([0; 8]),
        );

        assert_eq!(runs, ((0, 7), (1, 7), (0, 8)));
    }

    /// The digit count of a group steps at `F`/`10`, `FF`/`100`, and `FFF`/`1000`; zero has one digit.
    #[test]
    fn group_len_steps_at_each_nibble() {
        let counts = [0, 0xF, 0x10, 0xFF, 0x100, 0xFFF, 0x1000, 0xFFFF].map(group_len);

        assert_eq!(counts, [1, 1, 2, 2, 3, 3, 4, 4]);
    }

    /// For a run in the middle, at the start, at the end, all zero, a single zero group, and no zero group, the text
    /// is as expected in both cases and the length asked up front equals it in both cases.
    #[test]
    fn format_into_and_text_len_agree_for_each_layout() {
        let cases: [([u16; 8], &str); 6] = [
            ([0x2001, 0x0DB8, 0, 0, 0, 0, 0, 0x0ABC], "2001:DB8::ABC"),
            ([0, 0, 0, 0, 0, 0, 0, 0x000F], "::F"),
            ([0x00AB, 0, 0, 0, 0, 0, 0, 0], "AB::"),
            ([0; 8], "::"),
            ([0x0ABC, 0, 0x0D, 0xE, 0xF, 0xA, 0xB, 0xC], "ABC:0:D:E:F:A:B:C"),
            (
                [0xFFFF, 0xABCD, 0x1234, 0xEF01, 0x5678, 0x9ABC, 0xDEF0, 0xFEDC],
                "FFFF:ABCD:1234:EF01:5678:9ABC:DEF0:FEDC",
            ),
        ];

        for (groups, upper) in cases {
            let address = Ipv6Address::from_groups(groups);

            let texts = (text_of(address, HexCase::Upper), text_of(address, HexCase::Lower));
            let lengths = (address.text_len(HexCase::Upper), address.text_len(HexCase::Lower));

            assert_eq!(
                texts,
                (String::from(upper), upper.to_ascii_lowercase()),
                "{groups:04X?}"
            );
            assert_eq!(lengths, (upper.len(), upper.len()), "{upper}");
        }
    }

    /// A buffer longer than the text gets the text in front; the bytes behind it stay unchanged.
    #[test]
    fn format_into_longer_buffer_writes_front_only() {
        let address = Ipv6Address::from_u128(1);
        let mut out = [b'#'; 5];

        let length = address.format_into(&mut out, HexCase::Upper).map(str::len);

        assert_eq!((length, &out), (Ok(3), b"::1##"));
    }

    /// A buffer one byte short, and an empty one, are refused with the text length and the buffer length, and stay
    /// unchanged.
    #[test]
    fn format_into_short_buffer_is_refused_and_writes_nothing() {
        let address = Ipv6Address::from_array(IPV6_DOC);
        let mut short = [b'#'; 10];

        let lengths = address
            .format_into(&mut short, HexCase::Upper)
            .map(str::len)
            .map_err(|error| (error.needed(), error.available()));
        let empty = address
            .format_into(&mut [], HexCase::Lower)
            .map_err(|error| (error.needed(), error.available()));

        assert_eq!((lengths, short), (Err((11, 10)), [b'#'; 10]));
        assert_eq!(empty, Err((11, 0)));
    }

    /// `{:X}` writes upper case like `{}`, and `{:x}` lower case.
    #[test]
    fn hex_traits_pick_the_case() {
        let address = Ipv6Address::from_groups([0xABCD, 0xEF, 0, 0, 0, 0, 0, 0xA]);

        let texts = (format!("{address}"), format!("{address:X}"), format!("{address:x}"));

        assert_eq!(
            texts,
            (
                String::from("ABCD:EF::A"),
                String::from("ABCD:EF::A"),
                String::from("abcd:ef::a")
            )
        );
    }

    /// Width, fill, and alignment pad the text of each trait.
    #[test]
    fn formatting_traits_pad_by_width() {
        let address = Ipv6Address::from_array(IPV6_DOC);

        let texts = (
            format!("{address:>13}"),
            format!("{address:*<12x}"),
            format!("{address:^13X}"),
        );

        assert_eq!(
            texts,
            (
                String::from("  2001:DB8::1"),
                String::from("2001:db8::1*"),
                String::from(" 2001:DB8::1 ")
            )
        );
    }

    /// A flag that would change the characters is refused by each trait, and nothing is written.
    #[test]
    fn formatting_traits_refuse_character_flags() {
        let address = Ipv6Address::from_array(IPV6_DOC);
        let mut out = String::new();

        let refused = [
            write!(out, "{address:.3}"),
            write!(out, "{address:#x}"),
            write!(out, "{address:+X}"),
            write!(out, "{address:040}"),
        ];

        assert_eq!(refused, [Err(fmt::Error); 4]);
        assert_eq!(out, "");
    }

    /// Parses each of `texts` and returns the kinds of the refusals, or the values.
    fn kinds_of<const N: usize>(texts: [&str; N]) -> [Result<Ipv6Address, ValueKind>; N] {
        texts.map(|text| text.parse::<Ipv6Address>().map_err(|error| error.kind()))
    }

    /// A group of 1 to 4 digits in either case is read with the offset behind it; the read stops at a colon.
    #[test]
    fn read_group_one_to_four_digits() {
        let groups = [
            read_group(b"f", 0),
            read_group(b"aB", 0),
            read_group(b"1:0Cd", 2),
            read_group(b"FfFf:", 0),
        ];

        assert_eq!(
            groups,
            [Some((0xF, 1)), Some((0xAB, 2)), Some((0x0CD, 5)), Some((0xFFFF, 4))]
        );
    }

    /// No digit at the start, the end of the text at the start, and a fifth digit are refused.
    #[test]
    fn read_group_refuses_none_or_five_digits() {
        let refused = [read_group(b":1", 0), read_group(b"1", 1), read_group(b"12345", 0)];

        assert_eq!(refused, [None; 3]);
    }

    /// One character is refused before it is read, and 40 characters too; 39 characters are the longest accepted.
    #[test]
    fn parse_length_bounds() {
        let kinds = kinds_of([
            ":",
            "1234:5678:9ABC:DEF0:FEDC:BA98:7654:3210",
            "1234:5678:9ABC:DEF0:FEDC:BA98:7654:32100",
        ]);

        let longest = Ipv6Address::from_u128(0x1234_5678_9ABC_DEF0_FEDC_BA98_7654_3210);
        assert_eq!(
            kinds,
            [Err(ValueKind::Ipv6Address), Ok(longest), Err(ValueKind::Ipv6Address)]
        );
    }

    /// `::` at the start, in the middle, at the end, and for exactly one zero group places the groups behind it at the
    /// end and fills zero between.
    #[test]
    fn parse_places_groups_around_double_colon() {
        let kinds = kinds_of(["::1:2", "1::2", "1:2::", "1:2:3::5:6:7:8", "AbCd::eF01"]);

        assert_eq!(
            kinds,
            [
                Ok(Ipv6Address::from_groups([0, 0, 0, 0, 0, 0, 1, 2])),
                Ok(Ipv6Address::from_groups([1, 0, 0, 0, 0, 0, 0, 2])),
                Ok(Ipv6Address::from_groups([1, 2, 0, 0, 0, 0, 0, 0])),
                Ok(Ipv6Address::from_groups([1, 2, 3, 0, 5, 6, 7, 8])),
                Ok(Ipv6Address::from_groups([0xABCD, 0, 0, 0, 0, 0, 0, 0xEF01])),
            ]
        );
    }

    /// Eight groups with `::` at the start or in the middle, a single colon at the end after eight groups, three
    /// colons, three colons between groups, and a single colon behind a leading `::` group are each refused.
    #[test]
    fn parse_refuses_each_colon_misuse() {
        let kinds = kinds_of([
            "::1:2:3:4:5:6:7:8",
            "1:2:3:4::5:6:7:8",
            "1:2:3:4:5:6:7:8:",
            ":::",
            "1:::2",
            "::1:",
            "1:2",
        ]);

        assert_eq!(kinds, [Err(ValueKind::Ipv6Address); 7]);
    }

    /// A refusal quotes the untrimmed text, a line feed replaced, and names the type.
    #[test]
    fn parse_refusal_quotes_untrimmed_text() {
        let refused = "[::1]\n".parse::<Ipv6Address>();

        assert_eq!(
            refused.map_err(|error| error.to_string()),
            Err(String::from("input '[::1]\u{FFFD}' is not a valid IPv6 address"))
        );
    }

    /// The groups of an address whose groups all differ come in byte order, and building the address from them gives
    /// the address back.
    #[test]
    fn groups_follow_byte_order_and_invert_from_groups() {
        let address = Ipv6Address::from_u128(0x1234_5678_9ABC_DEF0_FEDC_BA98_7654_3210);

        let groups = address.groups();

        assert_eq!(groups, [0x1234, 0x5678, 0x9ABC, 0xDEF0, 0xFEDC, 0xBA98, 0x7654, 0x3210]);
        assert_eq!(Ipv6Address::from_groups(groups), address);
    }

    /// The five class answers in the order loopback, multicast, link-local, unique local, IPv4-mapped.
    const fn classes(address: Ipv6Address) -> [bool; 5] {
        [
            address.is_loopback(),
            address.is_multicast(),
            address.is_link_local(),
            address.is_unique_local(),
            address.is_ipv4_mapped(),
        ]
    }

    /// The classes and the groups evaluate in a `const`: `::1` answers loopback only, and its last group is 1.
    #[test]
    fn classification_and_groups_evaluate_in_const() {
        const LOOPBACK_CLASSES: [bool; 5] = classes(Ipv6Address::from_u128(1));
        const LOOPBACK_GROUPS: [u16; 8] = Ipv6Address::from_u128(1).groups();

        assert_eq!(LOOPBACK_CLASSES, [true, false, false, false, false]);
        assert_eq!(LOOPBACK_GROUPS, [0, 0, 0, 0, 0, 0, 0, 1]);
    }

    /// The unspecified address `::` and the documentation address are in no class; an IPv4-mapped address with one
    /// bit set above its 16 one bits (`::1:FFFF:C000:201`) or in the first group (`1::FFFF:C000:201`) is no longer
    /// IPv4-mapped.
    #[test]
    fn classification_zero_documentation_and_bits_above_mapped_prefix() {
        let answers = [
            Ipv6Address::ZERO,
            Ipv6Address::from_array(IPV6_DOC),
            Ipv6Address::from_groups([0, 0, 0, 0, 1, 0xFFFF, 0xC000, 0x0201]),
            Ipv6Address::from_groups([1, 0, 0, 0, 0, 0xFFFF, 0xC000, 0x0201]),
        ]
        .map(classes);

        assert_eq!(answers, [[false; 5]; 4]);
    }
}

// endregion: Code tests
