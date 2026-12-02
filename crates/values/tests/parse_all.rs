// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests that parse all six value types: whitespace around, inside, and instead of the text; every text the
//! formatters write read back; hostile random text; the refusal message of each type; and the quote of control,
//! separator, and direction characters.
//!
//! The six types are reached through one [`Type`] each, so each card walks every type the same way. A refusal is read
//! through the form that gives a message: the `Display` text of [`ParseError`]. The fixture values come from
//! `docs/reference/fixtures.md` § Values through [`common::fixtures`].
//!
//! Host effect: Contained — in-process parsing only.

pub mod common;

use common::fixtures::{
    EUI_A, EUI_A_TEXT, IPV4_A, IPV4_A_TEXT, IPV6_DOC, IPV6_DOC_TEXT, MAC_A, MAC_A_TEXT, RANDOM_TEXT_MAX_LEN,
    RandomText, TIME_A_NANOS, TIME_A_TEXT, UUID_A, UUID_A_TEXT, XorShift64,
};
use network_inspector_values::{
    Eui64, HexCase, Ipv4Address, Ipv6Address, LengthError, MacAddress, ParseError, TimeParseOptions, TimeTextOptions,
    Timestamp, Uuid, ValueKind,
};

// region: Types

/// One of the six value types, so a card can parse each the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Type {
    /// [`MacAddress`].
    Mac,
    /// [`Eui64`].
    Eui,
    /// [`Ipv4Address`].
    Ipv4,
    /// [`Ipv6Address`].
    Ipv6,
    /// [`Uuid`].
    Uuid,
    /// [`Timestamp`].
    Time,
}

/// The six types in the order of [`Type`].
const TYPES: [Type; 6] = [Type::Mac, Type::Eui, Type::Ipv4, Type::Ipv6, Type::Uuid, Type::Time];

/// One parsed value of any of the six types.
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

impl Type {
    /// Parses `text` as this type through `FromStr`; the timestamp in its default options, RFC 3339 only.
    fn parse(self, text: &str) -> Result<Value, ParseError> {
        match self {
            Self::Mac => text.parse().map(Value::Mac),
            Self::Eui => text.parse().map(Value::Eui),
            Self::Ipv4 => text.parse().map(Value::Ipv4),
            Self::Ipv6 => text.parse().map(Value::Ipv6),
            Self::Uuid => text.parse().map(Value::Uuid),
            Self::Time => text.parse().map(Value::Time),
        }
    }

    /// Returns the kind a refusal of this type names.
    const fn kind(self) -> ValueKind {
        match self {
            Self::Mac => ValueKind::MacAddress,
            Self::Eui => ValueKind::Eui64,
            Self::Ipv4 => ValueKind::Ipv4Address,
            Self::Ipv6 => ValueKind::Ipv6Address,
            Self::Uuid => ValueKind::Uuid,
            Self::Time => ValueKind::Timestamp,
        }
    }
}

/// The six fixture values `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, `uuid-a`, and `time-a`, each with its type and text.
fn fixtures() -> [(Type, Value, &'static str); 6] {
    [
        (Type::Mac, Value::Mac(MacAddress::from_array(MAC_A)), MAC_A_TEXT),
        (Type::Eui, Value::Eui(Eui64::from_array(EUI_A)), EUI_A_TEXT),
        (Type::Ipv4, Value::Ipv4(Ipv4Address::from_array(IPV4_A)), IPV4_A_TEXT),
        (
            Type::Ipv6,
            Value::Ipv6(Ipv6Address::from_array(IPV6_DOC)),
            IPV6_DOC_TEXT,
        ),
        (Type::Uuid, Value::Uuid(Uuid::from_array(UUID_A)), UUID_A_TEXT),
        (
            Type::Time,
            Value::Time(Timestamp::from_nanos(TIME_A_NANOS)),
            TIME_A_TEXT,
        ),
    ]
}

/// Parses each `(type, text)` pair and checks that each is refused with the kind of its type.
fn assert_refused(cases: &[(Type, &str)]) {
    for &(value_type, text) in cases {
        let refused = value_type.parse(text).map_err(|error| error.kind());

        assert_eq!(refused, Err(value_type.kind()), "{value_type:?} {text:?}");
    }
}

/// Returns the message of the refusal of `text` as `value_type`, or the value when it was accepted.
fn message(value_type: Type, text: &str) -> Result<Value, String> {
    value_type.parse(text).map_err(|error| error.to_string())
}

// endregion: Types

// region: Whitespace

/// The four ignored characters.
const IGNORED: [&str; 4] = [" ", "\t", "\r", "\n"];

/// Each fixture text with a space, a tab, a carriage return, or a line feed before and after it, and with all four on
/// both sides, reads its fixture value.
// card: TEST-VALUES-PARSE-SPACE
#[test]
fn parse_ignores_the_four_whitespace_characters_around() {
    for (value_type, value, text) in fixtures() {
        for space in IGNORED {
            let padded = format!("{space}{text}{space}");

            assert_eq!(value_type.parse(&padded), Ok(value), "{padded:?}");
        }
        let all = format!(" \t\r\n{text} \t\r\n");
        assert_eq!(value_type.parse(&all), Ok(value), "{all:?}");
    }
}

/// A space inside the text is refused for each type.
// card: TEST-VALUES-PARSE-SPACE-INSIDE
#[test]
fn parse_refuses_whitespace_inside() {
    assert_refused(&[
        (Type::Ipv4, "192.168. 1.10"),
        (Type::Mac, "00:1A:2B: 3C:4D:5E"),
        (Type::Ipv6, "2001:db8:: 1"),
        (Type::Uuid, "01020304-0506-0708-090A-0B0C0D0E0F10 x"),
        (Type::Time, "2023-11-14T22:13:20 .000000000Z"),
    ]);
}

/// A no-break space, a vertical tab, a line separator, an ideographic space, and a next line around the text are
/// refused: only the four characters of the parse rules are removed.
// card: TEST-VALUES-PARSE-SPACE-OTHER
#[test]
fn parse_refuses_other_whitespace_around() {
    assert_refused(&[
        (Type::Ipv4, "\u{00A0}192.168.1.10"),
        (Type::Mac, "00:1A:2B:3C:4D:5E\u{000B}"),
        (Type::Ipv6, "2001:db8::1\u{2028}"),
        (Type::Uuid, "\u{3000}01020304-0506-0708-090A-0B0C0D0E0F10"),
        (Type::Time, "2023-11-14T22:13:20.000000000Z\u{0085}"),
    ]);
}

/// The empty text, one space, and `\t\r\n` are refused by each type: no whitespace-only text reads as zero.
// card: TEST-VALUES-PARSE-SPACE-ONLY
#[test]
fn parse_refuses_whitespace_only() {
    for value_type in TYPES {
        assert_refused(&[(value_type, ""), (value_type, " "), (value_type, "\t\r\n")]);
    }
}

// endregion: Whitespace

// region: Round trip

/// Seed of the random values: the fixed seed 1, so every run formats the same values.
const RANDOM_SEED: u64 = 1;

/// Random values per type.
const VALUES_PER_TYPE: usize = 10_000;

/// The four timestamp text options, each with the reading option that reads its text: the default text is RFC 3339,
/// the others need the short forms.
const TIME_FORMS: [(TimeTextOptions, TimeParseOptions); 4] = [
    (TimeTextOptions::new(), TimeParseOptions::RFC3339),
    (TimeTextOptions::new().space_separator(), TimeParseOptions::SHORT_FORMS),
    (TimeTextOptions::new().no_zone_mark(), TimeParseOptions::SHORT_FORMS),
    (
        TimeTextOptions::new().space_separator().no_zone_mark(),
        TimeParseOptions::SHORT_FORMS,
    ),
];

/// Formats `value` with `format_into` into a stack buffer and parses the text back with `parse`; checks that the
/// parsed value equals `value`. `name` labels a failure.
fn assert_round_trip<T>(
    name: &str,
    value: T,
    format_into: impl Fn(T, &mut [u8]) -> Result<&str, LengthError>,
    parse: impl Fn(&str) -> Result<T, ParseError>,
) where
    T: Copy + PartialEq + core::fmt::Debug,
{
    let mut buffer = [0u8; Ipv6Address::MAX_TEXT_LEN];
    let text = format_into(value, &mut buffer).map_err(|error| error.to_string());

    let parsed = text.clone().map(&parse);

    assert_eq!(parsed, Ok(Ok(value)), "{name} {text:?}");
}

/// 10,000 random values of each type, seed 1, are formatted in both letter cases (hex types) and in all four
/// timestamp forms, timestamps from the whole range before and after 1970, and each text parses back to its value.
// card: TEST-VALUES-ROUNDTRIP
#[test]
fn parse_reads_back_every_formatted_text() {
    let mut random = XorShift64::new(RANDOM_SEED);
    let cases = [HexCase::Upper, HexCase::Lower];

    for _ in 0..VALUES_PER_TYPE {
        let mac = MacAddress::try_from_u64(random.next_u64() >> 16).unwrap();
        let eui = Eui64::from_u64(random.next_u64());
        let ipv4 = Ipv4Address::from_u32((random.next_u64() >> 32) as u32);
        let ipv6 = Ipv6Address::from_u128(random.next_grouped_u128());
        let uuid = Uuid::from_u128(random.next_u128());
        let time = Timestamp::from_nanos(random.next_u64() as i64);

        for case in cases {
            assert_round_trip("mac", mac, |value, out| value.format_into(out, case), str::parse);
            assert_round_trip("eui", eui, |value, out| value.format_into(out, case), str::parse);
            assert_round_trip("ipv6", ipv6, |value, out| value.format_into(out, case), str::parse);
            assert_round_trip("uuid", uuid, |value, out| value.format_into(out, case), str::parse);
        }
        assert_round_trip("ipv4", ipv4, Ipv4Address::format_into, str::parse);
        for (text_options, parse_options) in TIME_FORMS {
            assert_round_trip(
                "time",
                time,
                |value, out| value.format_into(out, text_options),
                |text| Timestamp::parse_with(text, parse_options),
            );
        }
    }
}

// endregion: Round trip

// region: Refusals

/// Every string of `random-text` parsed as each of the six types gives a value or a refusal of that type's kind; no
/// call panics.
// card: TEST-VALUES-PARSE-ANY-TEXT
#[test]
fn parse_any_random_text_returns_value_or_refusal() {
    let mut strings = RandomText::new();
    let mut text = String::with_capacity(RANDOM_TEXT_MAX_LEN);
    let mut drawn = 0;

    while strings.next_into(&mut text) {
        drawn += 1;
        for value_type in TYPES {
            let refused = value_type.parse(&text).err().map(|error| error.kind());

            assert!(
                refused.is_none() || refused == Some(value_type.kind()),
                "{value_type:?} {text:?}"
            );
        }
    }
    assert_eq!(drawn, 100_000);
}

/// The text `x` parsed as each type gives the message of its row in `docs/reference/values.md` § Failure texts.
///
/// Sync: `docs/reference/values.md` § Failure texts — the six texts.
// card: TEST-VALUES-PARSE-FAILURE-TEXT
#[test]
fn parse_failure_text_names_type_and_input() {
    let rows = [
        (Type::Mac, "input 'x' is not a valid MAC address"),
        (Type::Eui, "input 'x' is not a valid EUI-64"),
        (Type::Ipv4, "input 'x' is not a valid IPv4 address"),
        (Type::Ipv6, "input 'x' is not a valid IPv6 address"),
        (Type::Uuid, "input 'x' is not a valid UUID"),
        (Type::Time, "input 'x' is not a valid timestamp"),
    ];

    for (value_type, expected) in rows {
        assert_eq!(message(value_type, "x"), Err(String::from(expected)), "{value_type:?}");
    }
}

/// `x`, an escape, `[2J`, a line feed, and 100 `a` are quoted as `x`, U+FFFD, `[2J`, U+FFFD, 26 `a`, and `…` by each
/// type; the message holds no control character.
// card: TEST-VALUES-PARSE-QUOTE
#[test]
fn parse_quote_replaces_controls_and_cuts() {
    let input = format!("x\u{1B}[2J\n{}", "a".repeat(100));
    let quote = format!("x\u{FFFD}[2J\u{FFFD}{}…", "a".repeat(26));

    for value_type in TYPES {
        let refusal = message(value_type, &input);
        let text = refusal.clone().err().unwrap_or_default();

        assert_eq!(
            refusal,
            Err(format!("input '{quote}' is not a valid {}", value_type.kind().name())),
            "{value_type:?}"
        );
        assert!(!text.chars().any(char::is_control), "{value_type:?} {text:?}");
    }
}

/// `a`, U+2028, `b`, U+2029, `c`, U+202E, `d`, U+2066, `e` is quoted with U+FFFD for each of the four layout
/// characters by each type; no separator or direction character stays in the message.
// card: TEST-VALUES-PARSE-QUOTE-LAYOUT
#[test]
fn parse_quote_replaces_layout_characters() {
    let input = "a\u{2028}b\u{2029}c\u{202E}d\u{2066}e";
    let quote = "a\u{FFFD}b\u{FFFD}c\u{FFFD}d\u{FFFD}e";

    for value_type in TYPES {
        let refusal = message(value_type, input);
        let text = refusal.clone().err().unwrap_or_default();

        assert_eq!(
            refusal,
            Err(format!("input '{quote}' is not a valid {}", value_type.kind().name())),
            "{value_type:?}"
        );
        assert!(
            !text
                .chars()
                .any(|character| matches!(character, '\u{2028}'..='\u{202E}' | '\u{2066}'..='\u{2069}')),
            "{value_type:?} {text:?}"
        );
    }
}

// endregion: Refusals
