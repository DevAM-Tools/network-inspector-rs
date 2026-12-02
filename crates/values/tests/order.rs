// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of equality, order, and size of the six value types: values that differ in one bit, order by the integer
//! form across halves and signs, the size of each value, and values counted per address and listed in order, as an
//! analysis groups packets by source address.

pub mod common;

use common::fixtures::{EUI_A, IPV4_A, IPV6_DOC, MAC_A, TIME_A_NANOS, UUID_A};
use network_inspector_values::{Eui64, Ipv4Address, Ipv6Address, MacAddress, Timestamp, Uuid};

// region: Helpers

/// The address 10.0.0.2 as its integer form.
const TEN_0_0_2: u32 = 0x0A00_0002;

/// The address 10.0.0.10 as its integer form; its text sorts before 10.0.0.2, its integer after.
const TEN_0_0_10: u32 = 0x0A00_000A;

/// Counts the packets per source address and lists the addresses in ascending order, the way an analysis groups
/// packets: sort by the value's order, then merge each run of equal values into one entry with its count.
fn count_per_address(sources: &[Ipv4Address]) -> Vec<(Ipv4Address, usize)> {
    let mut sorted = sources.to_vec();
    sorted.sort_unstable();

    let mut counts: Vec<(Ipv4Address, usize)> = Vec::new();
    for address in sorted {
        match counts.last_mut() {
            Some((last, count)) if *last == address => *count += 1,
            _ => counts.push((address, 1)),
        }
    }
    counts
}

// endregion: Helpers

// region: Group and sort

/// Three packets from two sources group into two entries in integer order; an empty list gives no entry and a single
/// packet one entry.
// card: TEST-VALUES-SCENARIO-GROUP-SORT
#[test]
fn count_per_address_groups_equal_values_in_integer_order() {
    let low = Ipv4Address::from_u32(TEN_0_0_2);
    let high = Ipv4Address::from_u32(TEN_0_0_10);
    let three = [low, high, Ipv4Address::from_u32(TEN_0_0_2)];

    let three_counts = count_per_address(&three);
    let empty_counts = count_per_address(&[]);
    let one_counts = count_per_address(&[low]);

    assert_eq!(three_counts, [(low, 2), (high, 1)]);
    assert_eq!(empty_counts, []);
    assert_eq!(one_counts, [(low, 1)]);
}

// endregion: Group and sort

// region: Equality

/// Returns `bytes` with the lowest bit of byte `index` flipped.
fn flip_lowest_bit<const N: usize>(bytes: [u8; N], index: usize) -> [u8; N] {
    let mut flipped = bytes;
    flipped[index] ^= 0x01;
    flipped
}

/// Each fixture equals itself and differs from the same value with its lowest bit flipped; IPv6 and UUID also differ
/// when the lowest bit of their first half (byte 7) is flipped.
// card: TEST-VALUES-EQUALITY-LAST-BIT
#[test]
fn equality_lowest_bit_flipped_is_not_equal() {
    let mac = MacAddress::from_array(MAC_A);
    let eui = Eui64::from_array(EUI_A);
    let ipv4 = Ipv4Address::from_array(IPV4_A);
    let ipv6 = Ipv6Address::from_array(IPV6_DOC);
    let uuid = Uuid::from_array(UUID_A);
    let time = Timestamp::from_nanos(TIME_A_NANOS);

    let same = [
        mac == MacAddress::from_array(MAC_A),
        eui == Eui64::from_array(EUI_A),
        ipv4 == Ipv4Address::from_array(IPV4_A),
        ipv6 == Ipv6Address::from_array(IPV6_DOC),
        uuid == Uuid::from_array(UUID_A),
        time == Timestamp::from_nanos(TIME_A_NANOS),
    ];
    let lowest_bit_differs = [
        mac != MacAddress::from_array(flip_lowest_bit(MAC_A, 5)),
        eui != Eui64::from_array(flip_lowest_bit(EUI_A, 7)),
        ipv4 != Ipv4Address::from_array(flip_lowest_bit(IPV4_A, 3)),
        ipv6 != Ipv6Address::from_array(flip_lowest_bit(IPV6_DOC, 15)),
        uuid != Uuid::from_array(flip_lowest_bit(UUID_A, 15)),
        time != Timestamp::from_nanos(TIME_A_NANOS ^ 1),
    ];
    let first_half_differs = [
        ipv6 != Ipv6Address::from_array(flip_lowest_bit(IPV6_DOC, 7)),
        uuid != Uuid::from_array(flip_lowest_bit(UUID_A, 7)),
    ];

    assert_eq!(same, [true; 6], "mac, eui-64, ipv4, ipv6, uuid, timestamp");
    assert_eq!(
        lowest_bit_differs, [true; 6],
        "mac, eui-64, ipv4, ipv6, uuid, timestamp"
    );
    assert_eq!(first_half_differs, [true; 2], "ipv6, uuid");
}

// endregion: Equality

// region: Order

/// The address 9.255.255.255 as its integer form; its text sorts after 10.0.0.x, its integer before.
const NINE_255_255_255: u32 = 0x09FF_FFFF;

/// 10.0.0.10, 9.255.255.255, and 10.0.0.2 sort by their integers; for each type the value of 1 orders before the value
/// of 2.
// card: TEST-VALUES-ORDER
#[test]
fn order_follows_integer_form() {
    let mut addresses = [
        Ipv4Address::from_u32(TEN_0_0_10),
        Ipv4Address::from_u32(NINE_255_255_255),
        Ipv4Address::from_u32(TEN_0_0_2),
    ];
    let mac = (
        MacAddress::try_from_u64(1).unwrap(),
        MacAddress::try_from_u64(2).unwrap(),
    );

    addresses.sort_unstable();
    let one_before_two = [
        mac.0 < mac.1,
        Eui64::from_u64(1) < Eui64::from_u64(2),
        Ipv4Address::from_u32(1) < Ipv4Address::from_u32(2),
        Ipv6Address::from_u128(1) < Ipv6Address::from_u128(2),
        Uuid::from_u128(1) < Uuid::from_u128(2),
        Timestamp::from_nanos(1) < Timestamp::from_nanos(2),
    ];

    assert_eq!(
        addresses.map(Ipv4Address::to_u32),
        [NINE_255_255_255, TEN_0_0_2, TEN_0_0_10]
    );
    assert_eq!(one_before_two, [true; 6], "mac, eui-64, ipv4, ipv6, uuid, timestamp");
}

/// The first half of a 128-bit value outweighs the second, bytes compare unsigned, and time compares signed:
/// `::ffff:ffff:ffff:ffff` < `0:0:0:1::`, UUID 7F FF … FF < 80 00 … 00, −1 ns < 0 ns, and `1::` < `1::1`.
// card: TEST-VALUES-ORDER-HALVES-SIGN
#[test]
fn order_by_high_half_unsigned_bytes_and_signed_time() {
    let low_half_full = Ipv6Address::from_u128(0xFFFF_FFFF_FFFF_FFFF);
    let high_half_one = Ipv6Address::from_u128(1 << 64);
    let mut uuid_7f = [0xFF; 16];
    uuid_7f[0] = 0x7F;
    let mut uuid_80 = [0x00; 16];
    uuid_80[0] = 0x80;
    let one_colon_colon = Ipv6Address::from_u128(0x0001 << 112);
    let one_colon_colon_one = Ipv6Address::from_u128((0x0001 << 112) | 1);

    let ordered = [
        low_half_full < high_half_one,
        Uuid::from_array(uuid_80) > Uuid::from_array(uuid_7f),
        Timestamp::from_nanos(-1) < Timestamp::from_nanos(0),
        one_colon_colon_one > one_colon_colon,
    ];

    assert_eq!(
        ordered, [true; 4],
        "ipv6 halves, uuid sign bit, timestamp sign, ipv6 equal first halves"
    );
}

// endregion: Order

// region: Size

/// Compiles only for a type that is plain data: copied bit by bit (so it owns no heap memory), shareable between
/// threads, and free of borrows of a shorter life.
fn assert_plain_data<T: Copy + Send + Sync + 'static>() {}

/// MAC address, EUI-64, and timestamp take at most 8 bytes, IPv4 4, IPv6 and UUID 16; every type is plain data without
/// a pointer.
// card: TEST-VALUES-SIZE
#[test]
fn size_of_each_type_is_its_integer() {
    let small = [size_of::<MacAddress>(), size_of::<Eui64>(), size_of::<Timestamp>()];
    let exact = [size_of::<Ipv4Address>(), size_of::<Ipv6Address>(), size_of::<Uuid>()];
    assert_plain_data::<MacAddress>();
    assert_plain_data::<Eui64>();
    assert_plain_data::<Ipv4Address>();
    assert_plain_data::<Ipv6Address>();
    assert_plain_data::<Uuid>();
    assert_plain_data::<Timestamp>();

    assert!(small.iter().all(|&size| size <= 8), "mac, eui-64, timestamp: {small:?}");
    assert_eq!(exact, [4, 16, 16], "ipv4, ipv6, uuid");
}

// endregion: Size
