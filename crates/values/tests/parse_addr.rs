// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests that parse the five address types from text — MAC address, EUI-64, IPv4 and IPv6 address, and UUID — in
//! their accepted forms and their refused spellings and lengths; the quote of a refused input at its cut; and equality
//! and hash of parsed and created values.
//!
//! A refusal is read through the form that gives a message: the `Display` text of [`ParseError`]. The fixture bytes
//! come from `docs/reference/fixtures.md` § Values through [`common::fixtures`].
//!
//! Host effect: Contained — in-process parsing only.

pub mod common;

use common::fixtures::{EUI_A, IPV4_A, IPV6_DOC, MAC_A, UUID_A};
use core::fmt::Debug;
use core::hash::{BuildHasher, Hash};
use core::str::FromStr;
use network_inspector_values::{Eui64, Ipv4Address, Ipv6Address, MacAddress, ParseError, Timestamp, Uuid, ValueKind};
use std::collections::HashSet;
use std::hash::RandomState;

// region: Helpers

/// Parses each of `texts` as `T` and checks that each is refused with `kind`; the text labels a failure.
fn assert_refused<T>(kind: ValueKind, texts: &[&str])
where
    T: FromStr<Err = ParseError> + PartialEq + Debug,
{
    for text in texts {
        let refused = text.parse::<T>().map_err(|error| error.kind());

        assert_eq!(refused, Err(kind), "{text:?}");
    }
}

/// Parses `text` as a MAC address and returns the message of the refusal, or the value when it was accepted.
fn mac_message(text: &str) -> Result<MacAddress, String> {
    text.parse::<MacAddress>().map_err(|error| error.to_string())
}

/// The message of a refused MAC address whose quote is `quote`.
fn mac_refusal(quote: &str) -> Result<MacAddress, String> {
    Err(format!("input '{quote}' is not a valid MAC address"))
}

// endregion: Helpers

// region: MAC address

/// `00:1a:2B:3c:4D:5e` in mixed case is parsed and equals `mac-a`.
// card: TEST-VALUES-MAC-PARSE
#[test]
fn mac_parse_mixed_case_equals_fixture() {
    let parsed = "00:1a:2B:3c:4D:5e".parse::<MacAddress>();

    assert_eq!(parsed, Ok(MacAddress::from_array(MAC_A)));
}

/// Hyphens, dotted groups, no separator, a non-hex digit, and five colons in other places are each refused.
// card: TEST-VALUES-MAC-PARSE-FORMS
#[test]
fn mac_parse_other_spellings_are_refused() {
    let texts = [
        "00-1A-2B-3C-4D-5E",
        "001A.2B3C.4D5E",
        "001A2B3C4D5E",
        "00:1A:2B:3C:4D:5G",
        "001A:2B:3C:4D:5E:",
    ];

    assert_refused::<MacAddress>(ValueKind::MacAddress, &texts);
}

/// A missing digit, an extra digit, a pair of one digit, and the empty text are each refused.
// card: TEST-VALUES-MAC-PARSE-LENGTH
#[test]
fn mac_parse_wrong_length_is_refused() {
    let texts = ["00:1A:2B:3C:4D:5", "00:1A:2B:3C:4D:5E0", "0:1A:2B:3C:4D:5E", ""];

    assert_refused::<MacAddress>(ValueKind::MacAddress, &texts);
}

// endregion: MAC address

// region: EUI-64

/// `00:11:22:33:44:55:66:77` is parsed and equals `eui-a`.
// card: TEST-VALUES-EUI64-PARSE
#[test]
fn eui64_parse_equals_fixture() {
    let parsed = "00:11:22:33:44:55:66:77".parse::<Eui64>();

    assert_eq!(parsed, Ok(Eui64::from_array(EUI_A)));
}

/// Seven pairs, hyphens, nine pairs, a non-hex digit, and seven colons in other places are each refused.
// card: TEST-VALUES-EUI64-PARSE-FORMS
#[test]
fn eui64_parse_other_spellings_are_refused() {
    let texts = [
        "00:11:22:33:44:55:66",
        "00-11-22-33-44-55-66-77",
        "00:11:22:33:44:55:66:77:88",
        "00:11:22:33:44:55:66:7G",
        "0011:22:33:44:55:66:77:",
    ];

    assert_refused::<Eui64>(ValueKind::Eui64, &texts);
}

// endregion: EUI-64

// region: IPv4 address

/// `192.168.1.10` is parsed and equals `ipv4-a`.
// card: TEST-VALUES-IPV4-PARSE
#[test]
fn ipv4_parse_equals_fixture() {
    let parsed = "192.168.1.10".parse::<Ipv4Address>();

    assert_eq!(parsed, Ok(Ipv4Address::from_array(IPV4_A)));
}

/// A letter, a sign, inner whitespace, a hex octet, and a single integer are each refused.
// card: TEST-VALUES-IPV4-PARSE-FORMS
#[test]
fn ipv4_parse_other_spellings_are_refused() {
    let texts = ["1.2.3.a", "+1.2.3.4", "1.2. 3.4", "0x1.2.3.4", "3232235786"];

    assert_refused::<Ipv4Address>(ValueKind::Ipv4Address, &texts);
}

/// `255.255.255.255` is accepted; an octet of 256, three or five octets, and an empty octet anywhere are refused.
// card: TEST-VALUES-IPV4-PARSE-OCTETS
#[test]
fn ipv4_parse_octet_range_and_count() {
    let widest = "255.255.255.255".parse::<Ipv4Address>();
    let texts = ["256.0.0.1", "1.2.3", "1.2.3.4.5", "1..2.3", ".1.2.3", "1.2.3."];

    assert_eq!(widest, Ok(Ipv4Address::from_u32(u32::MAX)));
    assert_refused::<Ipv4Address>(ValueKind::Ipv4Address, &texts);
}

/// `0.0.0.0` and `10.0.0.1` are accepted; every octet with a leading zero is refused.
// card: TEST-VALUES-IPV4-PARSE-ZEROS
#[test]
fn ipv4_parse_leading_zero_is_refused() {
    let zero = "0.0.0.0".parse::<Ipv4Address>();
    let ten = "10.0.0.1".parse::<Ipv4Address>();
    let texts = ["192.168.001.010", "01.2.3.4", "00.0.0.0", "0000000255.0.0.1"];

    assert_eq!(zero, Ok(Ipv4Address::ZERO));
    assert_eq!(ten, Ok(Ipv4Address::from_array([10, 0, 0, 1])));
    assert_refused::<Ipv4Address>(ValueKind::Ipv4Address, &texts);
}

// endregion: IPv4 address

// region: IPv6 address

/// The compressed form `2001:db8::1` and the full form with every leading zero both equal `ipv6-doc`.
// card: TEST-VALUES-IPV6-PARSE
#[test]
fn ipv6_parse_compressed_and_full_equal_fixture() {
    let compressed = "2001:db8::1".parse::<Ipv6Address>();
    let full = "2001:0DB8:0000:0000:0000:0000:0000:0001".parse::<Ipv6Address>();

    let fixture = Ok(Ipv6Address::from_array(IPV6_DOC));
    assert_eq!((compressed, full), (fixture, fixture));
}

/// A second `::`, a dotted IPv4 tail, a zone, brackets, and a non-hex digit are each refused.
// card: TEST-VALUES-IPV6-PARSE-FORMS
#[test]
fn ipv6_parse_other_spellings_are_refused() {
    let texts = [
        "1::2::3",
        "::ffff:192.0.2.1",
        "fe80::1%eth0",
        "[2001:db8::1]",
        "2001:db8::g",
    ];

    assert_refused::<Ipv6Address>(ValueKind::Ipv6Address, &texts);
}

/// `::` is all zero and `1:2:3:4:5:6:7::` ends in one zero group; `::` with eight groups, seven groups without `::`,
/// nine groups, a five-digit group, and a single leading colon are refused.
// card: TEST-VALUES-IPV6-PARSE-GROUPS
#[test]
fn ipv6_parse_group_count_and_width() {
    let all_zero = "::".parse::<Ipv6Address>();
    let one_zero = "1:2:3:4:5:6:7::".parse::<Ipv6Address>();
    let texts = [
        "1:2:3:4:5:6:7:8::",
        "1:2:3:4:5:6:7",
        "1:2:3:4:5:6:7:8:9",
        "12345::1",
        ":1:2:3:4:5:6:7",
    ];

    assert_eq!(all_zero, Ok(Ipv6Address::ZERO));
    assert_eq!(
        one_zero,
        Ok(Ipv6Address::from_u128(0x0001_0002_0003_0004_0005_0006_0007_0000))
    );
    assert_refused::<Ipv6Address>(ValueKind::Ipv6Address, &texts);
}

// endregion: IPv6 address

// region: UUID

/// `01020304-0506-0708-090a-0b0c0d0e0f10` is parsed and equals `uuid-a`: no group is swapped.
// card: TEST-VALUES-UUID-PARSE
#[test]
fn uuid_parse_equals_fixture() {
    let parsed = "01020304-0506-0708-090a-0b0c0d0e0f10".parse::<Uuid>();

    assert_eq!(parsed, Ok(Uuid::from_array(UUID_A)));
}

/// Braces, the URN prefix, no hyphens, hyphens in other places, 35 and 37 characters, and a non-hex digit are each
/// refused.
// card: TEST-VALUES-UUID-PARSE-FORMS
#[test]
fn uuid_parse_other_spellings_are_refused() {
    let texts = [
        "{01020304-0506-0708-090A-0B0C0D0E0F10}",
        "urn:uuid:01020304-0506-0708-090A-0B0C0D0E0F10",
        "0102030405060708090A0B0C0D0E0F10",
        "01020304-0506-0708-090A0B0C-0D0E0F10",
        "01020304-0506-0708-090A-0B0C0D0E0F1",
        "01020304-0506-0708-090A-0B0C0D0E0F100",
        "01020304-0506-0708-090A-0B0C0D0E0F1G",
    ];

    assert_refused::<Uuid>(ValueKind::Uuid, &texts);
}

// endregion: UUID

// region: Quote

/// 32 characters `a` are quoted whole without `…`; 33 are quoted as 32 and `…`.
// card: TEST-VALUES-PARSE-QUOTE-CUT
#[test]
fn quote_cut_after_32_characters() {
    let exact = "a".repeat(32);
    let over = "a".repeat(33);

    let messages = (mac_message(&exact), mac_message(&over));

    assert_eq!(messages, (mac_refusal(&exact), mac_refusal(&format!("{exact}…"))));
}

/// 31 `a`, U+1F600, and `b` are quoted as 31 `a`, U+1F600, and `…`; 32 `a` and U+1F600 as 32 `a` and `…`: the cut
/// counts characters, never bytes or 16-bit units.
// card: TEST-VALUES-PARSE-QUOTE-WIDE
#[test]
fn quote_counts_characters_not_bytes() {
    let a31 = "a".repeat(31);
    let a32 = "a".repeat(32);
    let wide_inside = format!("{a31}\u{1F600}b");
    let wide_behind = format!("{a32}\u{1F600}");

    let messages = (mac_message(&wide_inside), mac_message(&wide_behind));

    assert_eq!(
        messages,
        (
            mac_refusal(&format!("{a31}\u{1F600}…")),
            mac_refusal(&format!("{a32}…"))
        )
    );
}

// endregion: Quote

// region: Equality

/// Checks that two values made by `make` are equal, hash alike under one hasher, and fill a hash set once. `name`
/// labels a failure.
fn assert_one_entry<T>(name: &str, make: impl Fn() -> T)
where
    T: Copy + Eq + Hash + Debug,
{
    let state = RandomState::new();
    let (first, second) = (make(), make());

    let set: HashSet<T> = [first, second].into_iter().collect();

    assert_eq!(first, second, "{name}");
    assert_eq!(state.hash_one(first), state.hash_one(second), "{name} hash");
    assert_eq!(set.len(), 1, "{name} set");
}

/// The lower-case and the upper-case text of `mac-a` parse to equal values with equal hash codes that fill a hash set
/// once; so do two values of each of the six types created from the integer 1.
// card: TEST-VALUES-EQUALITY
#[test]
fn equality_and_hash_follow_the_bits() {
    let lower = "00:1a:2b:3c:4d:5e".parse::<MacAddress>().unwrap();
    let upper = "00:1A:2B:3C:4D:5E".parse::<MacAddress>().unwrap();
    let state = RandomState::new();

    let set: HashSet<MacAddress> = [lower, upper].into_iter().collect();

    assert_eq!(lower, upper);
    assert_eq!(state.hash_one(lower), state.hash_one(upper));
    assert_eq!(set.len(), 1);
    assert_one_entry("mac", || MacAddress::try_from_u64(1).unwrap());
    assert_one_entry("eui", || Eui64::from_u64(1));
    assert_one_entry("ipv4", || Ipv4Address::from_u32(1));
    assert_one_entry("ipv6", || Ipv6Address::from_u128(1));
    assert_one_entry("uuid", || Uuid::from_u128(1));
    assert_one_entry("time", || Timestamp::from_nanos(1));
}

// endregion: Equality
