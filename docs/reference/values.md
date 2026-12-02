<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Values — reference

Exact forms of the value types. Requirements: [values](../../spec/requirements/values.md). Outside standards:
[network identifiers](../domain/network-identifiers.md), [time](../domain/time.md).

## Binary forms

| Value | Bytes | Order | Read from a longer sequence |
|-------|-------|-------|-----------------------------|
| MAC address | 6 | network byte order | first 6 bytes |
| EUI-64 | 8 | network byte order | first 8 bytes |
| IPv4 address | 4 | network byte order | first 4 bytes |
| IPv6 address | 16 | network byte order | first 16 bytes |
| UUID | 16 | network byte order, the byte order of the text | first 16 bytes |
| Timestamp | 8 | big-endian two's complement nanoseconds | first 8 bytes |

A UUID keeps its bytes in text order. It is not the mixed byte order some platforms use for their GUID type, which swaps the
first three groups.

## Integer forms

One integer form per value type:

| Value | Integer form | An integer that does not fit |
|-------|--------------|------------------------------|
| MAC address | unsigned, 48 bits | refused (above 2⁴⁸ − 1) |
| EUI-64 | unsigned, 64 bits | — |
| IPv4 address | unsigned, 32 bits | — |
| IPv6 address | unsigned, 128 bits | — |
| UUID | unsigned, 128 bits | — |
| Timestamp | signed, 64 bits: nanoseconds since 1970-01-01T00:00:00Z | — |

In every form the first byte on the wire is the most significant byte. A 128-bit integer is the language's own integer
type on every target, 32-bit and WebAssembly included.

## Text forms

| Value | Form | Example | Characters | Text options |
|-------|------|---------|------------|--------------------|
| MAC address | `XX:XX:XX:XX:XX:XX` | `00:1A:2B:3C:4D:5E` | 17, always | yes |
| EUI-64 | `XX:XX:XX:XX:XX:XX:XX:XX` | `00:11:22:33:44:55:66:77` | 23, always | yes |
| IPv4 address | dotted decimal, no leading zeros | `192.168.1.10` | 7 to 15 | none; any option is refused |
| IPv6 address | [compressed groups](#ipv6-text) | `2001:DB8::1` | 2 to 39 | yes |
| UUID | `XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX` | `01020304-0506-0708-090A-0B0C0D0E0F10` | 36, always | yes |
| Timestamp | `yyyy-MM-ddTHH:mm:ss.nnnnnnnnnZ`, UTC | `2023-11-14T22:13:20.000000000Z` | 30, or 29 without the zone mark | space for `T`, no `Z` ([timestamp text](#timestamp-text)); any other option is refused |

All text forms are ASCII. The letter case option has two values, upper case (the default) and lower case. The timestamp
options are two independent switches, both off by default.

## IPv6 text

| Rule | Example input groups | Text |
|------|----------------------|------|
| Each group without leading zeros | `2001:0db8:0001:0000:0000:0000:0000:0abc` | `2001:DB8:1::ABC` |
| The longest run of two or more zero groups becomes `::` | `2001:0db8:0000:0000:0000:0000:0000:0001` | `2001:DB8::1` |
| A longer run wins over an earlier, shorter one | `0001:0000:0000:0002:0000:0000:0000:0003` | `1:0:0:2::3` |
| Of two equally long runs, the first becomes `::` | `0001:0000:0000:0002:0000:0000:0003:0004` | `1::2:0:0:3:4` |
| A single zero group stays `0` | `2001:0db8:0000:0001:0001:0001:0001:0001` | `2001:DB8:0:1:1:1:1:1` |
| A run at the start or end gives a leading or trailing `::` | `0000:…:0000:0001`, `0001:0000:…:0000` | `::1`, `1::` |
| All zero | eight zero groups | `::` |
| No dotted IPv4 part, also for an IPv4-mapped address | `0000:…:ffff:c000:0201` | `::FFFF:C000:201` |

## Parse rules

| Rule | Holds for | Example |
|------|-----------|---------|
| Whitespace before and after the text is ignored: space, horizontal tab, carriage return, line feed | all six types | `\t 192.168.1.10\r\n` → 192.168.1.10 |
| Every other [white space character](../domain/text.md#characters) around the text is refused | all six types | `192.168.1.10` after a no-break space U+00A0 refused |
| Whitespace inside the text is refused, and so is a text of only whitespace | all six types | `192.168. 1.10` refused |
| Every letter is accepted in either case | hex digits; `T` and `Z` of a timestamp | `2023-11-14t22:13:20.000000000z` |
| A decimal number has no leading zero, except the number 0 itself | IPv4 octets | `01.2.3.4` refused |
| A hex field has its fixed width | MAC and EUI-64 pairs (2), UUID groups (8, 4, 4, 4, 12) | `0:1A:2B:3C:4D:5E` refused |
| A hex field has 1 to 4 digits; leading zeros are part of the grammar | IPv6 groups | `2001:0db8::1` |
| Digits of a timestamp have their fixed width; only the fraction varies (1 to 9) | timestamp fields ([timestamp text](#timestamp-text)) | `2023-1-14…` refused |

## Timestamp text

| Direction | Form |
|-----------|------|
| Written | `yyyy-MM-ddTHH:mm:ss.nnnnnnnnnZ`: nine fraction digits; on request a space instead of `T`, and no `Z` (REQ-VALUES-TIME-TEXT-OPTIONS) |
| Read | RFC 3339 § 5.6 `date-time`: `yyyy-MM-dd`, `T` or `t`, `HH:mm:ss`, then optionally `.` and 1 to 9 digits, then `Z`, `z`, or `+HH:mm` / `-HH:mm` |

| Reading rule | Example |
|--------------|---------|
| Fewer than nine fraction digits are filled with zeros on the right | `…20.5Z` → 500,000,000 ns |
| A numeric offset is subtracted to give UTC; `-00:00` means UTC | `…23:13:20+01:00` → `…22:13:20Z` |
| An offset has hours 00 to 23 and minutes 00 to 59, with a colon | `+24:00`, `+0100` refused |
| More than nine fraction digits are refused, never cut | `…20.0000000001Z` refused |
| A second of 60 is refused (no leap seconds) | `…23:59:60Z` refused |
| A missing offset, missing seconds, a space for `T`, or the basic format without separators is refused | `2023-11-14T22:13:20` refused |
| The date fields are separated by `-` and the time fields by `:`, each at its fixed place; any other separator is refused | `2023/11/14T22:13:20Z` refused |
| Only `.` opens the fraction; the comma that ISO 8601 also allows is refused | `…20,5Z` refused |
| The instant after the offset must lie in the time range | `2262-04-12T00:47:17+01:00` refused |
| Only with the short-form reading option: a space instead of `T`, and a missing zone taken as UTC (REQ-VALUES-TIME-PARSE-SHORT) | `2023-11-14 22:13:20.5` → `…22:13:20.500000000Z` |

## Calendar fields

UTC, proleptic Gregorian calendar.

| Field | Range when creating | Notes |
|-------|---------------------|-------|
| Year | 1677 to 2262, within the time range | four digits in the text; in 1677 and 2262 the instant, not the year, decides ([time range](#time-range)) |
| Month | 1 to 12 | |
| Day | 1 to the length of the month, leap years by the Gregorian rule | |
| Hour | 0 to 23 | |
| Minute | 0 to 59 | |
| Second | 0 to 59 | no leap second ([time](../domain/time.md)) |
| Nanosecond | 0 to 999,999,999 | |
| Day of the week | read only | Monday to Sunday |

## Classification

Whether a value is all zero (IPv6: the unspecified address) is REQ-VALUES-DEFAULT-ZERO for every type.

| Value | Class | Holds when |
|-------|-------|------------|
| MAC address | broadcast | all 48 bits set: `FF:FF:FF:FF:FF:FF` |
| MAC address | group (multicast) | bit 0 of the first byte is set |
| MAC address | individual (unicast) | bit 0 of the first byte is clear |
| MAC address | locally administered | bit 1 of the first byte is set |
| MAC address | universal (global) | bit 1 of the first byte is clear |
| EUI-64 | group | bit 0 of the first byte is set |
| EUI-64 | individual | bit 0 of the first byte is clear |
| EUI-64 | locally administered | bit 1 of the first byte is set |
| EUI-64 | universal | bit 1 of the first byte is clear |
| IPv4 address | private | in 10.0.0.0/8, 172.16.0.0/12, or 192.168.0.0/16 |
| IPv4 address | loopback | in 127.0.0.0/8 |
| IPv4 address | multicast | in 224.0.0.0/4 |
| IPv4 address | link-local | in 169.254.0.0/16 |
| IPv4 address | broadcast | exactly 255.255.255.255; a directed broadcast of a subnet is not |
| IPv6 address | loopback | exactly `::1` |
| IPv6 address | multicast | in ff00::/8 |
| IPv6 address | link-local | in fe80::/10 |
| IPv6 address | unique local | in fc00::/7 |
| IPv6 address | IPv4-mapped | in ::ffff:0:0/96 |

The classes are independent tests: the broadcast MAC address is also a group address and locally administered.

## Time range

Signed 64-bit count of nanoseconds since 1970-01-01T00:00:00Z.

| Bound | Nanoseconds | Text |
|-------|-------------|------|
| Smallest | −9,223,372,036,854,775,808 | `1677-09-21T00:12:43.145224192Z` |
| Epoch | 0 | `1970-01-01T00:00:00.000000000Z` |
| Largest | 9,223,372,036,854,775,807 | `2262-04-11T23:47:16.854775807Z` |

A duration is a signed 64-bit count of nanoseconds (checked 64-bit difference):
−9,223,372,036,854,775,808 to 9,223,372,036,854,775,807 ns, about ±292 years. Two timestamps more than that apart have no
duration; `time-max` minus the timestamp −1 ns is refused (REQ-VALUES-TIME-ARITH).

## Failure texts

Error texts follow the error-text rule of the crate: lower case, no trailing period.

| Value | Text |
|-------|------|
| MAC address | `input '{text}' is not a valid MAC address` |
| EUI-64 | `input '{text}' is not a valid EUI-64` |
| IPv4 address | `input '{text}' is not a valid IPv4 address` |
| IPv6 address | `input '{text}' is not a valid IPv6 address` |
| UUID | `input '{text}' is not a valid UUID` |
| Timestamp | `input '{text}' is not a valid timestamp` |

`{text}` is the quote of the refused input (REQ-VALUES-PARSE-QUOTE):

| Rule | Example |
|------|---------|
| At most the first 32 characters of the input | an input of 132 characters quotes 32 of them |
| A character is one Unicode scalar value ([text § Characters](../domain/text.md#characters)); the cut never splits one | 31 × `a`, U+1F600, `b` quotes 31 × `a`, U+1F600, and `…` |
| Each [control character](../domain/text.md#characters) (category Cc) is replaced by U+FFFD | a line feed, an escape, or U+0085 shows as `�` |
| The line and paragraph separators U+2028 and U+2029 and the bidirectional formatting characters U+202A to U+202E and U+2066 to U+2069 are replaced by U+FFFD | U+2028 or U+202E shows as `�` |
| A cut quote ends with `…` (U+2026) | 33 × `a` quotes 32 × `a` and `…` |
| An input of 32 characters or fewer is quoted whole, without `…` | 32 × `a` quotes 32 × `a` |

A text option has no refusal text (REQ-VALUES-HEX-OPTIONS): the options are typed, so an unknown option fails to build,
and `{}` refuses precision, `+`, `-`, `#`, and `0` with `fmt::Error`.
