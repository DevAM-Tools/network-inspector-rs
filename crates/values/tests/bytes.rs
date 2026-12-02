// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of the binary form of the six value types: writing a value into a caller buffer (longer, shorter, and
//! exactly as long as the binary form), the binary form as a value of its own, creating a value from too few bytes and
//! from random bytes, the signed big-endian form of a timestamp, and writing addresses into a frame header.
//!
//! The fixture bytes come from `docs/reference/fixtures.md` § Values through [`common::fixtures`].

pub mod common;

use common::fixtures::{
    EUI_A, IPV4_A, IPV6_DOC, MAC_A, TIME_A_BYTES, TIME_A_NANOS, TIME_MAX_NANOS, UUID_A, XorShift64,
};
use network_inspector_values::{Eui64, Ipv4Address, Ipv6Address, LengthError, MacAddress, Timestamp, Uuid};

// region: Fixtures

/// Fill byte of the destination buffers: every byte still equal to it after a write was left alone.
const FILL: u8 = 0xAA;

// endregion: Fixtures

// region: Helpers

/// Turns a refusal into its two lengths `(needed, available)`, so a test can compare the whole result exactly.
fn lengths<T>(result: Result<T, LengthError>) -> Result<T, (usize, usize)> {
    result.map_err(|error| (error.needed(), error.available()))
}

/// Checks one write into a 20-byte buffer filled with [`FILL`]: the call reports the fixture's byte count, the buffer
/// starts with the fixture, and every byte behind it is still [`FILL`]. `name` labels a failure.
fn assert_written_in_front(name: &str, written: Result<usize, LengthError>, buffer: &[u8; 20], fixture: &[u8]) {
    assert_eq!(lengths(written), Ok(fixture.len()), "{name}: count");
    assert_eq!(&buffer[..fixture.len()], fixture, "{name}: front {buffer:02X?}");
    assert!(
        buffer[fixture.len()..].iter().all(|&byte| byte == FILL),
        "{name}: rest {buffer:02X?}"
    );
}

// endregion: Helpers

// region: Write into a buffer

/// A write into a buffer longer than the binary form fills exactly the first bytes in network byte order.
// card: TEST-VALUES-TO-BYTES
#[test]
fn write_bytes_long_buffer_writes_fixture_in_front_and_keeps_rest() {
    let mut mac = [FILL; 20];
    let mut eui = [FILL; 20];
    let mut ipv4 = [FILL; 20];
    let mut ipv6 = [FILL; 20];
    let mut uuid = [FILL; 20];

    let mac_written = MacAddress::from_array(MAC_A).write_bytes(&mut mac);
    let eui_written = Eui64::from_array(EUI_A).write_bytes(&mut eui);
    let ipv4_written = Ipv4Address::from_array(IPV4_A).write_bytes(&mut ipv4);
    let ipv6_written = Ipv6Address::from_array(IPV6_DOC).write_bytes(&mut ipv6);
    let uuid_written = Uuid::from_array(UUID_A).write_bytes(&mut uuid);

    assert_written_in_front("mac-a", mac_written, &mac, &MAC_A);
    assert_written_in_front("eui-a", eui_written, &eui, &EUI_A);
    assert_written_in_front("ipv4-a", ipv4_written, &ipv4, &IPV4_A);
    assert_written_in_front("ipv6-doc", ipv6_written, &ipv6, &IPV6_DOC);
    assert_written_in_front("uuid-a", uuid_written, &uuid, &UUID_A);
}

/// A buffer one byte shorter than the binary form is refused with both lengths and stays untouched.
// card: TEST-VALUES-TO-BYTES-SHORT
#[test]
fn write_bytes_buffer_one_short_is_refused_and_writes_nothing() {
    let mut mac = [FILL; 5];
    let mut eui = [FILL; 7];
    let mut ipv4 = [FILL; 3];
    let mut ipv6 = [FILL; 15];
    let mut uuid = [FILL; 15];

    let mac_written = MacAddress::from_array(MAC_A).write_bytes(&mut mac);
    let eui_written = Eui64::from_array(EUI_A).write_bytes(&mut eui);
    let ipv4_written = Ipv4Address::from_array(IPV4_A).write_bytes(&mut ipv4);
    let ipv6_written = Ipv6Address::from_array(IPV6_DOC).write_bytes(&mut ipv6);
    let uuid_written = Uuid::from_array(UUID_A).write_bytes(&mut uuid);

    assert_eq!(lengths(mac_written), Err((6, 5)), "mac-a");
    assert_eq!(lengths(eui_written), Err((8, 7)), "eui-a");
    assert_eq!(lengths(ipv4_written), Err((4, 3)), "ipv4-a");
    assert_eq!(lengths(ipv6_written), Err((16, 15)), "ipv6-doc");
    assert_eq!(lengths(uuid_written), Err((16, 15)), "uuid-a");
    assert_eq!(mac, [FILL; 5], "mac-a buffer");
    assert_eq!(eui, [FILL; 7], "eui-a buffer");
    assert_eq!(ipv4, [FILL; 3], "ipv4-a buffer");
    assert_eq!(ipv6, [FILL; 15], "ipv6-doc buffer");
    assert_eq!(uuid, [FILL; 15], "uuid-a buffer");
}

/// A buffer exactly as long as the binary form is accepted and ends up equal to the fixture.
// card: TEST-VALUES-TO-BYTES-EXACT
#[test]
fn write_bytes_exact_buffer_writes_whole_fixture() {
    let mut mac = [FILL; 6];
    let mut eui = [FILL; 8];
    let mut ipv4 = [FILL; 4];
    let mut ipv6 = [FILL; 16];
    let mut uuid = [FILL; 16];

    let mac_written = MacAddress::from_array(MAC_A).write_bytes(&mut mac);
    let eui_written = Eui64::from_array(EUI_A).write_bytes(&mut eui);
    let ipv4_written = Ipv4Address::from_array(IPV4_A).write_bytes(&mut ipv4);
    let ipv6_written = Ipv6Address::from_array(IPV6_DOC).write_bytes(&mut ipv6);
    let uuid_written = Uuid::from_array(UUID_A).write_bytes(&mut uuid);

    assert_eq!((lengths(mac_written), mac), (Ok(6), MAC_A), "mac-a");
    assert_eq!((lengths(eui_written), eui), (Ok(8), EUI_A), "eui-a");
    assert_eq!((lengths(ipv4_written), ipv4), (Ok(4), IPV4_A), "ipv4-a");
    assert_eq!((lengths(ipv6_written), ipv6), (Ok(16), IPV6_DOC), "ipv6-doc");
    assert_eq!((lengths(uuid_written), uuid), (Ok(16), UUID_A), "uuid-a");
}

/// Each value gives its binary form as an array of its own, exactly as long as the type's byte count and equal to the
/// bytes a buffer write of the same value gives.
// card: TEST-VALUES-TO-BYTES-OWN
#[test]
fn to_bytes_equals_buffer_write_and_has_byte_count() {
    let mac = MacAddress::from_array(MAC_A);
    let eui = Eui64::from_array(EUI_A);
    let ipv4 = Ipv4Address::from_array(IPV4_A);
    let ipv6 = Ipv6Address::from_array(IPV6_DOC);
    let uuid = Uuid::from_array(UUID_A);
    let time = Timestamp::from_nanos(TIME_A_NANOS);
    let mut mac_buffer = [FILL; 6];
    let mut eui_buffer = [FILL; 8];
    let mut ipv4_buffer = [FILL; 4];
    let mut ipv6_buffer = [FILL; 16];
    let mut uuid_buffer = [FILL; 16];
    let mut time_buffer = [FILL; 8];

    let own = (
        mac.to_bytes(),
        eui.to_bytes(),
        ipv4.to_bytes(),
        ipv6.to_bytes(),
        uuid.to_bytes(),
        time.to_bytes(),
    );
    let written = [
        lengths(mac.write_bytes(&mut mac_buffer)),
        lengths(eui.write_bytes(&mut eui_buffer)),
        lengths(ipv4.write_bytes(&mut ipv4_buffer)),
        lengths(ipv6.write_bytes(&mut ipv6_buffer)),
        lengths(uuid.write_bytes(&mut uuid_buffer)),
        lengths(time.write_bytes(&mut time_buffer)),
    ];

    let own_lengths = [
        own.0.len(),
        own.1.len(),
        own.2.len(),
        own.3.len(),
        own.4.len(),
        own.5.len(),
    ];
    assert_eq!(own_lengths, [6, 8, 4, 16, 16, 8]);
    assert_eq!(written, [Ok(6), Ok(8), Ok(4), Ok(16), Ok(16), Ok(8)]);
    assert_eq!(own.0, mac_buffer, "mac-a");
    assert_eq!(own.1, eui_buffer, "eui-a");
    assert_eq!(own.2, ipv4_buffer, "ipv4-a");
    assert_eq!(own.3, ipv6_buffer, "ipv6-doc");
    assert_eq!(own.4, uuid_buffer, "uuid-a");
    assert_eq!(own.5, time_buffer, "time-a");
}

// endregion: Write into a buffer

// region: Timestamp binary form

/// The timestamp is read as a signed count in network byte order: the `time-a` bytes, eight FF bytes (−1 ns), and the
/// bytes `time-max` writes.
// card: TEST-VALUES-TIME-FROM-BYTES
#[test]
fn timestamp_from_bytes_reads_signed_big_endian() {
    let mut max_bytes = [FILL; 8];
    let max_written = Timestamp::from_nanos(TIME_MAX_NANOS).write_bytes(&mut max_bytes);

    let time_a = Timestamp::from_bytes(&TIME_A_BYTES);
    let minus_one = Timestamp::from_bytes(&[0xFF; 8]);
    let max = Timestamp::from_bytes(&max_bytes);

    assert_eq!(lengths(max_written), Ok(8));
    assert_eq!(lengths(time_a), Ok(Timestamp::from_nanos(TIME_A_NANOS)), "time-a");
    assert_eq!(lengths(minus_one), Ok(Timestamp::from_nanos(-1)), "-1 ns");
    assert_eq!(lengths(max), Ok(Timestamp::from_nanos(TIME_MAX_NANOS)), "time-max");
}

/// Seven bytes and the empty sequence are refused; nine bytes give `time-a` from the first eight.
// card: TEST-VALUES-TIME-READ-LENGTH
#[test]
fn timestamp_from_bytes_needs_eight_and_ignores_the_rest() {
    let seven = &TIME_A_BYTES[..7];
    let nine = [0x17, 0x97, 0x9C, 0xFE, 0x36, 0x2A, 0x00, 0x00, 0xFF];

    let from_seven = Timestamp::from_bytes(seven);
    let from_empty = Timestamp::from_bytes(&[]);
    let from_nine = Timestamp::from_bytes(&nine);

    assert_eq!(lengths(from_seven), Err((8, 7)), "seven bytes");
    assert_eq!(lengths(from_empty), Err((8, 0)), "empty");
    assert_eq!(
        lengths(from_nine),
        Ok(Timestamp::from_nanos(TIME_A_NANOS)),
        "nine bytes"
    );
}

/// `time-a` and −1 ns are written as their signed count in network byte order.
// card: TEST-VALUES-TIME-BINARY
#[test]
fn timestamp_write_bytes_writes_signed_big_endian() {
    let mut time_a = [FILL; 8];
    let mut minus_one = [FILL; 8];

    let time_a_written = Timestamp::from_nanos(TIME_A_NANOS).write_bytes(&mut time_a);
    let minus_one_written = Timestamp::from_nanos(-1).write_bytes(&mut minus_one);

    assert_eq!((lengths(time_a_written), time_a), (Ok(8), TIME_A_BYTES), "time-a");
    assert_eq!((lengths(minus_one_written), minus_one), (Ok(8), [0xFF; 8]), "-1 ns");
}

/// A buffer of 7 bytes is refused and keeps every byte.
// card: TEST-VALUES-TIME-BINARY-SHORT
#[test]
fn timestamp_write_bytes_seven_byte_buffer_is_refused_and_writes_nothing() {
    let mut buffer = [FILL; 7];

    let written = Timestamp::from_nanos(TIME_A_NANOS).write_bytes(&mut buffer);

    assert_eq!((lengths(written), buffer), (Err((8, 7)), [FILL; 7]));
}

// endregion: Timestamp binary form

// region: Create from bytes

/// An empty byte sequence creates no value of any type; the refusal names the byte count and zero bytes given.
// card: TEST-VALUES-FROM-BYTES-EMPTY
#[test]
fn from_bytes_empty_is_refused() {
    let empty: &[u8] = &[];

    let mac = MacAddress::from_bytes(empty);
    let eui = Eui64::from_bytes(empty);
    let ipv4 = Ipv4Address::from_bytes(empty);
    let ipv6 = Ipv6Address::from_bytes(empty);
    let uuid = Uuid::from_bytes(empty);

    assert_eq!(lengths(mac), Err((6, 0)), "mac");
    assert_eq!(lengths(eui), Err((8, 0)), "eui-64");
    assert_eq!(lengths(ipv4), Err((4, 0)), "ipv4");
    assert_eq!(lengths(ipv6), Err((16, 0)), "ipv6");
    assert_eq!(lengths(uuid), Err((16, 0)), "uuid");
}

/// Each fixture without its last byte creates no value; the refusal names the byte count and the shorter length.
// card: TEST-VALUES-FROM-BYTES-SHORT
#[test]
fn from_bytes_fixture_without_last_byte_is_refused() {
    let mac_short = &MAC_A[..5];
    let eui_short = &EUI_A[..7];
    let ipv4_short = &IPV4_A[..3];
    let ipv6_short = &IPV6_DOC[..15];
    let uuid_short = &UUID_A[..15];

    let mac = MacAddress::from_bytes(mac_short);
    let eui = Eui64::from_bytes(eui_short);
    let ipv4 = Ipv4Address::from_bytes(ipv4_short);
    let ipv6 = Ipv6Address::from_bytes(ipv6_short);
    let uuid = Uuid::from_bytes(uuid_short);

    assert_eq!(lengths(mac), Err((6, 5)), "mac-a");
    assert_eq!(lengths(eui), Err((8, 7)), "eui-a");
    assert_eq!(lengths(ipv4), Err((4, 3)), "ipv4-a");
    assert_eq!(lengths(ipv6), Err((16, 15)), "ipv6-doc");
    assert_eq!(lengths(uuid), Err((16, 15)), "uuid-a");
}

/// Seed of the random byte sequences: the fixed seed 1, so every run draws the same sequences.
const RANDOM_SEED: u64 = 1;

/// Random byte sequences per type.
const RANDOM_SEQUENCES: usize = 10_000;

/// Longest random byte sequence: 4 bytes beyond the longest binary form (16).
const RANDOM_MAX_LEN: u8 = 20;

/// Gives `create` [`RANDOM_SEQUENCES`] random byte sequences of 0 to [`RANDOM_MAX_LEN`] bytes and checks each answer:
/// a value exactly when the sequence holds at least `N` bytes, whose binary form is then the first `N` bytes; otherwise
/// a refusal with `(N, length)`. `create` returns the binary form of the value it made. `name` labels a failure.
fn assert_random_sequences<const N: usize>(name: &str, create: impl Fn(&[u8]) -> Result<[u8; N], LengthError>) {
    let mut random = XorShift64::new(RANDOM_SEED);
    let mut buffer = [0u8; RANDOM_MAX_LEN as usize];
    for round in 0..RANDOM_SEQUENCES {
        // Draw the length first, then fill the whole buffer, so each round uses fresh bytes.
        let length = usize::from(random.next_byte() % (RANDOM_MAX_LEN + 1));
        for byte in &mut buffer {
            *byte = random.next_byte();
        }
        let sequence = &buffer[..length];

        let created = lengths(create(sequence));

        match created {
            Ok(form) => assert!(
                length >= N && sequence.starts_with(&form),
                "{name} round {round}: value {form:02X?} from {sequence:02X?}"
            ),
            Err(refusal) => assert_eq!(refusal, (N, length), "{name} round {round}: refusal of {sequence:02X?}"),
        }
    }
}

/// Random byte sequences of 0 to 20 bytes, 10,000 per type with seed 1, create a value exactly when they reach the
/// type's byte count; every other call is refused, and no call panics.
// card: TEST-VALUES-FROM-BYTES-ANY
#[test]
fn from_bytes_random_sequences_create_value_exactly_from_byte_count() {
    assert_random_sequences("mac", |bytes| MacAddress::from_bytes(bytes).map(MacAddress::to_bytes));
    assert_random_sequences("eui-64", |bytes| Eui64::from_bytes(bytes).map(Eui64::to_bytes));
    assert_random_sequences("ipv4", |bytes| {
        Ipv4Address::from_bytes(bytes).map(Ipv4Address::to_bytes)
    });
    assert_random_sequences("ipv6", |bytes| {
        Ipv6Address::from_bytes(bytes).map(Ipv6Address::to_bytes)
    });
    assert_random_sequences("uuid", |bytes| Uuid::from_bytes(bytes).map(Uuid::to_bytes));
    assert_random_sequences("timestamp", |bytes| {
        Timestamp::from_bytes(bytes).map(Timestamp::to_bytes)
    });
}

// endregion: Create from bytes

// region: Scenario

/// An IPv4 header of 20 bytes (RFC 791): version 4, header length 5 words, total length 20, TTL 64, protocol TCP,
/// both addresses still zero. Bytes 0 to 11 must survive the address writes unchanged.
const IPV4_HEADER: [u8; 20] = [
    0x45, 0x00, 0x00, 0x14, 0x00, 0x01, 0x40, 0x00, 0x40, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00,
];

/// A program writes the source address at offset 12 and the destination address at offset 16 of an IPv4 header; each
/// write takes the rest of the header as its buffer and fills only its own 4 bytes.
// card: TEST-VALUES-SCENARIO-WRITE-FRAME
#[test]
fn write_bytes_ipv4_header_addresses_land_at_offsets_12_and_16() {
    let mut header = IPV4_HEADER;
    let source = Ipv4Address::from_array(IPV4_A);
    let destination = Ipv4Address::from_u32(0x0A00_0001);

    let source_written = source.write_bytes(&mut header[12..]);
    let destination_written = destination.write_bytes(&mut header[16..]);

    assert_eq!((lengths(source_written), lengths(destination_written)), (Ok(4), Ok(4)));
    assert_eq!(
        header[12..],
        [0xC0, 0xA8, 0x01, 0x0A, 0x0A, 0x00, 0x00, 0x01],
        "{header:02X?}"
    );
    assert_eq!(header[..12], IPV4_HEADER[..12], "{header:02X?}");
}

// endregion: Scenario
