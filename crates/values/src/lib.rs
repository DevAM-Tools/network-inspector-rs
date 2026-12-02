// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Value types of network identifiers and time: MAC address, EUI-64, IPv4 and IPv6 address, UUID, and timestamp.
//!
//! Each value is one integer of its width, `Copy`, immutable, and ordered by its network byte form. Every call that can
//! fail on its input returns a `Result`; nothing panics and nothing allocates.
//!
//! The crate needs only `core`. The default feature `std` adds `Timestamp::now` where the target has a clock.
//!
//! Text: each hex type (MAC address, EUI-64, IPv6 address, UUID) writes its text into a caller buffer with
//! `format_into` and the letter case [`HexCase`], and through `{}`, `{:x}`, and `{:X}`. The IPv4 address writes its
//! dotted decimal text with `format_into` without an option, and through `{}`. The timestamp writes
//! `yyyy-MM-ddTHH:mm:ss.nnnnnnnnnZ` with `format_into` and the options [`TimeTextOptions`] (a space instead of `T`,
//! no `Z`), and through `{}` in the default options. The standard formatting refuses precision, `+`, `-`, `#`, and `0`
//! with `fmt::Error`, because they would change the characters; width, fill, and alignment pad the text.
//!
//! ```
//! use network_inspector_values::{HexCase, MacAddress};
//!
//! let mac = MacAddress::from_array([0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E]);
//! let mut buffer = [0u8; MacAddress::MAX_TEXT_LEN];
//! assert_eq!(mac.format_into(&mut buffer, HexCase::Lower)?, "00:1a:2b:3c:4d:5e");
//! assert_eq!(format!("{mac} {mac:x} [{mac:>19}]"), "00:1A:2B:3C:4D:5E 00:1a:2b:3c:4d:5e [  00:1A:2B:3C:4D:5E]");
//! # Ok::<(), network_inspector_values::LengthError>(())
//! ```
//!
//! Parse: the six value types read their text through `FromStr` (`"…".parse()`). Space, tab, carriage return, and
//! line feed around the text are ignored; hex digits and the letters `T` and `Z` of a timestamp are read in either
//! case. The timestamp reads RFC 3339 date-times with a fraction of 1 to 9 digits and `Z` or a numeric offset; with
//! `Timestamp::parse_with` and [`TimeParseOptions::SHORT_FORMS`] also a space for `T` and a missing zone as UTC. Every
//! other spelling is refused with a [`ParseError`], which names the [`ValueKind`] and quotes at most 32 characters of
//! the input.
//!
//! ```
//! use network_inspector_values::{Ipv6Address, MacAddress, TimeParseOptions, Timestamp};
//!
//! let address: Ipv6Address = "2001:db8::1".parse()?;
//! assert_eq!(address.to_string(), "2001:DB8::1");
//!
//! let time: Timestamp = "2023-11-14T23:13:20+01:00".parse()?;
//! assert_eq!(time.to_string(), "2023-11-14T22:13:20.000000000Z");
//! assert_eq!(Timestamp::parse_with("2023-11-14 22:13:20", TimeParseOptions::SHORT_FORMS)?, time);
//!
//! let refusal = "00-1A-2B-3C-4D-5E".parse::<MacAddress>().unwrap_err();
//! assert_eq!(refusal.to_string(), "input '00-1A-2B-3C-4D-5E' is not a valid MAC address");
//! # Ok::<(), network_inspector_values::ParseError>(())
//! ```
//!
//! Classify: the addresses answer yes-or-no class questions by one mask compare each — a MAC address and an EUI-64
//! whether they are group or individual and locally administered or universal (a MAC address also broadcast), an IPv4
//! address whether it is private, loopback, multicast, link-local, or the limited broadcast address, an IPv6 address
//! whether it is loopback, multicast, link-local, unique local, or IPv4-mapped. [`Ipv6Address::groups`] gives its eight
//! 16-bit groups, first group first.
//!
//! ```
//! use network_inspector_values::{Ipv4Address, Ipv6Address};
//!
//! let private: Ipv4Address = "192.168.1.10".parse()?;
//! assert!(private.is_private());
//! let link: Ipv6Address = "fe80::1".parse()?;
//! assert!(link.is_link_local());
//! assert_eq!(link.groups(), [0xFE80, 0, 0, 0, 0, 0, 0, 1]);
//! # Ok::<(), network_inspector_values::ParseError>(())
//! ```
//!
//! Architecture: `docs/architecture.md` § Values.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "std")]
extern crate std;

mod bytes;
mod civil;
mod error;
mod eui64;
mod hex;
mod ipv4;
mod ipv6;
mod mac;
mod parse;
mod text;
mod time_parse;
mod time_text;
mod timestamp;
mod uuid;

pub use civil::{CivilTime, Weekday};
pub use error::{CivilField, LengthError, ParseError, RangeError, ValueKind};
pub use eui64::Eui64;
pub use hex::HexCase;
pub use ipv4::Ipv4Address;
pub use ipv6::Ipv6Address;
pub use mac::MacAddress;
pub use time_parse::TimeParseOptions;
pub use time_text::TimeTextOptions;
pub use timestamp::Timestamp;
pub use uuid::Uuid;

// region: Code tests

/// Code tests verifying compile-time `const` evaluation of the pure `text_len` and calendar APIs across all value
/// types.
#[cfg(test)]
mod tests {
    use super::{
        CivilField, CivilTime, Eui64, HexCase, Ipv4Address, Ipv6Address, MacAddress, RangeError, TimeTextOptions,
        Timestamp, Uuid, Weekday,
    };

    /// All six `text_len` methods, `Timestamp::to_civil`, `Timestamp::from_civil` (accepted and refused), and
    /// `CivilTime::weekday` evaluate in `const` contexts.
    #[test]
    fn text_len_and_calendar_apis_evaluate_in_const() {
        const MAC_LEN: usize = MacAddress::ZERO.text_len(HexCase::Upper);
        const EUI_LEN: usize = Eui64::ZERO.text_len(HexCase::Lower);
        const IPV4_LEN: usize = Ipv4Address::from_array([192, 168, 1, 10]).text_len();
        const IPV6_LEN: usize =
            Ipv6Address::from_u128(0x2001_0DB8_0000_0000_0000_0000_0000_0001).text_len(HexCase::Upper);
        const UUID_LEN: usize = Uuid::ZERO.text_len(HexCase::Lower);
        const TIME_LEN: usize = Timestamp::EPOCH.text_len(TimeTextOptions::new().no_zone_mark());

        const TIME_A: Timestamp = Timestamp::from_nanos(1_700_000_000_000_000_000);
        const CIVIL_A: CivilTime = TIME_A.to_civil();
        const DAY_A: Weekday = CIVIL_A.weekday();
        const ROUNDTRIP_A: Result<Timestamp, RangeError> = Timestamp::from_civil(CIVIL_A);
        const BAD_MONTH: Result<Timestamp, RangeError> = Timestamp::from_civil(CivilTime { month: 13, ..CIVIL_A });
        const OUT_OF_RANGE: Result<Timestamp, RangeError> = Timestamp::from_civil(CivilTime {
            year: 2262,
            month: 12,
            day: 31,
            hour: 0,
            minute: 0,
            second: 0,
            nanosecond: 0,
        });

        assert_eq!(
            (MAC_LEN, EUI_LEN, IPV4_LEN, IPV6_LEN, UUID_LEN, TIME_LEN),
            (17, 23, 12, 11, 36, 29)
        );
        assert_eq!(
            (CIVIL_A.year, CIVIL_A.month, CIVIL_A.day, DAY_A),
            (2023, 11, 14, Weekday::Tuesday)
        );
        assert_eq!(ROUNDTRIP_A, Ok(TIME_A));
        assert_eq!(BAD_MONTH, Err(RangeError::CivilField(CivilField::Month)));
        assert_eq!(OUT_OF_RANGE, Err(RangeError::TimeOutOfRange));
    }
}

// endregion: Code tests
