// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Hex digits of the text forms: the letter case a caller picks ([`HexCase`]) and the 16-entry digit table per case.
//!
//! Architecture: `docs/architecture.md` § Values.

/// The letter case of the hex digits `A` to `F` in the text of a MAC address, an EUI-64, an IPv6 address, or a UUID.
///
/// The only text option of these four types. The caller passes it to each call; nothing remembers it, so a call
/// without lower case writes upper case again. Digits `0` to `9` and separators are the same in both cases.
///
/// # Thread Safety
/// Plain `Copy` data; `Send` and `Sync`.
///
/// # Related
/// - [`crate::MacAddress::format_into`] — a call that takes the case; the other hex types share its shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HexCase {
    /// `A` to `F`, as in `00:1A:2B:3C:4D:5E`; the default and the case of `{}` and `{:X}`.
    #[default]
    Upper,
    /// `a` to `f`, as in `00:1a:2b:3c:4d:5e`; the case of `{:x}`.
    Lower,
}

/// The 16 hex digits with upper-case letters, indexed by the nibble value 0 to 15.
const UPPER: [u8; 16] = *b"0123456789ABCDEF";

/// The 16 hex digits with lower-case letters, indexed by the nibble value 0 to 15.
const LOWER: [u8; 16] = *b"0123456789abcdef";

/// Returns the table of the 16 hex digits of `case`, indexed by the nibble value `0..16`; every entry is ASCII.
///
/// Cost: one branchless table selection; nibble lookups into the returned 16-byte array need no bounds check.
#[inline]
pub(crate) const fn digits(case: HexCase) -> &'static [u8; 16] {
    match case {
        HexCase::Upper => &UPPER,
        HexCase::Lower => &LOWER,
    }
}

// region: Code tests

/// Code tests of the letter case and digit tables: the default case, both tables, and every nibble value 0 to 15 in
/// both cases.
#[cfg(test)]
mod tests {
    use super::{HexCase, digits};

    /// Upper case is the default.
    #[test]
    fn hex_case_default_is_upper() {
        let case = HexCase::default();

        assert_eq!(case, HexCase::Upper);
    }

    /// Each case gives its own table of the 16 digits.
    #[test]
    fn digits_each_case_gives_its_table() {
        let tables = (digits(HexCase::Upper), digits(HexCase::Lower));

        assert_eq!(tables, (b"0123456789ABCDEF", b"0123456789abcdef"));
    }

    /// Every nibble value 0 to 15 indexes to the matching upper- and lower-case ASCII digit.
    #[test]
    fn digits_every_nibble_maps_to_expected_ascii() {
        let upper = digits(HexCase::Upper);
        let lower = digits(HexCase::Lower);

        for nibble in 0..16_usize {
            let expected_upper = if nibble < 10 {
                b'0' + nibble as u8
            } else {
                b'A' + (nibble - 10) as u8
            };
            let expected_lower = if nibble < 10 {
                b'0' + nibble as u8
            } else {
                b'a' + (nibble - 10) as u8
            };
            assert_eq!((upper[nibble], lower[nibble]), (expected_upper, expected_lower));
        }
    }
}

// endregion: Code tests
