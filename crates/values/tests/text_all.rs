// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests that read the text of all six value types: the exact length asked up front, buffers one character
//! short, the text as bytes, the default value and the zero test, refused formatting flags before any write, the
//! creation from bytes and from integers read back as text, and the frame and export scenarios.
//!
//! The six types are reached through one [`Value`] per fixture, so each card walks every type the same way. The
//! fixture bytes and texts come from `docs/reference/fixtures.md` § Values through [`common::fixtures`].
//!
//! Host effect: Contained — in-process formatting only.

pub mod common;

use common::fixtures::{
    EUI_A, EUI_A_TEXT, IPV4_A, IPV4_A_TEXT, IPV6_DOC, IPV6_DOC_TEXT, MAC_A, MAC_A_TEXT, TIME_A_NANOS, TIME_A_TEXT,
    TIME_MAX_NANOS, TIME_MAX_TEXT, TIME_MIN_NANOS, TIME_MIN_TEXT, UUID_A, UUID_A_TEXT,
};
use core::fmt::{self, Write};
use network_inspector_values::{
    Eui64, HexCase, Ipv4Address, Ipv6Address, LengthError, MacAddress, RangeError, TimeTextOptions, Timestamp, Uuid,
};

// region: Values

/// One value of any of the six types, so a card can treat them alike: its text in the default options, the length
/// of that text, and its standard formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Value {
    /// A MAC address.
    Mac(MacAddress),
    /// An EUI-64.
    Eui(Eui64),
    /// An IPv4 address.
    Ipv4(Ipv4Address),
    /// An IPv6 address.
    Ipv6(Ipv6Address),
    /// A UUID.
    Uuid(Uuid),
    /// A timestamp.
    Time(Timestamp),
}

impl Value {
    /// Writes the text in the default options (upper case, `T` and `Z`) into the front of `out`.
    fn format_into(self, out: &mut [u8]) -> Result<&str, LengthError> {
        match self {
            Self::Mac(value) => value.format_into(out, HexCase::default()),
            Self::Eui(value) => value.format_into(out, HexCase::default()),
            Self::Ipv4(value) => value.format_into(out),
            Self::Ipv6(value) => value.format_into(out, HexCase::default()),
            Self::Uuid(value) => value.format_into(out, HexCase::default()),
            Self::Time(value) => value.format_into(out, TimeTextOptions::new()),
        }
    }

    /// Returns the length of the text in the default options, asked before formatting.
    fn text_len(self) -> usize {
        match self {
            Self::Mac(value) => value.text_len(HexCase::default()),
            Self::Eui(value) => value.text_len(HexCase::default()),
            Self::Ipv4(value) => value.text_len(),
            Self::Ipv6(value) => value.text_len(HexCase::default()),
            Self::Uuid(value) => value.text_len(HexCase::default()),
            Self::Time(value) => value.text_len(TimeTextOptions::new()),
        }
    }
}

/// Passes the formatter with all its flags to the `Display` of the value inside.
impl fmt::Display for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mac(value) => fmt::Display::fmt(value, formatter),
            Self::Eui(value) => fmt::Display::fmt(value, formatter),
            Self::Ipv4(value) => fmt::Display::fmt(value, formatter),
            Self::Ipv6(value) => fmt::Display::fmt(value, formatter),
            Self::Uuid(value) => fmt::Display::fmt(value, formatter),
            Self::Time(value) => fmt::Display::fmt(value, formatter),
        }
    }
}

/// The six fixture values `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, `uuid-a`, and `time-a`, each with its name and text.
fn fixtures() -> [(&'static str, Value, &'static str); 6] {
    [
        ("mac-a", Value::Mac(MacAddress::from_array(MAC_A)), MAC_A_TEXT),
        ("eui-a", Value::Eui(Eui64::from_array(EUI_A)), EUI_A_TEXT),
        ("ipv4-a", Value::Ipv4(Ipv4Address::from_array(IPV4_A)), IPV4_A_TEXT),
        (
            "ipv6-doc",
            Value::Ipv6(Ipv6Address::from_array(IPV6_DOC)),
            IPV6_DOC_TEXT,
        ),
        ("uuid-a", Value::Uuid(Uuid::from_array(UUID_A)), UUID_A_TEXT),
        ("time-a", Value::Time(Timestamp::from_nanos(TIME_A_NANOS)), TIME_A_TEXT),
    ]
}

/// Length of the buffer arrays of the tests: the longest text of the six types, an IPv6 address.
const LONGEST: usize = Ipv6Address::MAX_TEXT_LEN;

/// Returns the text of `value` written by `format_into` into a buffer of [`LONGEST`] bytes and the text of `{}`, as
/// owned copies.
fn texts(value: Value) -> (Result<String, (usize, usize)>, String) {
    let mut buffer = [0u8; LONGEST];
    let written = value
        .format_into(&mut buffer)
        .map(str::to_owned)
        .map_err(|error| (error.needed(), error.available()));
    (written, value.to_string())
}

/// Checks that `value` writes `want` through `format_into` and through `{}`. `name` labels a failure.
fn assert_text(name: &str, value: Value, want: &str) {
    let (written, displayed) = texts(value);

    assert_eq!(written.as_deref(), Ok(want), "format_into of {name}");
    assert_eq!(displayed, want, "{{}} of {name}");
}

// endregion: Values

// region: Text length

/// The length asked of `10.0.0.1`, `ipv6-doc`, `mac-a`, `eui-a`, `uuid-a`, and `time-a` is 8, 11, 17, 23, 36, and 30,
/// and each equals the count the format then writes.
// card: TEST-VALUES-TEXT-LENGTH
#[test]
fn text_len_equals_written_count_for_six_types() {
    let values = [
        Value::Ipv4(Ipv4Address::from_array([10, 0, 0, 1])),
        Value::Ipv6(Ipv6Address::from_array(IPV6_DOC)),
        Value::Mac(MacAddress::from_array(MAC_A)),
        Value::Eui(Eui64::from_array(EUI_A)),
        Value::Uuid(Uuid::from_array(UUID_A)),
        Value::Time(Timestamp::from_nanos(TIME_A_NANOS)),
    ];

    let lengths = values.map(Value::text_len);
    let written = values.map(|value| texts(value).0.map(|text| text.len()));

    assert_eq!(lengths, [8, 11, 17, 23, 36, 30]);
    assert_eq!(written, lengths.map(Ok));
}

// endregion: Text length

// region: Short buffers

/// Formats `value` into the first `length - 1` bytes of a buffer filled with `fill` and checks the refusal: both
/// lengths are reported and every byte of the buffer keeps `fill`. `name` labels a failure.
fn assert_one_short_is_refused(name: &str, value: Value, text: &str, fill: u8) {
    let mut buffer = [fill; LONGEST];
    let short = text.len() - 1;

    let refused = buffer.get_mut(..short).map(|front| {
        value
            .format_into(front)
            .map(str::len)
            .map_err(|error| (error.needed(), error.available()))
    });

    assert_eq!(refused, Some(Err((text.len(), short))), "{name}");
    assert_eq!(buffer, [fill; LONGEST], "{name} buffer");
}

/// Each of the six fixtures into a buffer one character shorter than its text, filled with `#`: refused, and the
/// buffer stays all `#`.
// card: TEST-VALUES-FORMAT-BUFFER-SHORT
#[test]
fn format_into_one_character_short_is_refused_for_six_types() {
    for (name, value, text) in fixtures() {
        assert_one_short_is_refused(name, value, text, b'#');
    }
}

/// Each of the six fixtures as text into a byte buffer one byte shorter than its text, filled with 00: refused, and
/// the buffer stays all 00.
// card: TEST-VALUES-TEXT-BYTES-SHORT
#[test]
fn text_bytes_one_byte_short_is_refused_for_six_types() {
    for (name, value, text) in fixtures() {
        assert_one_short_is_refused(name, value, text, 0x00);
    }
}

// endregion: Short buffers

// region: Text as bytes

/// Each of the six fixtures as text into a byte buffer of exactly its text length, and `uuid-a` once more in lower
/// case: each call reports the text length, and the bytes are the ASCII codes of the text, one byte per character.
// card: TEST-VALUES-TEXT-BYTES
#[test]
fn text_bytes_exact_buffer_holds_ascii_codes_for_six_types() {
    for (name, value, text) in fixtures() {
        let mut buffer = [0u8; LONGEST];

        let written = buffer
            .get_mut(..text.len())
            .map(|front| value.format_into(front).map(str::len));

        assert_eq!(written, Some(Ok(text.len())), "{name}");
        assert_eq!(buffer.get(..text.len()), Some(text.as_bytes()), "{name} bytes");
    }
    let uuid = Uuid::from_array(UUID_A);
    let mut lower = [0u8; Uuid::MAX_TEXT_LEN];

    let written = uuid.format_into(&mut lower, HexCase::Lower).map(str::len);

    assert_eq!(written, Ok(36));
    assert_eq!(&lower, b"01020304-0506-0708-090a-0b0c0d0e0f10");
}

// endregion: Text as bytes

// region: Zero

/// The default of each of the six types is its zero value, and its text says so.
// card: TEST-VALUES-DEFAULT-ZERO
#[test]
fn default_of_six_types_formats_as_zero() {
    let defaults = [
        ("mac", Value::Mac(MacAddress::default()), "00:00:00:00:00:00"),
        ("eui", Value::Eui(Eui64::default()), "00:00:00:00:00:00:00:00"),
        ("ipv4", Value::Ipv4(Ipv4Address::default()), "0.0.0.0"),
        ("ipv6", Value::Ipv6(Ipv6Address::default()), "::"),
        (
            "uuid",
            Value::Uuid(Uuid::default()),
            "00000000-0000-0000-0000-000000000000",
        ),
        (
            "time",
            Value::Time(Timestamp::default()),
            "1970-01-01T00:00:00.000000000Z",
        ),
    ];

    for (name, value, want) in defaults {
        assert_text(name, value, want);
    }
}

/// The default of each type reads as zero; the value with only its lowest bit set reads as not zero, and so do the
/// IPv6 address and the UUID with only the lowest bit of their first half set. The texts show which bit is set.
// card: TEST-VALUES-IS-ZERO
#[test]
fn is_zero_only_for_default_also_with_one_bit_in_either_half() {
    let mac_one = MacAddress::try_from_u64(1);
    let cases = [
        (
            "mac",
            MacAddress::default().is_zero(),
            mac_one.map(MacAddress::is_zero),
            mac_one.map(|mac| mac.to_string()),
        ),
        (
            "eui",
            Eui64::default().is_zero(),
            Ok(Eui64::from_u64(1).is_zero()),
            Ok(Eui64::from_u64(1).to_string()),
        ),
        (
            "ipv4",
            Ipv4Address::default().is_zero(),
            Ok(Ipv4Address::from_u32(1).is_zero()),
            Ok(Ipv4Address::from_u32(1).to_string()),
        ),
        (
            "ipv6",
            Ipv6Address::default().is_zero(),
            Ok(Ipv6Address::from_u128(1).is_zero()),
            Ok(Ipv6Address::from_u128(1).to_string()),
        ),
        (
            "ipv6 first half",
            Ipv6Address::default().is_zero(),
            Ok(Ipv6Address::from_u128(1 << 64).is_zero()),
            Ok(Ipv6Address::from_u128(1 << 64).to_string()),
        ),
        (
            "uuid",
            Uuid::default().is_zero(),
            Ok(Uuid::from_u128(1).is_zero()),
            Ok(Uuid::from_u128(1).to_string()),
        ),
        (
            "uuid first half",
            Uuid::default().is_zero(),
            Ok(Uuid::from_u128(1 << 64).is_zero()),
            Ok(Uuid::from_u128(1 << 64).to_string()),
        ),
        (
            "time",
            Timestamp::default().is_zero(),
            Ok(Timestamp::from_nanos(1).is_zero()),
            Ok(Timestamp::from_nanos(1).to_string()),
        ),
    ];

    let texts = [
        "00:00:00:00:00:01",
        "00:00:00:00:00:00:00:01",
        "0.0.0.1",
        "::1",
        "0:0:0:1::",
        "00000000-0000-0000-0000-000000000001",
        "00000000-0000-0001-0000-000000000000",
        "1970-01-01T00:00:00.000000001Z",
    ];
    for ((name, default_zero, one_zero, one_text), want) in cases.into_iter().zip(texts) {
        assert!(default_zero, "default of {name}");
        assert_eq!(one_zero, Ok(false), "lowest bit of {name}");
        assert_eq!(one_text.as_deref(), Ok(want), "text of {name}");
    }
}

// endregion: Zero

// region: Options before length

/// A `fmt::Write` sink with room for `capacity` characters that counts every `write_str` call it receives; a write
/// beyond the room is refused.
#[derive(Debug)]
struct CountingSink {
    /// Characters the sink takes in total.
    capacity: usize,
    /// Characters taken so far.
    taken: usize,
    /// `write_str` calls received, refused ones included.
    writes: usize,
}

impl CountingSink {
    /// Creates an empty sink with room for one character.
    const fn of_one() -> Self {
        Self {
            capacity: 1,
            taken: 0,
            writes: 0,
        }
    }
}

impl Write for CountingSink {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.writes += 1;
        let taken = self.taken + text.len();
        if taken > self.capacity {
            return Err(fmt::Error);
        }
        self.taken = taken;
        Ok(())
    }
}

/// Where options are checked at the call — the standard formatting, whose flags are the only options checked at run
/// time — each of the six fixtures is formatted with precision (`{:.1}`) and with a sign (`{:+}`) into a sink with
/// room for 1 character: each of the twelve calls is refused before the sink sees any write, so the refused option
/// is reported, never the short room.
// card: TEST-VALUES-HEX-OPTION-FIRST
#[test]
fn refused_flag_is_reported_before_short_room_for_six_types() {
    for (name, value, _) in fixtures() {
        let mut precision = CountingSink::of_one();
        let mut sign = CountingSink::of_one();

        let results = (
            precision.write_fmt(format_args!("{value:.1}")),
            sign.write_fmt(format_args!("{value:+}")),
        );

        assert_eq!(results, (Err(fmt::Error), Err(fmt::Error)), "{name}");
        assert_eq!((precision.writes, sign.writes), (0, 0), "{name} writes");
    }
}

// endregion: Options before length

// region: From bytes

/// `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, and `uuid-a`, each created from exactly its byte count, write the
/// fixture's text.
// card: TEST-VALUES-FROM-BYTES
#[test]
fn from_bytes_exact_count_writes_fixture_text() {
    let created = [
        MacAddress::from_bytes(&MAC_A).map(Value::Mac),
        Eui64::from_bytes(&EUI_A).map(Value::Eui),
        Ipv4Address::from_bytes(&IPV4_A).map(Value::Ipv4),
        Ipv6Address::from_bytes(&IPV6_DOC).map(Value::Ipv6),
        Uuid::from_bytes(&UUID_A).map(Value::Uuid),
    ];

    let texts = created.map(|value| value.map(|value| value.to_string()));

    assert_eq!(
        texts,
        [MAC_A_TEXT, EUI_A_TEXT, IPV4_A_TEXT, IPV6_DOC_TEXT, UUID_A_TEXT].map(|text| Ok(String::from(text)))
    );
}

/// Returns `bytes` with one byte FF appended, in an array one byte longer.
fn with_ff<const N: usize, const M: usize>(bytes: [u8; N]) -> [u8; M] {
    let mut longer = [0xFF; M];
    longer[..N].copy_from_slice(&bytes);
    longer
}

/// The same five fixtures with one byte FF appended write the fixture's text: the extra byte is ignored, never read
/// from the end.
// card: TEST-VALUES-FROM-BYTES-LONG
#[test]
fn from_bytes_one_extra_byte_writes_fixture_text() {
    let created = [
        MacAddress::from_bytes(&with_ff::<6, 7>(MAC_A)).map(Value::Mac),
        Eui64::from_bytes(&with_ff::<8, 9>(EUI_A)).map(Value::Eui),
        Ipv4Address::from_bytes(&with_ff::<4, 5>(IPV4_A)).map(Value::Ipv4),
        Ipv6Address::from_bytes(&with_ff::<16, 17>(IPV6_DOC)).map(Value::Ipv6),
        Uuid::from_bytes(&with_ff::<16, 17>(UUID_A)).map(Value::Uuid),
    ];

    let texts = created.map(|value| value.map(|value| value.to_string()));

    assert_eq!(
        texts,
        [MAC_A_TEXT, EUI_A_TEXT, IPV4_A_TEXT, IPV6_DOC_TEXT, UUID_A_TEXT].map(|text| Ok(String::from(text)))
    );
}

// endregion: From bytes

// region: Integer form

/// The five address types created from the integer forms of their fixtures write the fixture's text and read back
/// the same integer: the first byte is the most significant.
// card: TEST-VALUES-INTEGER-FORM
#[test]
fn integer_form_writes_fixture_text_and_reads_back() {
    let ipv4 = Ipv4Address::from_u32(0xC0A8_010A);
    let ipv6 = Ipv6Address::from_u128(0x2001_0DB8_0000_0000_0000_0000_0000_0001);
    let uuid = Uuid::from_u128(0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10);
    let mac = MacAddress::try_from_u64(0x001A_2B3C_4D5E);
    let eui = Eui64::from_u64(0x0011_2233_4455_6677);

    let texts = (
        ipv4.to_string(),
        ipv6.to_string(),
        uuid.to_string(),
        mac.map(|mac| mac.to_string()),
        eui.to_string(),
    );
    let read_back = (
        ipv4.to_u32(),
        ipv6.to_u128(),
        uuid.to_u128(),
        mac.map(MacAddress::to_u64),
        eui.to_u64(),
    );

    assert_eq!(
        texts,
        (
            String::from(IPV4_A_TEXT),
            String::from(IPV6_DOC_TEXT),
            String::from(UUID_A_TEXT),
            Ok(String::from(MAC_A_TEXT)),
            String::from(EUI_A_TEXT)
        )
    );
    assert_eq!(
        read_back,
        (
            0xC0A8_010A,
            0x2001_0DB8_0000_0000_0000_0000_0000_0001,
            0x0102_0304_0506_0708_090A_0B0C_0D0E_0F10,
            Ok(0x001A_2B3C_4D5E),
            0x0011_2233_4455_6677
        )
    );
}

/// The widest 48-bit integer is the MAC address of all ones and reads back; bit 48 alone, and bits 49 to 63 partly
/// set with bit 48 clear, are refused.
// card: TEST-VALUES-INTEGER-MAC-WIDE
#[test]
fn integer_mac_widest_accepted_wider_refused() {
    let widest = MacAddress::try_from_u64(0xFFFF_FFFF_FFFF);
    let bit_48 = MacAddress::try_from_u64(0x1_0000_0000_0000);
    let high_bits = MacAddress::try_from_u64(0xFFAA_BB00_1122_3344);

    let accepted = widest.map(|mac| (mac.to_string(), mac.to_u64()));

    assert_eq!(accepted, Ok((String::from("FF:FF:FF:FF:FF:FF"), 0xFFFF_FFFF_FFFF)));
    assert_eq!(bit_48, Err(RangeError::IntegerTooWide { bits: 48 }));
    assert_eq!(high_bits, Err(RangeError::IntegerTooWide { bits: 48 }));
}

/// The widest integer of each other type keeps its top bit: the texts are all ones, and the timestamp ends are the
/// texts of `time-min` and `time-max`; each value reads back the same integer.
// card: TEST-VALUES-INTEGER-WIDEST
#[test]
fn integer_widest_keeps_top_bit_for_each_type() {
    let eui = Eui64::from_u64(u64::MAX);
    let ipv4 = Ipv4Address::from_u32(u32::MAX);
    let ipv6 = Ipv6Address::from_u128(u128::MAX);
    let uuid = Uuid::from_u128(u128::MAX);
    let min = Timestamp::from_nanos(TIME_MIN_NANOS);
    let max = Timestamp::from_nanos(TIME_MAX_NANOS);

    let texts = [
        eui.to_string(),
        ipv4.to_string(),
        ipv6.to_string(),
        uuid.to_string(),
        min.to_string(),
        max.to_string(),
    ];

    assert_eq!(
        texts,
        [
            "FF:FF:FF:FF:FF:FF:FF:FF",
            "255.255.255.255",
            "FFFF:FFFF:FFFF:FFFF:FFFF:FFFF:FFFF:FFFF",
            "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF",
            TIME_MIN_TEXT,
            TIME_MAX_TEXT,
        ]
    );
    assert_eq!(
        (eui.to_u64(), ipv4.to_u32(), ipv6.to_u128(), uuid.to_u128()),
        (u64::MAX, u32::MAX, u128::MAX, u128::MAX)
    );
    assert_eq!((min.as_nanos(), max.as_nanos()), (TIME_MIN_NANOS, TIME_MAX_NANOS));
}

// endregion: Integer form

// region: Scenarios

/// A frame of 14 bytes holds `mac-a` as destination and as source; both addresses are created from their offsets and
/// formatted one after the other into one buffer sized by the stated maximum: two lines `00:1A:2B:3C:4D:5E`.
// card: TEST-VALUES-SCENARIO-SHOW
#[test]
fn scenario_show_two_addresses_through_one_buffer() {
    let mut frame = [0u8; 14];
    frame[..6].copy_from_slice(&MAC_A);
    frame[6..12].copy_from_slice(&MAC_A);
    frame[12..].copy_from_slice(&[0x08, 0x00]);
    let mut buffer = [0u8; MacAddress::MAX_TEXT_LEN];
    let mut output = String::new();

    for offset in [0, 6] {
        let address = MacAddress::from_bytes(&frame[offset..]).unwrap();
        let line = address.format_into(&mut buffer, HexCase::Upper).unwrap();
        output.push_str(line);
        output.push('\n');
    }

    assert_eq!(output, "00:1A:2B:3C:4D:5E\n00:1A:2B:3C:4D:5E\n");
}

/// An output row built in one byte buffer from `mac-a`, `ipv6-doc`, and `uuid-a` in lower case, separated by commas:
/// every value writes lower case as the call asks.
// card: TEST-VALUES-SCENARIO-EXPORT-LOWER
#[test]
fn scenario_export_row_in_lower_case() {
    let mac = MacAddress::from_array(MAC_A);
    let ipv6 = Ipv6Address::from_array(IPV6_DOC);
    let uuid = Uuid::from_array(UUID_A);
    let mut row = [0u8; 80];

    // Each value writes into the rest of the row behind what is written so far, a comma between two values.
    let mut length = mac.format_into(&mut row, HexCase::Lower).unwrap().len();
    row[length] = b',';
    length += 1;
    length += ipv6.format_into(&mut row[length..], HexCase::Lower).unwrap().len();
    row[length] = b',';
    length += 1;
    length += uuid.format_into(&mut row[length..], HexCase::Lower).unwrap().len();

    assert_eq!(
        &row[..length],
        b"00:1a:2b:3c:4d:5e,2001:db8::1,01020304-0506-0708-090a-0b0c0d0e0f10"
    );
}

// endregion: Scenarios
