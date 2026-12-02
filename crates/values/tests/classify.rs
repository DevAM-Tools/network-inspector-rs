// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of the classification of the four address types by the table `docs/reference/values.md`
//! § Classification: each class of a MAC address, an EUI-64, an IPv4 and an IPv6 address on an address inside it, the
//! first and last address of each prefix and the neighbours just outside, classes that hold at once; the eight groups
//! of an IPv6 address; and a list of setting texts checked one after the other, a refusal included.
//!
//! The values are written as text and parsed, so each test reads like its card; the parsers have their own cards. The
//! fixture bytes come from `docs/reference/fixtures.md` § Values through [`common::fixtures`].
//!
//! Host effect: Contained — in-process classification only.

pub mod common;

use common::fixtures::{EUI_A, IPV6_DOC, IPV6_MAPPED, MAC_A};
use core::str::FromStr;
use network_inspector_values::{Eui64, Ipv4Address, Ipv6Address, MacAddress, ParseError};

// region: Helpers

/// The five class answers of a MAC address in the order of the table: broadcast, group, individual, locally
/// administered, universal.
fn mac_classes(address: MacAddress) -> [bool; 5] {
    [
        address.is_broadcast(),
        address.is_group(),
        address.is_individual(),
        address.is_locally_administered(),
        address.is_universal(),
    ]
}

/// The four class answers of an EUI-64 in the order of the table: group, individual, locally administered, universal.
fn eui64_classes(identifier: Eui64) -> [bool; 4] {
    [
        identifier.is_group(),
        identifier.is_individual(),
        identifier.is_locally_administered(),
        identifier.is_universal(),
    ]
}

/// The five class answers of an IPv4 address in the order of the table: private, loopback, multicast, link-local,
/// broadcast.
fn ipv4_classes(address: Ipv4Address) -> [bool; 5] {
    [
        address.is_private(),
        address.is_loopback(),
        address.is_multicast(),
        address.is_link_local(),
        address.is_broadcast(),
    ]
}

/// The five class answers of an IPv6 address in the order of the table: loopback, multicast, link-local, unique
/// local, IPv4-mapped.
fn ipv6_classes(address: Ipv6Address) -> [bool; 5] {
    [
        address.is_loopback(),
        address.is_multicast(),
        address.is_link_local(),
        address.is_unique_local(),
        address.is_ipv4_mapped(),
    ]
}

/// Checks one class test: every text of `inside` parses as `T` and is in the class, and every text of `outside`
/// parses and is not. A failure names the class and the text.
fn assert_class<T>(class: &str, test: fn(T) -> bool, inside: &[&str], outside: &[&str])
where
    T: FromStr<Err = ParseError>,
{
    for text in inside {
        assert_eq!(text.parse::<T>().map(test), Ok(true), "{class}: {text} is inside");
    }
    for text in outside {
        assert_eq!(text.parse::<T>().map(test), Ok(false), "{class}: {text} is outside");
    }
}

// endregion: Helpers

// region: MAC address and EUI-64

/// A group address, the broadcast address, a local individual address, and `mac-a` answer every class by the table.
// card: TEST-VALUES-MAC-CLASS
#[test]
fn mac_each_class_matches_table() {
    let classes = [
        mac_classes("01:00:5E:00:00:01".parse().unwrap()),
        mac_classes("FF:FF:FF:FF:FF:FF".parse().unwrap()),
        mac_classes("02:00:00:00:00:01".parse().unwrap()),
        mac_classes(MacAddress::from_array(MAC_A)),
    ];

    assert_eq!(
        classes,
        [
            [false, true, false, false, true],
            [true, true, false, true, false],
            [false, false, true, true, false],
            [false, false, true, false, true],
        ]
    );
}

/// The broadcast address is broadcast, group, and local at once; one bit less at either end is no broadcast.
// card: TEST-VALUES-MAC-CLASS-OVERLAP
#[test]
fn mac_classes_overlap_and_broadcast_reads_all_bits() {
    let classes = [
        mac_classes("FF:FF:FF:FF:FF:FF".parse().unwrap()),
        mac_classes("FF:FF:FF:FF:FF:FE".parse().unwrap()),
        mac_classes("FE:FF:FF:FF:FF:FF".parse().unwrap()),
    ];

    assert_eq!(
        classes,
        [
            [true, true, false, true, false],
            [false, true, false, true, false],
            [false, false, true, true, false],
        ]
    );
}

/// The EUI-64 bits sit in the first of its eight bytes.
// card: TEST-VALUES-EUI64-CLASS
#[test]
fn eui64_each_class_matches_table() {
    let classes = [
        eui64_classes("01:00:00:00:00:00:00:00".parse().unwrap()),
        eui64_classes("02:00:00:00:00:00:00:01".parse().unwrap()),
        eui64_classes(Eui64::from_array(EUI_A)),
        eui64_classes("FF:FF:FF:FF:FF:FF:FF:FF".parse().unwrap()),
    ];

    assert_eq!(
        classes,
        [
            [true, false, false, true],
            [false, true, true, false],
            [false, true, false, true],
            [true, false, true, false],
        ]
    );
}

// endregion: MAC address and EUI-64

// region: IPv4 address

/// One address inside each range of the table is in that class and in no other.
// card: TEST-VALUES-IPV4-CLASS
#[test]
fn ipv4_each_class_matches_table() {
    let texts = [
        "10.1.2.3",
        "172.20.0.1",
        "192.168.1.10",
        "127.0.0.1",
        "224.0.0.1",
        "169.254.1.1",
        "255.255.255.255",
    ];

    let classes = texts.map(|text| ipv4_classes(text.parse().unwrap()));

    assert_eq!(
        classes,
        [
            [true, false, false, false, false],
            [true, false, false, false, false],
            [true, false, false, false, false],
            [false, true, false, false, false],
            [false, false, true, false, false],
            [false, false, false, true, false],
            [false, false, false, false, true],
        ]
    );
}

/// The first and last address of each prefix are inside, the addresses just before and after are outside; a directed
/// broadcast and the address below the limited broadcast are no broadcast.
// card: TEST-VALUES-IPV4-CLASS-EDGES
#[test]
fn ipv4_prefix_edges_and_neighbours() {
    assert_class(
        "private",
        Ipv4Address::is_private,
        &[
            "10.0.0.0",
            "10.255.255.255",
            "172.16.0.0",
            "172.31.255.255",
            "192.168.0.0",
            "192.168.255.255",
        ],
        &[
            "9.255.255.255",
            "11.0.0.0",
            "172.15.255.255",
            "172.32.0.0",
            "192.167.255.255",
            "192.169.0.0",
        ],
    );
    assert_class(
        "loopback",
        Ipv4Address::is_loopback,
        &["127.0.0.0", "127.255.255.255"],
        &["126.255.255.255", "128.0.0.0"],
    );
    assert_class(
        "multicast",
        Ipv4Address::is_multicast,
        &["224.0.0.0", "239.255.255.255"],
        &["223.255.255.255", "240.0.0.0"],
    );
    assert_class(
        "link-local",
        Ipv4Address::is_link_local,
        &["169.254.0.0", "169.254.255.255"],
        &["169.253.255.255", "169.255.0.0"],
    );
    assert_class(
        "broadcast",
        Ipv4Address::is_broadcast,
        &["255.255.255.255"],
        &["192.168.1.255", "255.255.255.254"],
    );
}

// endregion: IPv4 address

// region: IPv6 address

/// One address of each class of the table is in that class and in no other.
// card: TEST-VALUES-IPV6-CLASS
#[test]
fn ipv6_each_class_matches_table() {
    let classes = [
        ipv6_classes("::1".parse().unwrap()),
        ipv6_classes("ff02::1".parse().unwrap()),
        ipv6_classes("fe80::1".parse().unwrap()),
        ipv6_classes("fd00::1".parse().unwrap()),
        ipv6_classes(Ipv6Address::from_array(IPV6_MAPPED)),
    ];

    assert_eq!(
        classes,
        [
            [true, false, false, false, false],
            [false, true, false, false, false],
            [false, false, true, false, false],
            [false, false, false, true, false],
            [false, false, false, false, true],
        ]
    );
}

/// The first and last address of each prefix are inside, the addresses just before and after are outside; the
/// unspecified address, `::2`, and `1::1` are no loopback.
// card: TEST-VALUES-IPV6-CLASS-EDGES
#[test]
fn ipv6_prefix_edges_and_neighbours() {
    assert_class(
        "multicast",
        Ipv6Address::is_multicast,
        &["ff00::", "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"],
        &["feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"],
    );
    assert_class(
        "link-local",
        Ipv6Address::is_link_local,
        &["fe80::", "febf:ffff:ffff:ffff:ffff:ffff:ffff:ffff"],
        &["fe7f:ffff:ffff:ffff:ffff:ffff:ffff:ffff", "fec0::"],
    );
    assert_class(
        "unique local",
        Ipv6Address::is_unique_local,
        &["fc00::", "fdff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"],
        &["fbff:ffff:ffff:ffff:ffff:ffff:ffff:ffff", "fe00::"],
    );
    assert_class(
        "IPv4-mapped",
        Ipv6Address::is_ipv4_mapped,
        &["::ffff:0:0", "::ffff:ffff:ffff"],
        &["::fffe:ffff:ffff", "::1:0:0:0"],
    );
    assert_class("loopback", Ipv6Address::is_loopback, &["::1"], &["::", "::2", "1::1"]);
}

/// The groups of `ipv6-doc` come first group first.
// card: TEST-VALUES-IPV6-GROUPS
#[test]
fn ipv6_groups_first_group_first() {
    let groups = Ipv6Address::from_array(IPV6_DOC).groups();

    assert_eq!(groups, [0x2001, 0x0DB8, 0, 0, 0, 0, 0, 1]);
}

/// The groups of the lowest and the highest address are eight zeros and eight times 0xFFFF.
// card: TEST-VALUES-IPV6-GROUPS-EXTREMES
#[test]
fn ipv6_groups_of_lowest_and_highest_address() {
    let groups = (
        "::".parse::<Ipv6Address>().unwrap().groups(),
        "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"
            .parse::<Ipv6Address>()
            .unwrap()
            .groups(),
    );

    assert_eq!(groups, ([0; 8], [0xFFFF; 8]));
}

// endregion: IPv6 address

// region: Settings check

/// Checks each setting text one after the other, as a settings page checks a list of addresses: an accepted text
/// gives the text form and its classes among private and loopback; a refused one gives the refusal message, and the
/// check goes on with the next text.
fn check_settings(texts: &[&str]) -> Vec<String> {
    let mut answers = Vec::with_capacity(texts.len());
    for text in texts {
        let answer = match text.parse::<Ipv4Address>() {
            Ok(address) => {
                let class = match (address.is_private(), address.is_loopback()) {
                    (true, _) => "private",
                    (_, true) => "loopback",
                    _ => "other",
                };
                format!("{address} {class}")
            }
            Err(refusal) => format!("refused: {refusal}"),
        };
        answers.push(answer);
    }
    answers
}

/// A refused text in the middle of the list does not stop the check of the text behind it.
// card: TEST-VALUES-SCENARIO-CHECK-TEXT
#[test]
fn settings_check_goes_on_after_refusal() {
    let answers = check_settings(&["192.168.1.10", "10.0.0.300", "127.0.0.1"]);

    assert_eq!(
        answers,
        [
            "192.168.1.10 private",
            "refused: input '10.0.0.300' is not a valid IPv4 address",
            "127.0.0.1 loopback",
        ]
    );
}

// endregion: Settings check
