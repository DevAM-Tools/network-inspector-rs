// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of the hex texts: the text of a MAC address, an EUI-64, and a UUID, the letter case of the hex digits of
//! these three and of an IPv6 address, and a caller buffer longer than the text.
//!
//! Every text is read twice where the card allows it: written into a caller buffer by `format_into` and formatted by
//! the standard formatting traits (`{}`, `{:x}`, `{:X}`). The fixture bytes come from `docs/reference/fixtures.md`
//! § Values through [`common::fixtures`].
//!
//! Host effect: Contained — in-process formatting only.

pub mod common;

use common::fixtures::{EUI_A, IPV6_DOC, MAC_A, UUID_A};
use common::format_owned;
use network_inspector_values::{Eui64, HexCase, Ipv6Address, MacAddress, Uuid};

// region: Fixtures

/// The EUI-64 AA BB CC DD EE FF 00 11 of the letter-case cards: every hex letter A to F appears in it.
const EUI_LETTERS: [u8; 8] = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11];

// endregion: Fixtures

// region: Helpers

/// Checks that `text` holds no lower-case letter: every hex letter is upper case. `name` labels a failure.
fn assert_no_lower_case(name: &str, text: &str) {
    assert!(!text.bytes().any(|byte| byte.is_ascii_lowercase()), "{name}: {text}");
}

/// Checks that `text` holds no upper-case letter: every hex letter is lower case. `name` labels a failure.
fn assert_no_upper_case(name: &str, text: &str) {
    assert!(!text.bytes().any(|byte| byte.is_ascii_uppercase()), "{name}: {text}");
}

// endregion: Helpers

// region: MAC address

/// `mac-a` is written as six upper-case pairs with five colons: 17 characters, the leading zero kept.
// card: TEST-VALUES-MAC-TEXT
#[test]
fn mac_text_fixture_is_colon_separated_pairs() {
    let mac = MacAddress::from_array(MAC_A);

    let (written, _) = format_owned::<17>(|buffer| mac.format_into(buffer, HexCase::default()));
    let displayed = format!("{mac}");

    assert_eq!(written, Ok(String::from("00:1A:2B:3C:4D:5E")));
    assert_eq!(displayed, "00:1A:2B:3C:4D:5E");
    assert_eq!(displayed.len(), 17);
}

/// The addresses of all zero bits and of all one bits keep their first and last pair.
// card: TEST-VALUES-MAC-TEXT-EXTREMES
#[test]
fn mac_text_all_zero_and_all_one_bits_keep_every_pair() {
    let zero = MacAddress::ZERO;
    let ones = MacAddress::from_array([0xFF; 6]);

    let texts = (format!("{zero}"), format!("{ones}"));

    assert_eq!(texts.0, "00:00:00:00:00:00");
    assert_eq!(texts.1, "FF:FF:FF:FF:FF:FF");
}

// endregion: MAC address

// region: EUI-64

/// `eui-a` is written as eight pairs with seven colons: 23 characters, no colon at the end.
// card: TEST-VALUES-EUI64-TEXT
#[test]
fn eui64_text_fixture_has_no_trailing_colon() {
    let eui = Eui64::from_array(EUI_A);

    let (written, _) = format_owned::<23>(|buffer| eui.format_into(buffer, HexCase::default()));
    let displayed = format!("{eui}");

    assert_eq!(written, Ok(String::from("00:11:22:33:44:55:66:77")));
    assert_eq!(displayed, "00:11:22:33:44:55:66:77");
    assert_eq!(displayed.len(), 23);
    assert!(!displayed.ends_with(':'), "{displayed}");
}

// endregion: EUI-64

// region: UUID

/// `uuid-a` is written in network byte order in groups 8-4-4-4-12: 36 characters, hyphens at the positions 9, 14, 19,
/// and 24 (zero-based 8, 13, 18, 23), never the mixed byte order of a platform GUID.
// card: TEST-VALUES-UUID-TEXT
#[test]
fn uuid_text_fixture_is_network_order_groups() {
    let uuid = Uuid::from_array(UUID_A);

    let (written, _) = format_owned::<36>(|buffer| uuid.format_into(buffer, HexCase::default()));
    let displayed = format!("{uuid}");
    let hyphens: Vec<usize> = displayed
        .bytes()
        .enumerate()
        .filter(|&(_, byte)| byte == b'-')
        .map(|(index, _)| index)
        .collect();

    assert_eq!(written, Ok(String::from("01020304-0506-0708-090A-0B0C0D0E0F10")));
    assert_eq!(displayed, "01020304-0506-0708-090A-0B0C0D0E0F10");
    assert_eq!(displayed.len(), 36);
    assert_eq!(hyphens, [8, 13, 18, 23]);
}

// endregion: UUID

// region: Letter case

/// `mac-a`, the EUI-64 AA BB CC DD EE FF 00 11, `ipv6-doc`, and `uuid-a` formatted without an option: every hex
/// letter is upper case, through `{}` and through the default case.
// card: TEST-VALUES-HEX-UPPER
#[test]
fn hex_text_without_option_is_upper_case() {
    let mac = MacAddress::from_array(MAC_A);
    let eui = Eui64::from_array(EUI_LETTERS);
    let ipv6 = Ipv6Address::from_array(IPV6_DOC);
    let uuid = Uuid::from_array(UUID_A);

    let displayed = (format!("{mac}"), format!("{eui}"), format!("{ipv6}"), format!("{uuid}"));
    let (mac_written, _) = format_owned::<17>(|buffer| mac.format_into(buffer, HexCase::default()));
    let (eui_written, _) = format_owned::<23>(|buffer| eui.format_into(buffer, HexCase::default()));
    let (ipv6_written, _) = format_owned::<39>(|buffer| ipv6.format_into(buffer, HexCase::default()));
    let (uuid_written, _) = format_owned::<36>(|buffer| uuid.format_into(buffer, HexCase::default()));

    assert_eq!(displayed.0, "00:1A:2B:3C:4D:5E");
    assert_eq!(displayed.1, "AA:BB:CC:DD:EE:FF:00:11");
    assert_eq!(displayed.2, "2001:DB8::1");
    assert_eq!(displayed.3, "01020304-0506-0708-090A-0B0C0D0E0F10");
    assert_eq!(mac_written, Ok(displayed.0.clone()));
    assert_eq!(eui_written, Ok(displayed.1.clone()));
    assert_eq!(ipv6_written, Ok(displayed.2.clone()));
    assert_eq!(uuid_written, Ok(displayed.3.clone()));
    assert_no_lower_case("mac-a", &displayed.0);
    assert_no_lower_case("eui-64", &displayed.1);
    assert_no_lower_case("ipv6-doc", &displayed.2);
    assert_no_lower_case("uuid-a", &displayed.3);
}

/// The same four values formatted with lower case: every hex letter is lower case, digits and separators stay, and
/// the next call without an option gives upper case again.
// card: TEST-VALUES-HEX-LOWER
#[test]
fn hex_text_lower_case_does_not_stick() {
    let mac = MacAddress::from_array(MAC_A);
    let eui = Eui64::from_array(EUI_LETTERS);
    let ipv6 = Ipv6Address::from_array(IPV6_DOC);
    let uuid = Uuid::from_array(UUID_A);

    let (mac_lower, _) = format_owned::<17>(|buffer| mac.format_into(buffer, HexCase::Lower));
    let (eui_lower, _) = format_owned::<23>(|buffer| eui.format_into(buffer, HexCase::Lower));
    let (ipv6_lower, _) = format_owned::<39>(|buffer| ipv6.format_into(buffer, HexCase::Lower));
    let (uuid_lower, _) = format_owned::<36>(|buffer| uuid.format_into(buffer, HexCase::Lower));
    let lower_hex = (
        format!("{mac:x}"),
        format!("{eui:x}"),
        format!("{ipv6:x}"),
        format!("{uuid:x}"),
    );
    let upper_after = (format!("{mac}"), format!("{eui}"), format!("{ipv6}"), format!("{uuid}"));

    assert_eq!(mac_lower, Ok(String::from("00:1a:2b:3c:4d:5e")));
    assert_eq!(eui_lower, Ok(String::from("aa:bb:cc:dd:ee:ff:00:11")));
    assert_eq!(ipv6_lower, Ok(String::from("2001:db8::1")));
    assert_eq!(uuid_lower, Ok(String::from("01020304-0506-0708-090a-0b0c0d0e0f10")));
    assert_eq!(lower_hex.0, "00:1a:2b:3c:4d:5e");
    assert_eq!(lower_hex.1, "aa:bb:cc:dd:ee:ff:00:11");
    assert_eq!(lower_hex.2, "2001:db8::1");
    assert_eq!(lower_hex.3, "01020304-0506-0708-090a-0b0c0d0e0f10");
    assert_no_upper_case("mac-a", &lower_hex.0);
    assert_no_upper_case("eui-64", &lower_hex.1);
    assert_no_upper_case("ipv6-doc", &lower_hex.2);
    assert_no_upper_case("uuid-a", &lower_hex.3);
    assert_eq!(upper_after.0, "00:1A:2B:3C:4D:5E");
    assert_eq!(upper_after.1, "AA:BB:CC:DD:EE:FF:00:11");
    assert_eq!(upper_after.2, "2001:DB8::1");
    assert_eq!(upper_after.3, "01020304-0506-0708-090A-0B0C0D0E0F10");
}

// endregion: Letter case

// region: Caller buffer

/// `mac-a` into a buffer of 20 `#`: the call reports the 17 characters of the text, and the 3 bytes behind it keep
/// their `#`.
// card: TEST-VALUES-FORMAT-BUFFER-LARGER
#[test]
fn mac_format_into_larger_buffer_keeps_rest() {
    let mac = MacAddress::from_array(MAC_A);

    let (written, buffer) = format_owned::<20>(|buffer| mac.format_into(buffer, HexCase::default()));

    assert_eq!(written.map(|text| text.len()), Ok(17));
    assert_eq!(&buffer, b"00:1A:2B:3C:4D:5E###");
}

// endregion: Caller buffer
