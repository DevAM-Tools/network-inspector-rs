// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! What every parser shares: removing the four ASCII whitespace characters around a text on bytes directly, reading
//! one hex digit via a 256-byte lookup table, and reading one hex pair in a single validity branch.
//!
//! Each `FromStr` of a value type trims the text with [`trim_bytes`], checks the length of the rest against its type's
//! text lengths, and only then walks the ASCII bytes of the rest in a private `parse_ascii`; any byte its grammar does
//! not name, non-ASCII bytes included, is refused. The refusal quotes the untrimmed text (`ParseError`).
//!
//! Security: the text is untrusted. Checking the length before the first character keeps the work linear in the input
//! (the trim) and constant after it, whatever the input holds.
//!
//! Rules: `docs/reference/values.md` § Parse rules.

/// Sentinel for non-hex bytes in [`HEX_TABLE`]; any value `>= 16` marks an invalid hex digit.
const INVALID_HEX: u8 = 0xFF;

/// Lookup table mapping every byte value to its hex nibble `0..=15` or [`INVALID_HEX`].
const HEX_TABLE: [u8; 256] = {
    let mut table = [INVALID_HEX; 256];
    let mut b = 0usize;
    while b < 256 {
        table[b] = match b as u8 {
            b'0'..=b'9' => b as u8 - b'0',
            b'a'..=b'f' => b as u8 - b'a' + 10,
            b'A'..=b'F' => b as u8 - b'A' + 10,
            _ => INVALID_HEX,
        };
        b += 1;
    }
    table
};

/// Returns the bytes of `text` without ASCII space, horizontal tab, carriage return, and line feed at both ends; every
/// other byte, including all multi-byte UTF-8 whitespace characters, stays. A text of only these four bytes gives an
/// empty slice.
///
/// Invariant: bytes `< 0x80` never appear inside a multi-byte UTF-8 sequence, so trimming them on raw bytes preserves
/// UTF-8 scalar boundaries without decoding characters.
///
/// Cost: one byte scan over the removed bytes at each end; no allocation and no UTF-8 decoding.
///
/// # Related
/// - Rules: `docs/reference/values.md` § Parse rules (the four characters); `docs/domain/text.md` § Characters (the
///   25 white space characters, of which only these four are removed).
#[inline]
#[must_use]
pub(crate) fn trim_bytes(text: &str) -> &[u8] {
    let mut bytes = text.as_bytes();
    while let Some((&first, rest)) = bytes.split_first() {
        if !matches!(first, b' ' | b'\t' | b'\r' | b'\n') {
            break;
        }
        bytes = rest;
    }
    while let Some((&last, rest)) = bytes.split_last() {
        if !matches!(last, b' ' | b'\t' | b'\r' | b'\n') {
            break;
        }
        bytes = rest;
    }
    bytes
}

/// Returns the value 0 to 15 of the hex digit `byte` in either letter case via [`HEX_TABLE`], or `None` for any byte
/// that is no hex digit: `0`–`9`, `a`–`f`, and `A`–`F` are the 22 digits.
#[inline]
#[must_use]
pub(crate) const fn hex_digit(byte: u8) -> Option<u8> {
    let value = HEX_TABLE[byte as usize];
    if value == INVALID_HEX { None } else { Some(value) }
}

/// Reads two hex digits (`high` then `low`) into one byte via [`HEX_TABLE`], or returns `None` if either byte is not
/// a hex digit.
///
/// Cost: two table loads and one combined validity branch.
///
/// # Related
/// - [`hex_digit`] — reads a single hex digit via the same table.
#[inline]
#[must_use]
pub(crate) const fn hex_pair(high: u8, low: u8) -> Option<u8> {
    let hi = HEX_TABLE[high as usize];
    let lo = HEX_TABLE[low as usize];
    // Perf: valid nibbles are `0..=15` and `INVALID_HEX = 0xFF`, so `(hi | lo) >= 16` rejects either invalid digit in
    // one branch.
    if (hi | lo) >= 16 { None } else { Some((hi << 4) | lo) }
}

// region: Code tests

/// Code tests of the three helpers: each of the four trimmed bytes at either end and the white space that stays; all
/// 256 byte values in `hex_digit`; and valid/invalid pairs in `hex_pair`.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::{hex_digit, hex_pair, trim_bytes};
    use std::format;

    /// Each of the four ASCII bytes is removed at the start and at the end, alone and in a run.
    #[test]
    fn trim_bytes_removes_each_of_the_four_at_both_ends() {
        for space in [' ', '\t', '\r', '\n'] {
            let line = format!("{space}1.2{space}");

            let trimmed = trim_bytes(&line);

            assert_eq!(trimmed, b"1.2", "{space:?}");
        }
        assert_eq!(trim_bytes(" \t\r\n1.2\n\r\t "), b"1.2");
    }

    /// Bytes inside the text stay, and so does every other white space character around it.
    #[test]
    fn trim_bytes_keeps_inner_and_other_white_space() {
        let kept = [
            "1 2",
            "\u{000B}1",
            "1\u{000C}",
            "\u{00A0}1",
            "1\u{0085}",
            "\u{2028}1",
            "1\u{3000}",
        ];

        for text in kept {
            assert_eq!(trim_bytes(text), text.as_bytes(), "{text:?}");
        }
    }

    /// A text of only the four characters, and the empty text, give an empty slice.
    #[test]
    fn trim_bytes_only_white_space_gives_empty() {
        let trimmed = (trim_bytes(" \t\r\n"), trim_bytes(""));

        assert_eq!(trimmed, (&b""[..], &b""[..]));
    }

    /// Every byte 0x00..=0xFF maps to its hex nibble if and only if it is in `0-9`, `a-f`, or `A-F`.
    #[test]
    fn hex_digit_all_256_bytes() {
        for byte in 0..=u8::MAX {
            let expected = match byte {
                b'0'..=b'9' => Some(byte - b'0'),
                b'a'..=b'f' => Some(byte - b'a' + 10),
                b'A'..=b'F' => Some(byte - b'A' + 10),
                _ => None,
            };
            assert_eq!(hex_digit(byte), expected, "{byte:#04X}");
        }
    }

    /// Valid high/low pairs combine into one byte in both cases; invalid high, invalid low, or both return `None`.
    #[test]
    fn hex_pair_valid_and_invalid() {
        assert_eq!(hex_pair(b'0', b'0'), Some(0x00));
        assert_eq!(hex_pair(b'0', b'a'), Some(0x0A));
        assert_eq!(hex_pair(b'B', b'1'), Some(0xB1));
        assert_eq!(hex_pair(b'f', b'F'), Some(0xFF));
        assert_eq!(hex_pair(b'g', b'0'), None);
        assert_eq!(hex_pair(b'0', b'g'), None);
        assert_eq!(hex_pair(b'/', b':'), None);
        assert_eq!(hex_pair(0x80, b'0'), None);
    }
}

// endregion: Code tests
