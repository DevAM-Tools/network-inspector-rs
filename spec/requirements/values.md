<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Values

**Purpose:** Give every library and every consumer one exact and cheap representation of the network identifiers and the
time that packets carry, with fixed text and binary forms, so that fields, filters, and exports agree on them.
**Consumers:** library developers of the parse engine, protocols, sources, exporters, and filters; developers who use the
value types alone; data readers of exported texts.
**Not for:** dissecting packets, name resolution, subnet and prefix arithmetic, time zones and calendars other than UTC,
generating identifiers.

Exact forms, ranges, and lengths: [reference](../../docs/reference/values.md). Terms:
[concepts](../../docs/concepts.md#values). An obligation that holds for several value types is stated once for all of
them.

### Values

- **REQ-VALUES-STANDALONE** — The system shall offer the value types as a library that depends on no other library of the
    product.
  - **Done when:** A developer adds only the value library to a new program, formats a MAC address, and the build
    resolves no other library of the product.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`Cargo.toml`](../../crates/values/Cargo.toml) (no dependency)

- **REQ-VALUES-FROM-BYTES** — The system shall create each value type from the first bytes of a byte sequence in the
    [binary form](../../docs/reference/values.md#binary-forms) of that type, ignore further bytes, and refuse a shorter
    sequence without creating a value.
  - **Done when:** A developer creates a MAC address from the seven bytes 00 1A 2B 3C 4D 5E FF and reads
    `00:1A:2B:3C:4D:5E`, and a timestamp from 17 97 9C FE 36 2A 00 00 and reads `2023-11-14T22:13:20.000000000Z`; the
    creation of a MAC address from five bytes and of a timestamp from seven bytes is refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`bytes.rs`](../../crates/values/src/bytes.rs) `read_array`, `from_bytes` of each type

- **REQ-VALUES-TO-BYTES** — The system shall write each value type in its [binary form](../../docs/reference/values.md#binary-forms)
    into a destination the caller provides and report the count of bytes written, and shall write nothing and report a
    failure when the destination is shorter than the binary form; it shall also give the binary form as a value of its
    own, a byte sequence of exactly that length, without a destination.
  - **Done when:** A developer writes the IPv4 address 192.168.1.10 into an eight-byte buffer and reads C0 A8 01 0A and the
    count 4, and the timestamp of 1,700,000,000 seconds and reads 17 97 9C FE 36 2A 00 00; into a buffer one byte too
    short each call reports a failure and the buffer is unchanged; the same IPv4 address gives C0 A8 01 0A as a four-byte
    value of its own.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`mac.rs`](../../crates/values/src/mac.rs) `MacAddress::write_bytes`, [`bytes.rs`](../../crates/values/src/bytes.rs) `write_array`, [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::to_bytes`

- **REQ-VALUES-INTEGER-FORM** — The system shall convert each value type to and from one integer of its width, as listed in
    the [integer forms](../../docs/reference/values.md#integer-forms), with the first byte on the wire as the most
    significant byte, and shall refuse an integer that does not fit the width of the value type.
  - **Done when:** A developer creates an IPv4 address from 0xC0A8010A and reads `192.168.1.10`, an IPv6 address from the
    128-bit integer 0x20010DB8000000000000000000000001 and reads `2001:DB8::1`, and reads both integers back; the creation
    of a MAC address from 0x1000000000000 (49 bits) is refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`mac.rs`](../../crates/values/src/mac.rs) `MacAddress::try_from_u64`, `to_u64`; `from_u32`, `from_u128` of the others

- **REQ-VALUES-DEFAULT-ZERO** — The system shall give each value type a default value whose bits are all zero, and shall tell
    for any value whether it is that zero value.
  - **Done when:** A developer formats the default value of each type and reads `00:00:00:00:00:00`,
    `00:00:00:00:00:00:00:00`, `0.0.0.0`, `::`, `00000000-0000-0000-0000-000000000000`, and
    `1970-01-01T00:00:00.000000000Z`; each reads as zero, and each with its lowest bit set reads as not zero.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`mac.rs`](../../crates/values/src/mac.rs) `MacAddress::ZERO`, `is_zero` of each type

- **REQ-VALUES-EQUALITY** — The system shall treat two values of one type as equal exactly when their bits are equal, and
    shall give equal values equal hash codes, so that a value works as the key of a hash map.
  - **Done when:** A developer puts the MAC addresses parsed from `00:1a:2b:3c:4d:5e` and `00:1A:2B:3C:4D:5E` into one hash
    set and the set holds one entry.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`mac.rs`](../../crates/values/src/mac.rs) `MacAddress` (derived `Eq`, `Hash` on the integer)

- **REQ-VALUES-ORDER** — The system shall order addresses and identifiers of one type by their integer form, which is the
    byte-wise order of their network byte form, and timestamps by time.
  - **Done when:** A developer sorts the IPv4 addresses 10.0.0.10, 9.255.255.255, and 10.0.0.2 and gets 9.255.255.255,
    10.0.0.2, 10.0.0.10.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv4.rs`](../../crates/values/src/ipv4.rs) `Ipv4Address` (derived `Ord` on the integer), [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp`

- **REQ-VALUES-IMMUTABLE** — The system shall exhibit values that never change after creation and that any number of
    threads read and format at the same time without synchronization.
  - **Done when:** Eight threads format the same IPv6 address one million times each, and every text equals the text of one
    format on one thread.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv6.rs`](../../crates/values/src/ipv6.rs) `Ipv6Address` (`Copy`, no interior state)

- **REQ-VALUES-SIZE** — The system shall exhibit values of fixed size that hold no reference to other memory: at most 8 bytes
    for a MAC address, an EUI-64, and a timestamp, 4 bytes for an IPv4 address, and 16 bytes for an IPv6 address and a UUID.
  - **Done when:** A developer reads the size of each value type and gets at most these numbers.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`mac.rs`](../../crates/values/src/mac.rs) `MacAddress`, [`ipv6.rs`](../../crates/values/src/ipv6.rs) `Ipv6Address`, [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp`

- **REQ-VALUES-HEX-CASE** — The system shall write the hex digits of a MAC address, an EUI-64, an IPv6 address, and a UUID in
    upper case unless the caller asks for lower case in that call.
  - **Done when:** A developer formats the MAC address 00 1A 2B 3C 4D 5E with the default and reads `00:1A:2B:3C:4D:5E`,
    and with lower case reads `00:1a:2b:3c:4d:5e`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`hex.rs`](../../crates/values/src/hex.rs) `HexCase`, `digits`

- **REQ-VALUES-HEX-OPTIONS** — The system shall offer the letter case as the only text option of a MAC address, an EUI-64,
    an IPv6 address, and a UUID, offer no text option for an IPv4 address, offer for a timestamp only the options of
    REQ-VALUES-TIME-TEXT-OPTIONS, and refuse any other option before it writes a character.
  - **Done when:** A developer asks for the text of a UUID with an option other than the letter case, for the text of an
    IPv4 address with lower case, and for the text of a timestamp with lower case; all three requests are refused, also
    into a buffer that is too short, and no character is written.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`text.rs`](../../crates/values/src/text.rs) `check_flags`, [`hex.rs`](../../crates/values/src/hex.rs) `HexCase`, [`time_text.rs`](../../crates/values/src/time_text.rs) `TimeTextOptions`

- **REQ-VALUES-MAC-TEXT** — The system shall format a MAC address as six two-digit hex pairs separated by colons.
  - **Done when:** A developer formats the MAC address with the bytes 00 1A 2B 3C 4D 5E and reads `00:1A:2B:3C:4D:5E`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`mac.rs`](../../crates/values/src/mac.rs) `MacAddress::format_into`

- **REQ-VALUES-EUI64-TEXT** — The system shall format an EUI-64 as eight two-digit hex pairs separated by colons.
  - **Done when:** A developer formats the EUI-64 with the bytes 00 11 22 33 44 55 66 77 and reads
    `00:11:22:33:44:55:66:77`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`eui64.rs`](../../crates/values/src/eui64.rs) `Eui64::format_into`

- **REQ-VALUES-IPV4-TEXT** — The system shall format an IPv4 address as four decimal octets separated by dots, each without
    leading zeros.
  - **Done when:** A developer formats the addresses with the bytes C0 A8 01 0A and 0A 00 00 01 and reads `192.168.1.10`
    and `10.0.0.1`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv4.rs`](../../crates/values/src/ipv4.rs) `Ipv4Address::format_into`

- **REQ-VALUES-IPV6-TEXT** — The system shall format an IPv6 address by the
    [compression rules](../../docs/reference/values.md#ipv6-text): each group without leading zeros, the longest run of two
    or more zero groups as `::` (the first run when two are equally long), a single zero group as `0`, and no dotted IPv4
    part.
  - **Done when:** A developer formats the addresses 2001:0db8:0000:0000:0000:0000:0000:0001,
    0001:0000:0000:0002:0000:0000:0003:0004, and 0000:0000:0000:0000:0000:ffff:c000:0201 and reads `2001:DB8::1`,
    `1::2:0:0:3:4`, and `::FFFF:C000:201`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv6.rs`](../../crates/values/src/ipv6.rs) `Ipv6Address::format_into`, `Ipv6Layout::of`

- **REQ-VALUES-UUID-TEXT** — The system shall format a UUID as 32 hex digits in groups of 8, 4, 4, 4, and 12 separated by
    hyphens, in the order of its network bytes.
  - **Done when:** A developer formats the UUID with the bytes 01 to 10 and reads `01020304-0506-0708-090A-0B0C0D0E0F10`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`uuid.rs`](../../crates/values/src/uuid.rs) `Uuid::format_into`

- **REQ-VALUES-TIME-TEXT** — The system shall format a timestamp as UTC date and time `yyyy-MM-ddTHH:mm:ss.nnnnnnnnnZ` with
    always nine fraction digits; an instant before 1970 shows the calendar date and time it falls on.
  - **Done when:** A developer formats the timestamp of 1,700,000,000 seconds and reads `2023-11-14T22:13:20.000000000Z`,
    and the timestamp of −1 nanosecond and reads `1969-12-31T23:59:59.999999999Z`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::format_into`, [`time_text.rs`](../../crates/values/src/time_text.rs) `write_text`

- **REQ-VALUES-TIME-TEXT-OPTIONS** — The system shall write a timestamp, when the caller asks for it in that call, with a
    space instead of the `T` between date and time, without the closing `Z`, or both; without such a request it writes the
    form of REQ-VALUES-TIME-TEXT.
  - **Done when:** A developer formats the timestamp of 1,700,000,000 seconds with the space option and reads
    `2023-11-14 22:13:20.000000000Z`, without the zone mark and reads `2023-11-14T22:13:20.000000000`, with both and reads
    `2023-11-14 22:13:20.000000000`, and with neither and reads `2023-11-14T22:13:20.000000000Z`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`time_text.rs`](../../crates/values/src/time_text.rs) `TimeTextOptions`

- **REQ-VALUES-TEXT-LENGTH** — The system shall tell, before formatting, the exact character count of a value's text, and
    shall state the [maximum count](../../docs/reference/values.md#text-forms) of each value type.
  - **Done when:** A developer asks for the count of `10.0.0.1` and gets 8, of `2001:DB8::1` and gets 11, of a timestamp
    without the zone mark and gets 29, and reads 39 as the maximum of an IPv6 address.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv6.rs`](../../crates/values/src/ipv6.rs) `Ipv6Address::text_len`, [`ipv4.rs`](../../crates/values/src/ipv4.rs) `Ipv4Address::text_len`, `MAX_TEXT_LEN` of each type

- **REQ-VALUES-FORMAT-BUFFER** — The system shall format each value type into a character buffer the caller provides and
    report the count written, and shall write nothing and report a failure when the buffer is shorter than the text.
  - **Done when:** A developer formats 192.168.1.10 into a buffer of 12 characters and gets 12; into a buffer of 11
    characters the call reports a failure and the buffer is unchanged.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`text.rs`](../../crates/values/src/text.rs) `take_buffer`, `ascii_str`

- **REQ-VALUES-TEXT-BYTES** — The system shall write every text form also as ASCII bytes into a byte buffer the caller
    provides, with the same characters and the same failure on a short buffer.
  - **Done when:** A developer writes the UUID text into a byte buffer of 36 bytes and reads the ASCII bytes of
    `01020304-0506-0708-090A-0B0C0D0E0F10`; into 35 bytes the call reports a failure.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`text.rs`](../../crates/values/src/text.rs) `take_buffer`, `ascii_str`

- **REQ-VALUES-CULTURE** — The system shall write and read every text form the same way on every machine, whatever language,
    region, or number format the system or the program is set to.
  - **Done when:** A developer formats and parses one value of each type in a program set to German and in a program set to
    Arabic, and the texts and the parsed values equal those of a program without such a setting.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`text.rs`](../../crates/values/src/text.rs) `ascii_str` (fixed ASCII forms, no locale)

- **REQ-VALUES-FORMAT-NO-HEAP** — The system shall exhibit formatting of every value type into a buffer the caller provides
    without a heap allocation.
  - **Done when:** A developer formats one million values of each type into one reused buffer, and an allocation counter
    around the loop reads zero in the smallest of three rounds.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`text.rs`](../../crates/values/src/text.rs) `take_buffer`, `ascii_str` (direct buffer writes in every `format_into`)

- **REQ-VALUES-PARSE-NO-HEAP** — The system shall exhibit parsing of every value type from text the caller provides, and
    its creation from bytes, without a heap allocation, also when it refuses the input.
  - **Done when:** A developer parses one million IPv6 and timestamp texts, valid and refused, and creates one million
    values of each type from bytes, half of them from a sequence one byte too short, and an allocation counter around the
    loop reads zero in the smallest of three rounds.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`error.rs`](../../crates/values/src/error.rs) `ParseError` (`Copy`, inline quote), [`bytes.rs`](../../crates/values/src/bytes.rs) `read_array`

- **REQ-VALUES-PARSE-LINEAR** — The system shall exhibit parsing of every value type whose work grows at most linearly with
    the length of the text, for any input text, so that a long hostile text costs no more per character than a short one.
  - **Done when:** A developer parses, as each value type, texts of 1,000 and of 100,000 characters (spaces before `1`,
    colons only, and the digit `a` repeated), and the time per character of the long texts is at most four times that of
    the short ones in the smallest of three rounds.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`parse.rs`](../../crates/values/src/parse.rs) `trim_bytes` (the only walk over the whole input)

- **REQ-VALUES-PARSE-SPACE** — The system shall ignore the [whitespace](../../docs/reference/values.md#parse-rules) space,
    horizontal tab, carriage return, and line feed before and after the text of every value type when it parses, and shall
    refuse these characters inside the text, a text that is only these characters, and every other
    [white space character](../../docs/domain/text.md#characters) around the text.
  - **Done when:** A developer parses `\t 192.168.1.10\r\n` and reads `192.168.1.10`, and ` 00:1A:2B:3C:4D:5E ` and reads
    `00:1A:2B:3C:4D:5E`; `192.168. 1.10`, a text of three spaces, and `192.168.1.10` after a no-break space (U+00A0) are
    refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`parse.rs`](../../crates/values/src/parse.rs) `trim_bytes`

- **REQ-VALUES-PARSE-CASE** — The system shall accept every letter of every text form in either case when it parses: hex
    digits, and the `T` and `Z` of a timestamp.
  - **Done when:** A developer parses `00:1a:2B:3c:4D:5e` and reads `00:1A:2B:3C:4D:5E`, and
    `2023-11-14t22:13:20.000000000z` and reads `2023-11-14T22:13:20.000000000Z`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`parse.rs`](../../crates/values/src/parse.rs) `hex_digit`, [`time_parse.rs`](../../crates/values/src/time_parse.rs) `parse_ascii`

- **REQ-VALUES-MAC-PARSE** — The system shall parse a MAC address only from six two-digit hex pairs separated by colons, and
    refuse every other text.
  - **Done when:** A developer parses `00:1A:2B:3C:4D:5E` and reads it back; `00-1A-2B-3C-4D-5E`, `001A.2B3C.4D5E`, and
    `0:1A:2B:3C:4D:5E` are refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`mac.rs`](../../crates/values/src/mac.rs) `MacAddress::from_str`, [`parse.rs`](../../crates/values/src/parse.rs) `hex_pair`

- **REQ-VALUES-EUI64-PARSE** — The system shall parse an EUI-64 only from eight two-digit hex pairs separated by colons, and
    refuse every other text.
  - **Done when:** A developer parses `00:11:22:33:44:55:66:77` and reads it back; `00:11:22:33:44:55:66` and
    `00-11-22-33-44-55-66-77` are refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`eui64.rs`](../../crates/values/src/eui64.rs) `Eui64::from_str`

- **REQ-VALUES-IPV4-PARSE** — The system shall parse an IPv4 address only from four decimal octets from 0 to 255 separated by
    dots, each without a leading zero, and refuse every other text.
  - **Done when:** A developer parses `192.168.1.10` and `0.0.0.0` and reads them back; `192.168.001.010`, `01.2.3.4`,
    `256.0.0.1`, `1.2.3`, `1.2.3.4.5`, and `1..2.3` are refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv4.rs`](../../crates/values/src/ipv4.rs) `Ipv4Address::from_str`

- **REQ-VALUES-IPV6-PARSE** — The system shall parse an IPv6 address from eight groups of one to four hex digits separated by
    colons, or from fewer groups with exactly one `::` that stands for one or more zero groups, and refuse every other text.
  - **Done when:** A developer parses `2001:db8::1` and reads `2001:DB8::1`, and `1:2:3:4:5:6:7::` and reads
    `1:2:3:4:5:6:7:0`; `1::2::3`, `12345::1`, `::ffff:192.0.2.1`, and `fe80::1%eth0` are refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv6.rs`](../../crates/values/src/ipv6.rs) `Ipv6Address::from_str`

- **REQ-VALUES-UUID-PARSE** — The system shall parse a UUID only from 32 hex digits in groups of 8, 4, 4, 4, and 12 separated
    by hyphens, and refuse every other text.
  - **Done when:** A developer parses `01020304-0506-0708-090a-0b0c0d0e0f10` and reads the bytes 01 to 10;
    `{01020304-0506-0708-090A-0B0C0D0E0F10}`, `urn:uuid:01020304-0506-0708-090A-0B0C0D0E0F10`, and
    `0102030405060708090A0B0C0D0E0F10` are refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`uuid.rs`](../../crates/values/src/uuid.rs) `Uuid::from_str`

- **REQ-VALUES-TIME-PARSE** — The system shall parse a timestamp only from an RFC 3339 date and time by the
    [timestamp text rules](../../docs/reference/values.md#timestamp-text): zero to nine fraction digits, and `Z` or a
    numeric offset that it converts to UTC; and shall refuse every other text, among them a date that does not exist, an
    hour of 24, a second of 60, more than nine fraction digits, an offset out of range, and an instant outside the time
    range.
  - **Done when:** A developer parses `2023-11-14T22:13:20.000000001Z`, `2023-11-14T22:13:20Z`, and
    `2023-11-14T23:13:20.5+01:00` and reads `2023-11-14T22:13:20.000000001Z`, `2023-11-14T22:13:20.000000000Z`, and
    `2023-11-14T22:13:20.500000000Z`; `2023-02-29T00:00:00Z`, `2023-11-14T22:13:20.0000000001Z`,
    `2023-11-14T22:13:20+24:00`, and `1600-01-01T00:00:00Z` are refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`time_parse.rs`](../../crates/values/src/time_parse.rs) `parse_ascii`, [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::parse_with`

- **REQ-VALUES-TIME-PARSE-SHORT** — The system shall, when the caller asks for it in that call, also read a timestamp with a
    space instead of the `T` and without a zone, taking a missing zone as UTC; without that request it refuses both.
  - **Done when:** A developer parses `2023-11-14 22:13:20.000000000` with the short-form option and reads
    `2023-11-14T22:13:20.000000000Z`; without the option the same text is refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`time_parse.rs`](../../crates/values/src/time_parse.rs) `TimeParseOptions`

- **REQ-VALUES-ROUNDTRIP** — The system shall give back the same value when it parses the text it wrote for a value, in
    either letter case and, for a timestamp, in every form it writes, with the short-form option of
    REQ-VALUES-TIME-PARSE-SHORT where the text has a space or no zone.
  - **Done when:** A developer formats 10,000 values of each type, in upper and in lower case where the type has hex text,
    parses each text, and every result equals its source value.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::parse_with`, `format_into` and `from_str` of each type

- **REQ-VALUES-PARSE-FAILURE** — The system shall report a text it refuses as a failure without a value, for any input text,
    and shall never abort the calling program; a failure message, where one is given, has the
    [failure form](../../docs/reference/values.md#failure-texts).
  - **Done when:** A developer parses 100,000 random strings of 0 to 64 characters as each value type; each call returns a
    value or a failure, and the program keeps running.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`error.rs`](../../crates/values/src/error.rs) `ParseError`

- **REQ-VALUES-PARSE-QUOTE** — The system shall quote at most 32 [characters](../../docs/domain/text.md#characters) of a
    refused text in a failure message and never split a character at the cut, replace each control character, line or
    paragraph separator, and bidirectional formatting character of the quote by U+FFFD, and end a cut quote with `…`, by
    the [quote rules](../../docs/reference/values.md#failure-texts), so that untrusted input can neither forge nor reorder
    a log line nor grow the message.
  - **Done when:** A developer parses as each value type the text `x`, an escape character, a line feed, and 100 further
    characters, and the quote in the failure message holds 32 characters of the input, no control character, and a
    closing `…`; a text of 32 characters is quoted whole; the text of 31 characters `a`, the character U+1F600, and `b`
    is quoted as 31 `a`, U+1F600, and `…`; the characters U+2028 and U+202E are quoted as U+FFFD.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`error.rs`](../../crates/values/src/error.rs) `Quote::of`

- **REQ-VALUES-MAC-CLASS** — The system shall tell whether a MAC address is the broadcast address, a group or an individual
    address, and locally administered or universal, by the
    [classification table](../../docs/reference/values.md#classification).
  - **Done when:** A developer classifies `01:00:5E:00:00:01` and reads group and not broadcast, `FF:FF:FF:FF:FF:FF` and
    reads broadcast and group, and `02:00:00:00:00:01` and reads locally administered and individual.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`mac.rs`](../../crates/values/src/mac.rs) `MacAddress::is_broadcast`, `is_group`, `is_locally_administered`

- **REQ-VALUES-EUI64-CLASS** — The system shall tell whether an EUI-64 is a group or an individual identifier and locally
    administered or universal, by the same bits as a MAC address ([classification table](../../docs/reference/values.md#classification)).
  - **Done when:** A developer classifies `01:00:00:00:00:00:00:00` and reads group, and `02:00:00:00:00:00:00:01` and reads
    locally administered and individual.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`eui64.rs`](../../crates/values/src/eui64.rs) `Eui64::is_group`, `is_locally_administered`

- **REQ-VALUES-IPV4-CLASS** — The system shall tell whether an IPv4 address is private, loopback, multicast, link-local, and
    the limited broadcast address, by the [classification table](../../docs/reference/values.md#classification).
  - **Done when:** A developer classifies `172.31.255.255` and reads private, `172.32.0.0` and reads not private,
    `169.254.1.1` and reads link-local, and `192.168.1.255` and reads not broadcast.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv4.rs`](../../crates/values/src/ipv4.rs) `Ipv4Address::is_private`, `is_link_local`, `is_broadcast`

- **REQ-VALUES-IPV6-CLASS** — The system shall tell whether an IPv6 address is the loopback address, multicast, link-local,
    unique local, and IPv4-mapped, by the [classification table](../../docs/reference/values.md#classification).
  - **Done when:** A developer classifies `febf::1` and reads link-local, `fec0::1` and reads not link-local, `fd00::1` and
    reads unique local, and `::ffff:c000:201` and reads IPv4-mapped.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv6.rs`](../../crates/values/src/ipv6.rs) `Ipv6Address::is_link_local`, `is_unique_local`, `is_ipv4_mapped`

- **REQ-VALUES-IPV6-GROUPS** — The system shall give the eight 16-bit groups of an IPv6 address, first group first.
  - **Done when:** A developer reads the groups of `2001:DB8::1` and gets 0x2001, 0x0DB8, 0, 0, 0, 0, 0, 1.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`ipv6.rs`](../../crates/values/src/ipv6.rs) `Ipv6Address::groups`

- **REQ-VALUES-TIME-RANGE** — The system shall represent a timestamp as a signed count of nanoseconds since
    1970-01-01T00:00:00Z, covering the [time range](../../docs/reference/values.md#time-range) of a signed 64-bit count.
  - **Done when:** A developer creates the timestamps of the smallest and the largest count and reads
    `1677-09-21T00:12:43.145224192Z` and `2262-04-11T23:47:16.854775807Z`.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::MIN`, `Timestamp::MAX`

- **REQ-VALUES-TIME-UNITS** — The system shall create a timestamp from nanoseconds, microseconds, milliseconds, seconds, and
    seconds plus nanoseconds, each count a signed 64-bit number, add the nanoseconds of the last form as given, and refuse
    a count whose instant lies outside the time range instead of wrapping.
  - **Done when:** A developer creates the timestamp of 1 second plus 1,500,000,000 nanoseconds and reads
    `1970-01-01T00:00:02.500000000Z`; the creation from 9,300,000,000 seconds is refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::from_secs`, `from_secs_nanos`

- **REQ-VALUES-TIME-PARTS** — The system shall read a timestamp as nanoseconds, microseconds, milliseconds, whole seconds, and
    the nanoseconds within the second, with each coarser unit cut toward zero, so the parts of an instant before 1970 are
    zero or negative.
  - **Done when:** A developer reads the timestamp of 1,500,000,999 nanoseconds as 1,500,000 microseconds, 1,500
    milliseconds, 1 second, and 500,000,999 nanoseconds within the second, and the timestamp of −1,500,000,000 nanoseconds
    as −1 second and −500,000,000 nanoseconds within the second.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::as_secs`, `Timestamp::subsec_nanos`

- **REQ-VALUES-TIME-FROM-CIVIL** — The system shall create a timestamp from UTC [calendar fields](../../docs/reference/values.md#calendar-fields)
    (year, month, day, hour, minute, second, nanosecond), and refuse a date that does not exist, a field outside its range,
    and an instant outside the time range.
  - **Done when:** A developer creates the timestamp of 2023-11-14 22:13:20 and 1 nanosecond and reads
    `2023-11-14T22:13:20.000000001Z`; 2023-02-29, hour 24, second 60, nanosecond 1,000,000,000, and the year 1600 are
    refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::from_civil`, [`civil.rs`](../../crates/values/src/civil.rs) `days_from_civil`

- **REQ-VALUES-TIME-TO-CIVIL** — The system shall give the UTC calendar fields of a timestamp (year, month, day, hour, minute,
    second, nanosecond, and day of the week), also for an instant before 1970.
  - **Done when:** A developer reads the fields of the timestamp of 1,700,000,000 seconds and gets 2023, 11, 14, 22, 13,
    20, 0, Tuesday, and of −1 nanosecond and gets 1969, 12, 31, 23, 59, 59, 999,999,999, Wednesday.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::to_civil`, [`civil.rs`](../../crates/values/src/civil.rs) `CivilTime::weekday`

- **REQ-VALUES-TIME-NOW** — The system shall give the current UTC instant as a timestamp, at the resolution of the operating
    system clock, to any thread at any time, without state shared between calls.
  - **Done when:** A developer reads the current timestamp and the system clock, and the two differ by less than one second;
    eight threads read it at the same time and each gets a timestamp within one second of the clock.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::now`

- **REQ-VALUES-TIME-ARITH** — The system shall add a duration to a timestamp, subtract a duration from it, and give the
    signed duration of one timestamp minus another, each duration a signed 64-bit count of nanoseconds
    ([duration range](../../docs/reference/values.md#time-range)), exact to 1 nanosecond and negative when the subtracted
    timestamp is later, and shall report a result outside the time range or outside the duration range as a failure
    instead of wrapping.
  - **Done when:** A developer adds 1.5 seconds to `2023-11-14T22:13:20.000000000Z` and reads
    `2023-11-14T22:13:21.500000000Z`; the later of two timestamps 150 ns apart minus the earlier is 150 ns; the timestamp
    of 1 second minus that of 5 seconds is −4 seconds; adding 1 microsecond to the largest timestamp, and the largest
    timestamp minus the timestamp of −1 nanosecond, are refused.
  - **State:** active · **Met:** ✅
  - **Proof:** test
  - **Built in:** [`timestamp.rs`](../../crates/values/src/timestamp.rs) `Timestamp::checked_add_nanos`, `checked_nanos_since`
