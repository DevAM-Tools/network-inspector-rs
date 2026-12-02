<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Values — test cards

Requirements: [values](../requirements/values.md). Inputs: [fixtures](../../docs/reference/fixtures.md#values). Cards follow
the order of the requirements; under one requirement the class order happy, error, boundary, collection, absence,
concurrency, trust-boundary. Scenario cards close the file.

### TEST-VALUES-STANDALONE

- **Proves:** REQ-VALUES-STANDALONE
- **Class:** happy
- **Layer:** integration
- **Content:** A new program references only the value library and formats `mac-a`. Its resolved dependency list holds no other library of the product, and it prints `00:1A:2B:3C:4D:5E`. Catches a value library that pulls in the parse engine or the limits library.
- **State:** active · **Status:** ✅

### TEST-VALUES-FROM-BYTES

- **Proves:** REQ-VALUES-FROM-BYTES
- **Class:** happy
- **Layer:** unit
- **Content:** `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, and `uuid-a` are each given with exactly their byte count. Each creation succeeds and the text is the fixture's text. Catches a byte order swap or an off-by-one in the byte count.
- **State:** active · **Status:** ✅

### TEST-VALUES-FROM-BYTES-EMPTY

- **Proves:** REQ-VALUES-FROM-BYTES
- **Class:** error
- **Layer:** unit
- **Content:** An empty byte sequence is given to the creation of each of the five types. Each creation is refused and yields no value. Catches a read past the end on empty input.
- **State:** active · **Status:** ✅

### TEST-VALUES-FROM-BYTES-SHORT

- **Proves:** REQ-VALUES-FROM-BYTES
- **Class:** boundary
- **Layer:** unit
- **Content:** Each fixture of the five types is given without its last byte (5, 7, 3, 15, 15 bytes). Each creation is refused. Catches a length check that accepts one byte too few.
- **Out:** longer input (TEST-VALUES-FROM-BYTES-LONG)
- **State:** active · **Status:** ✅

### TEST-VALUES-FROM-BYTES-LONG

- **Proves:** REQ-VALUES-FROM-BYTES
- **Class:** boundary
- **Layer:** unit
- **Content:** Each fixture of the five types is given with one extra byte FF appended. Each creation succeeds and the text is the fixture's text. Catches a creation that reads from the end or refuses longer input.
- **State:** active · **Status:** ✅

### TEST-VALUES-FROM-BYTES-ANY

- **Proves:** REQ-VALUES-FROM-BYTES
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** Random byte sequences of length 0 to 20, 10,000 per type, seed 1, are given to the creation of each type. Every call returns a value or a refusal; a value exists exactly when the length reaches the type's byte count. Catches a crash or an accepted short sequence.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-FROM-BYTES

- **Proves:** REQ-VALUES-FROM-BYTES
- **Class:** happy
- **Layer:** unit
- **Content:** Timestamps are created from the bytes of `time-a` (17 97 9C FE 36 2A 00 00), from FF FF FF FF FF FF FF FF, and from the eight bytes that `time-max` writes. They are `time-a`, −1 ns, and `time-max`. Catches an unsigned or little-endian read.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-READ-LENGTH

- **Proves:** REQ-VALUES-FROM-BYTES
- **Class:** boundary
- **Layer:** unit
- **Content:** A timestamp is created from the seven bytes 17 97 9C FE 36 2A 00, from the empty sequence, and from the nine bytes 17 97 9C FE 36 2A 00 00 FF. The first two are refused; the third gives `time-a`. Catches a read past the end or from the end.
- **State:** active · **Status:** ✅

### TEST-VALUES-TO-BYTES

- **Proves:** REQ-VALUES-TO-BYTES
- **Class:** happy
- **Layer:** unit
- **Content:** The values of `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, and `uuid-a` are written into buffers of 20 bytes filled with AA. Each call reports the type's byte count, the first bytes equal the fixture, and the rest stays AA. Catches a write past the binary form or in the wrong byte order.
- **State:** active · **Status:** ✅

### TEST-VALUES-TO-BYTES-SHORT

- **Proves:** REQ-VALUES-TO-BYTES
- **Class:** boundary
- **Layer:** unit
- **Content:** Each of the five values is written into a buffer one byte shorter than its binary form, filled with AA. Each call reports a failure, not a count of bytes written, and the buffer stays all AA. Catches a partial write, or a short buffer reported as a success that wrote nothing.
- **Out:** a destination of exactly the binary form (TEST-VALUES-TO-BYTES-EXACT)
- **State:** active · **Status:** ✅

### TEST-VALUES-TO-BYTES-EXACT

- **Proves:** REQ-VALUES-TO-BYTES
- **Class:** boundary
- **Layer:** unit
- **Content:** Each of the five values is written into a buffer of exactly its byte count. Each call reports that count and the buffer equals the fixture. Catches a length check that needs one spare byte.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-BINARY

- **Proves:** REQ-VALUES-TO-BYTES
- **Class:** happy
- **Layer:** unit
- **Content:** `time-a` and the timestamp −1 ns are written into buffers of 8 bytes. The bytes are 17 97 9C FE 36 2A 00 00 and FF FF FF FF FF FF FF FF. Catches a little-endian or unsigned form.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-BINARY-SHORT

- **Proves:** REQ-VALUES-TO-BYTES
- **Class:** boundary
- **Layer:** unit
- **Content:** `time-a` is written into a buffer of 7 bytes filled with AA. The call reports a failure and the buffer stays all AA. Catches a partial write.
- **State:** active · **Status:** ✅

### TEST-VALUES-TO-BYTES-OWN

- **Proves:** REQ-VALUES-TO-BYTES
- **Class:** happy
- **Layer:** unit
- **Content:** The values of `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, `uuid-a`, and `time-a` each give their binary form as a value of its own. Each has exactly the type's byte count (6, 8, 4, 16, 16, 8) and equals the bytes the buffer write of the same value gives. Catches a form that differs from the buffer write or a missing type.
- **State:** active · **Status:** ✅

### TEST-VALUES-INTEGER-FORM

- **Proves:** REQ-VALUES-INTEGER-FORM
- **Class:** happy
- **Layer:** unit
- **Content:** The IPv4 address is created from 0xC0A8010A, the IPv6 address from the 128-bit integer 0x20010DB8000000000000000000000001, the UUID from 0x0102030405060708090A0B0C0D0E0F10, the MAC address from 0x001A2B3C4D5E, the EUI-64 from 0x0011223344556677. Their texts are those of `ipv4-a`, `ipv6-doc`, `uuid-a`, `mac-a`, and `eui-a`, and each reads back the same integer. Catches swapped halves or a little-endian integer form.
- **State:** active · **Status:** ✅

### TEST-VALUES-INTEGER-MAC-WIDE

- **Proves:** REQ-VALUES-INTEGER-FORM
- **Class:** boundary
- **Layer:** unit
- **Content:** A MAC address is created from 0xFFFFFFFFFFFF (48 bits), from 0x1000000000000 (49 bits), and from 0xFFAABB0011223344 (bit 48 clear, bits 49 to 63 partly set). The first gives `FF:FF:FF:FF:FF:FF` and reads back 0xFFFFFFFFFFFF; the other two are refused and yield no value. Catches an integer that is cut silently, or a width check that tests only bit 48.
- **State:** active · **Status:** ✅

### TEST-VALUES-INTEGER-WIDEST

- **Proves:** REQ-VALUES-INTEGER-FORM
- **Class:** boundary
- **Layer:** unit
- **Content:** The EUI-64 is created from 0xFFFFFFFFFFFFFFFF, the IPv4 address from 0xFFFFFFFF, the IPv6 address and the UUID from 2¹²⁸ − 1, and the timestamp from −9,223,372,036,854,775,808 and from 9,223,372,036,854,775,807 ns. The texts are `FF:FF:FF:FF:FF:FF:FF:FF`, `255.255.255.255`, `FFFF:FFFF:FFFF:FFFF:FFFF:FFFF:FFFF:FFFF`, `FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF`, and those of `time-min` and `time-max`, and each value reads back the same integer. Catches a type that loses its top bit or reads an unsigned integer as signed.
- **Out:** the widest MAC integer (TEST-VALUES-INTEGER-MAC-WIDE)
- **State:** active · **Status:** ✅

### TEST-VALUES-DEFAULT-ZERO

- **Proves:** REQ-VALUES-DEFAULT-ZERO
- **Class:** happy
- **Layer:** unit
- **Content:** The default value of each of the six types is formatted. The texts are `00:00:00:00:00:00`, `00:00:00:00:00:00:00:00`, `0.0.0.0`, `::`, `00000000-0000-0000-0000-000000000000`, and `1970-01-01T00:00:00.000000000Z`. Catches a default that is not the zero value.
- **State:** active · **Status:** ✅

### TEST-VALUES-IS-ZERO

- **Proves:** REQ-VALUES-DEFAULT-ZERO
- **Class:** boundary
- **Layer:** unit
- **Content:** For each of the six types, the default value and the value with only its lowest bit set are tested for zero. The default reads as zero; the other reads as not zero, also `::1` and the timestamp 1 ns. For IPv6 and UUID the value with only the lowest bit of the first half set, `0:0:0:1::` and `00000000-0000-0001-0000-000000000000`, reads as not zero too. Catches a zero test that looks at either half alone or at the text.
- **State:** active · **Status:** ✅

### TEST-VALUES-EQUALITY

- **Proves:** REQ-VALUES-EQUALITY
- **Class:** happy
- **Layer:** unit
- **Content:** `00:1a:2b:3c:4d:5e` and `00:1A:2B:3C:4D:5E` are parsed and both put into one hash set. The values are equal, their hash codes are equal, and the set holds one entry. For each of the six types, two values created from the integer 1 are equal, have equal hash codes, and a hash set holds them once. Catches equality that depends on the text that created the value, or on anything but the bits.
- **State:** active · **Status:** ✅

### TEST-VALUES-EQUALITY-LAST-BIT

- **Proves:** REQ-VALUES-EQUALITY
- **Class:** boundary
- **Layer:** unit
- **Content:** For each of the six types, the fixture value and the same value with its lowest bit flipped are compared. They are not equal. For IPv6 and UUID the same holds for the lowest bit of the first half. Catches equality that compares only one half or a truncated form.
- **State:** active · **Status:** ✅

### TEST-VALUES-ORDER

- **Proves:** REQ-VALUES-ORDER
- **Class:** happy
- **Layer:** unit
- **Content:** The IPv4 addresses 10.0.0.10, 9.255.255.255, and 10.0.0.2 are sorted. The order is 9.255.255.255, 10.0.0.2, 10.0.0.10. For each of the six types, the value created from the integer 1 orders before the value created from 2. Catches an order by text or by anything but the integer form.
- **State:** active · **Status:** ✅

### TEST-VALUES-ORDER-HALVES-SIGN

- **Proves:** REQ-VALUES-ORDER
- **Class:** boundary
- **Layer:** unit
- **Content:** `::ffff:ffff:ffff:ffff` sorts before `0:0:0:1::`; the UUID with bytes 80 00 … 00 sorts after the one with 7F FF … FF; the timestamp −1 ns sorts before 0. `1::1` sorts after `1::`, where the first halves are equal. Catches an order by the low half first, a signed compare of unsigned bytes, or an unsigned compare of time.
- **State:** active · **Status:** ✅

### TEST-VALUES-IMMUTABLE

- **Proves:** REQ-VALUES-IMMUTABLE
- **Class:** concurrency
- **Layer:** unit
- **Content:** One IPv6 value `ipv6-doc` is shared by 8 threads; each formats it 10,000 times into its own buffer, upper and lower case alternating. Every text equals `2001:DB8::1` or `2001:db8::1` in its turn. Catches shared formatting state.
- **State:** active · **Status:** ✅

### TEST-VALUES-SIZE

- **Proves:** REQ-VALUES-SIZE
- **Class:** happy
- **Layer:** unit
- **Content:** The size of each value type is read. MAC address, EUI-64, and timestamp take at most 8 bytes, IPv4 address 4, IPv6 address and UUID 16, and no type holds a pointer. Catches a value that grows by a tag, a padding field, or a heap reference.
- **State:** active · **Status:** ✅

### TEST-VALUES-HEX-UPPER

- **Proves:** REQ-VALUES-HEX-CASE
- **Class:** happy
- **Layer:** unit
- **Content:** `mac-a`, the EUI-64 AA BB CC DD EE FF 00 11, `ipv6-doc`, and `uuid-a` are formatted without an option. Every hex letter is upper case. Catches a default of lower case.
- **State:** active · **Status:** ✅

### TEST-VALUES-HEX-LOWER

- **Proves:** REQ-VALUES-HEX-CASE
- **Class:** happy
- **Layer:** unit
- **Content:** The same four values are formatted with lower case. Every hex letter is lower case, digits and separators are unchanged, and a following call without an option gives upper case again. Catches a case choice that sticks between calls.
- **State:** active · **Status:** ✅

### TEST-VALUES-HEX-OPTION-UNKNOWN

- **Proves:** REQ-VALUES-HEX-OPTIONS
- **Class:** error
- **Layer:** unit
- **Content:** Each of a MAC address, an EUI-64, an IPv6 address, and a UUID is asked for its text with an option other than the letter case, as characters and as bytes. Each of the eight requests is refused (the program does not build, or the call reports a refusal) and no character is written. Catches an unknown option that one of the hex types, or its byte form, silently ignores.
- **State:** active · **Status:** ✅

### TEST-VALUES-HEX-OPTION-FIRST

- **Proves:** REQ-VALUES-HEX-OPTIONS
- **Class:** error
- **Layer:** unit
- **Content:** Where options are checked at the call, `mac-a`, `eui-a`, `ipv6-doc`, and `uuid-a` are asked for their text with an option other than the letter case, and `ipv4-a` and `time-a` for their text in lower case, each into a buffer of 1 character and into a byte buffer of 1 byte. Each of the twelve calls reports the refused option, not the short buffer. Catches a length check that hides a wrong option in any of the six types, also one that only the byte form makes first.
- **State:** active · **Status:** ✅

### TEST-VALUES-TEXT-OPTION-NONE

- **Proves:** REQ-VALUES-HEX-OPTIONS
- **Class:** error
- **Layer:** unit
- **Content:** `ipv4-a` is asked for its text in lower case, and `time-a` likewise. Both requests are refused (the program does not build, or the call reports a refusal) and no character is written. Catches a text option that a type without hex digits silently ignores.
- **State:** active · **Status:** ✅

### TEST-VALUES-MAC-TEXT

- **Proves:** REQ-VALUES-MAC-TEXT
- **Class:** happy
- **Layer:** unit
- **Content:** `mac-a` is formatted. The text is `00:1A:2B:3C:4D:5E`, 17 characters. Catches a missing colon or a dropped leading zero.
- **State:** active · **Status:** ✅

### TEST-VALUES-MAC-TEXT-EXTREMES

- **Proves:** REQ-VALUES-MAC-TEXT
- **Class:** boundary
- **Layer:** unit
- **Content:** The MAC addresses of all zero bits and all one bits are formatted. The texts are `00:00:00:00:00:00` and `FF:FF:FF:FF:FF:FF`. Catches a lost first or last pair.
- **State:** active · **Status:** ✅

### TEST-VALUES-EUI64-TEXT

- **Proves:** REQ-VALUES-EUI64-TEXT
- **Class:** happy
- **Layer:** unit
- **Content:** `eui-a` is formatted. The text is `00:11:22:33:44:55:66:77`, 23 characters, with no colon at the end. Catches a trailing separator.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV4-TEXT

- **Proves:** REQ-VALUES-IPV4-TEXT
- **Class:** happy
- **Layer:** unit
- **Content:** `ipv4-a` and the address 0A 00 00 01 are formatted. The texts are `192.168.1.10` and `10.0.0.1`. Catches leading zeros or a reversed octet order.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV4-TEXT-DIGITS

- **Proves:** REQ-VALUES-IPV4-TEXT
- **Class:** boundary
- **Layer:** unit
- **Content:** The addresses 0.0.0.0, 9.10.99.100, and 255.255.255.255 are formatted from their bytes. The texts are exactly these, 7, 11, and 15 characters. Catches a wrong digit count at 9/10 and 99/100.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-TEXT

- **Proves:** REQ-VALUES-IPV6-TEXT
- **Class:** happy
- **Layer:** unit
- **Content:** `ipv6-doc` and `ipv6-mapped` are formatted. The texts are `2001:DB8::1` and `::FFFF:C000:201`. Catches a dotted IPv4 tail or uncompressed zeros.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-TEXT-RULES

- **Proves:** REQ-VALUES-IPV6-TEXT
- **Class:** boundary
- **Layer:** unit
- **Content:** Every row of the [IPv6 text table](../../docs/reference/values.md#ipv6-text) is formatted from its groups. Each text equals the row's text, including `1::2:0:0:3:4`, `1:0:0:2::3`, `2001:DB8:0:1:1:1:1:1`, `::1`, `1::`, and `::`. Catches the first run instead of the longest, the last instead of the first run on a tie, and `::` for a single zero group.
- **State:** active · **Status:** ✅

### TEST-VALUES-UUID-TEXT

- **Proves:** REQ-VALUES-UUID-TEXT
- **Class:** happy
- **Layer:** unit
- **Content:** `uuid-a` is formatted. The text is `01020304-0506-0708-090A-0B0C0D0E0F10`, 36 characters, hyphens at positions 9, 14, 19, and 24. Catches the mixed byte order of a platform GUID (`04030201-0605-0807-…`).
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-TEXT

- **Proves:** REQ-VALUES-TIME-TEXT
- **Class:** happy
- **Layer:** unit
- **Content:** `time-a` and the timestamp 1 ns are formatted. The texts are `2023-11-14T22:13:20.000000000Z` and `1970-01-01T00:00:00.000000001Z`. Catches a cut fraction or a missing `Z`.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PRE-EPOCH

- **Proves:** REQ-VALUES-TIME-TEXT
- **Class:** boundary
- **Layer:** unit
- **Content:** The timestamps −1 ns and −1,500,000,000 ns are formatted. The texts are `1969-12-31T23:59:59.999999999Z` and `1969-12-31T23:59:58.500000000Z`. Catches a negative fraction or a date rounded toward the epoch.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-TEXT-OPTIONS

- **Proves:** REQ-VALUES-TIME-TEXT-OPTIONS
- **Class:** happy
- **Layer:** unit
- **Content:** `time-a` is formatted with no option, with the space option, without the zone mark, and with both, and then again with no option, each as characters and as bytes. The texts are `2023-11-14T22:13:20.000000000Z`, `2023-11-14 22:13:20.000000000Z`, `2023-11-14T22:13:20.000000000`, `2023-11-14 22:13:20.000000000`, and the first text again, and each byte text is the ASCII bytes of its text. Catches an option that sticks between calls or changes another part of the text, or a byte form that ignores an option.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-OPTIONS-LENGTH

- **Proves:** REQ-VALUES-TIME-TEXT-OPTIONS, REQ-VALUES-TEXT-LENGTH, REQ-VALUES-FORMAT-BUFFER
- **Class:** boundary
- **Layer:** unit
- **Content:** The length of `time-a` is asked without the zone mark and with it: 29 and 30. `time-a` without the zone mark is formatted into buffers of 29 and 28 characters, also as bytes. The first holds the text, the second reports a failure and stays unchanged. Catches a length that ignores the option or a buffer check fixed at 30.
- **State:** active · **Status:** ✅

### TEST-VALUES-TEXT-LENGTH

- **Proves:** REQ-VALUES-TEXT-LENGTH
- **Class:** happy
- **Layer:** unit
- **Content:** The length is asked of `10.0.0.1`, `ipv6-doc`, `mac-a`, `eui-a`, `uuid-a`, and `time-a`. The answers are 8, 11, 17, 23, 36, and 30, and each equals the count the format then writes. Catches a length that differs from the text.
- **State:** active · **Status:** ✅

### TEST-VALUES-TEXT-LENGTH-BOUNDS

- **Proves:** REQ-VALUES-TEXT-LENGTH
- **Class:** boundary
- **Layer:** unit
- **Content:** The length is asked of 0.0.0.0, 255.255.255.255, `::`, and an IPv6 address with no zero group and four digits in every group. The answers are 7, 15, 2, and 39; the stated maxima are 15 and 39. Catches a maximum below the real longest text.
- **State:** active · **Status:** ✅

### TEST-VALUES-FORMAT-BUFFER

- **Proves:** REQ-VALUES-FORMAT-BUFFER
- **Class:** happy
- **Layer:** unit
- **Content:** `ipv4-a` is formatted into a buffer of 12 characters. The call reports 12 and the buffer holds `192.168.1.10`. Catches a format that needs spare room.
- **State:** active · **Status:** ✅

### TEST-VALUES-FORMAT-BUFFER-SHORT

- **Proves:** REQ-VALUES-FORMAT-BUFFER
- **Class:** boundary
- **Layer:** unit
- **Content:** Each of the six fixture values is formatted into a buffer one character shorter than its text, filled with `#`. Each call reports a failure and the buffer stays all `#`. Catches a partial text.
- **State:** active · **Status:** ✅

### TEST-VALUES-FORMAT-BUFFER-LARGER

- **Proves:** REQ-VALUES-FORMAT-BUFFER
- **Class:** boundary
- **Layer:** unit
- **Content:** `mac-a` is formatted into a buffer of 20 characters filled with `#`. The call reports 17, and the buffer reads `00:1A:2B:3C:4D:5E###`. Catches a format that pads or clears the rest of the buffer.
- **State:** active · **Status:** ✅

### TEST-VALUES-TEXT-BYTES

- **Proves:** REQ-VALUES-TEXT-BYTES
- **Class:** happy
- **Layer:** unit
- **Content:** `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, `uuid-a`, and `time-a` are each written as text into a byte buffer of exactly their text length, and `uuid-a` once more in lower case. Each call reports the text length, and the bytes are the ASCII codes of the fixture's text and of `01020304-0506-0708-090a-0b0c0d0e0f10`. Catches a byte form of one type that differs from its character text, ignores the letter case, or uses two bytes per character.
- **State:** active · **Status:** ✅

### TEST-VALUES-TEXT-BYTES-SHORT

- **Proves:** REQ-VALUES-TEXT-BYTES
- **Class:** boundary
- **Layer:** unit
- **Content:** Each of the six fixture values is written as text into a byte buffer one byte shorter than its text, filled with 00. Each call reports a failure and the buffer stays all 00. Catches a partial byte text.
- **State:** active · **Status:** ✅

### TEST-VALUES-CULTURE

- **Proves:** REQ-VALUES-CULTURE
- **Class:** happy
- **Layer:** integration
- **Content:** A child program formats `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, `uuid-a`, and `time-a` as characters and as bytes and parses each text back, once started with the language and region set to German (de-DE) and once to Arabic (ar-SA); only the child's own environment carries the setting. Every text, every byte text, and every parsed value equals those of a run without the setting. Catches a decimal separator, a digit shape, or a calendar taken from the settings, also by the byte form alone.
- **State:** active · **Status:** ✅

### TEST-VALUES-FORMAT-NO-HEAP

- **Proves:** REQ-VALUES-FORMAT-NO-HEAP
- **Class:** happy
- **Layer:** unit
- **Content:** 10,000 values of each type are formatted, as characters and as bytes, into one reused buffer, and once more into a buffer one character shorter than the text, in three rounds. The allocation counter of the smallest round reads zero. Catches a hidden temporary string, also on the refusal of a short buffer.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-NO-HEAP

- **Proves:** REQ-VALUES-PARSE-NO-HEAP
- **Class:** happy
- **Layer:** unit
- **Content:** 10,000 valid texts of each type and 10,000 refused texts from `random-text` are parsed, and 10,000 values of each type are created from bytes of the type's byte count and 10,000 from one byte fewer, in three rounds. The allocation counter of the smallest round reads zero. Catches an allocation on the failure path, such as an error message built for a refused text or a byte sequence that is too short.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-LINEAR

- **Proves:** REQ-VALUES-PARSE-LINEAR
- **Class:** happy
- **Layer:** unit
- **Content:** Three texts are built at 1,000 and at 100,000 characters: spaces followed by `1`, colons only, and the digit `a` repeated. Each is parsed as each of the six types, in three rounds. The time per character of the 100,000-character texts is at most four times that of the 1,000-character texts in the smallest round. Catches a parser that scans the text again for each character or each group.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-SPACE

- **Proves:** REQ-VALUES-PARSE-SPACE
- **Class:** happy
- **Layer:** unit
- **Content:** The text of each fixture of the six types is parsed with a space, a tab, a carriage return, and a line feed before and after it. Each value equals its fixture. Catches a parser that refuses surrounding whitespace or keeps it in the value.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-SPACE-INSIDE

- **Proves:** REQ-VALUES-PARSE-SPACE
- **Class:** error
- **Layer:** unit
- **Content:** `192.168. 1.10`, `00:1A:2B: 3C:4D:5E`, `2001:db8:: 1`, `01020304-0506-0708-090A-0B0C0D0E0F10 x`, and `2023-11-14T22:13:20 .000000000Z` are parsed. Each is refused. Catches whitespace that is skipped inside the text.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-SPACE-OTHER

- **Proves:** REQ-VALUES-PARSE-SPACE
- **Class:** error
- **Layer:** unit
- **Content:** `192.168.1.10` after a no-break space U+00A0, `00:1A:2B:3C:4D:5E` followed by a vertical tab U+000B, `2001:db8::1` followed by a line separator U+2028, `01020304-0506-0708-090A-0B0C0D0E0F10` after an ideographic space U+3000, and `2023-11-14T22:13:20.000000000Z` followed by a next line U+0085 are parsed. Each is refused. Catches a parser that removes every Unicode white space character around the text instead of the four of the parse rules.
- **Out:** whitespace inside the text (TEST-VALUES-PARSE-SPACE-INSIDE)
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-SPACE-ONLY

- **Proves:** REQ-VALUES-PARSE-SPACE
- **Class:** boundary
- **Layer:** unit
- **Content:** The empty text, one space, and the text `\t\r\n` are parsed as each of the six types. Each is refused. Catches a text of only whitespace read as the zero value.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-CASE-TIME

- **Proves:** REQ-VALUES-PARSE-CASE
- **Class:** happy
- **Layer:** unit
- **Content:** `2023-11-14t22:13:20.000000000z` and `2023-11-14t22:13:20.000000000Z` are parsed. Both equal `time-a`. Catches a timestamp parser that needs upper-case letters while the hex parsers take either case.
- **State:** active · **Status:** ✅

### TEST-VALUES-MAC-PARSE

- **Proves:** REQ-VALUES-MAC-PARSE, REQ-VALUES-PARSE-CASE
- **Class:** happy
- **Layer:** unit
- **Content:** `00:1a:2B:3c:4D:5e` is parsed. The value equals `mac-a`. Catches a parser that accepts only one letter case.
- **State:** active · **Status:** ✅

### TEST-VALUES-MAC-PARSE-FORMS

- **Proves:** REQ-VALUES-MAC-PARSE
- **Class:** error
- **Layer:** unit
- **Content:** `00-1A-2B-3C-4D-5E`, `001A.2B3C.4D5E`, `001A2B3C4D5E`, `00:1A:2B:3C:4D:5G`, and `001A:2B:3C:4D:5E:` (17 characters, five colons in other places) are parsed. Each is refused. Catches other spellings that a lenient parser accepts, or a parser that checks the length and the colons but not where the colons stand.
- **State:** active · **Status:** ✅

### TEST-VALUES-MAC-PARSE-LENGTH

- **Proves:** REQ-VALUES-MAC-PARSE
- **Class:** boundary
- **Layer:** unit
- **Content:** `00:1A:2B:3C:4D:5`, `00:1A:2B:3C:4D:5E0`, `0:1A:2B:3C:4D:5E`, and the empty text are parsed. Each is refused. Catches a pair of one digit or a missing digit that is accepted.
- **State:** active · **Status:** ✅

### TEST-VALUES-EUI64-PARSE

- **Proves:** REQ-VALUES-EUI64-PARSE
- **Class:** happy
- **Layer:** unit
- **Content:** `00:11:22:33:44:55:66:77` is parsed. The value equals `eui-a`. Catches a wrong group count.
- **State:** active · **Status:** ✅

### TEST-VALUES-EUI64-PARSE-FORMS

- **Proves:** REQ-VALUES-EUI64-PARSE
- **Class:** error
- **Layer:** unit
- **Content:** `00:11:22:33:44:55:66`, `00-11-22-33-44-55-66-77`, `00:11:22:33:44:55:66:77:88`, `00:11:22:33:44:55:66:7G`, and `0011:22:33:44:55:66:77:` (23 characters, seven colons in other places) are parsed. Each is refused. Catches a MAC text accepted as an EUI-64, a character that is no hex digit read as one, or a parser that checks the length and the colons but not where the colons stand.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV4-PARSE

- **Proves:** REQ-VALUES-IPV4-PARSE
- **Class:** happy
- **Layer:** unit
- **Content:** `192.168.1.10` is parsed. The value equals `ipv4-a`. Catches a reversed octet order.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV4-PARSE-FORMS

- **Proves:** REQ-VALUES-IPV4-PARSE
- **Class:** error
- **Layer:** unit
- **Content:** `1.2.3.a`, `+1.2.3.4`, `1.2. 3.4`, `0x1.2.3.4`, and `3232235786` are parsed. Each is refused. Catches signs, hex, inner whitespace, or a single integer accepted.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV4-PARSE-OCTETS

- **Proves:** REQ-VALUES-IPV4-PARSE
- **Class:** boundary
- **Layer:** unit
- **Content:** `255.255.255.255` is accepted; `256.0.0.1`, `1.2.3`, `1.2.3.4.5`, `1..2.3`, `.1.2.3`, and `1.2.3.` are refused. Catches an octet above 255 or a wrong octet count.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV4-PARSE-ZEROS

- **Proves:** REQ-VALUES-IPV4-PARSE
- **Class:** boundary
- **Layer:** unit
- **Content:** `0.0.0.0` and `10.0.0.1` are accepted; `192.168.001.010`, `01.2.3.4`, `00.0.0.0`, and `0000000255.0.0.1` are refused. Catches an octet with a leading zero read as decimal or octal.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-PARSE

- **Proves:** REQ-VALUES-IPV6-PARSE
- **Class:** happy
- **Layer:** unit
- **Content:** `2001:db8::1` and `2001:0DB8:0000:0000:0000:0000:0000:0001` are parsed. Both values equal `ipv6-doc`. Catches a parser that needs the compressed or the full form.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-PARSE-FORMS

- **Proves:** REQ-VALUES-IPV6-PARSE
- **Class:** error
- **Layer:** unit
- **Content:** `1::2::3`, `::ffff:192.0.2.1`, `fe80::1%eth0`, `[2001:db8::1]`, and `2001:db8::g` are parsed. Each is refused. Catches a second `::`, a dotted tail, a zone, or brackets accepted.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-PARSE-GROUPS

- **Proves:** REQ-VALUES-IPV6-PARSE
- **Class:** boundary
- **Layer:** unit
- **Content:** `::` and `1:2:3:4:5:6:7::` are accepted as all zero and as `1:2:3:4:5:6:7:0`; `1:2:3:4:5:6:7:8::`, `1:2:3:4:5:6:7`, `1:2:3:4:5:6:7:8:9`, `12345::1`, and `:1:2:3:4:5:6:7` are refused. Catches `::` for zero groups where none are left, or a five-digit group.
- **State:** active · **Status:** ✅

### TEST-VALUES-UUID-PARSE

- **Proves:** REQ-VALUES-UUID-PARSE
- **Class:** happy
- **Layer:** unit
- **Content:** `01020304-0506-0708-090a-0b0c0d0e0f10` is parsed. The value equals `uuid-a`. Catches a byte order swap on parse.
- **State:** active · **Status:** ✅

### TEST-VALUES-UUID-PARSE-FORMS

- **Proves:** REQ-VALUES-UUID-PARSE
- **Class:** error
- **Layer:** unit
- **Content:** `{01020304-0506-0708-090A-0B0C0D0E0F10}`, `urn:uuid:01020304-0506-0708-090A-0B0C0D0E0F10`, `0102030405060708090A0B0C0D0E0F10`, `01020304-0506-0708-090A0B0C-0D0E0F10`, the 35- and 37-character texts `01020304-0506-0708-090A-0B0C0D0E0F1` and `01020304-0506-0708-090A-0B0C0D0E0F100`, and the 36-character text `01020304-0506-0708-090A-0B0C0D0E0F1G` are parsed. Each is refused. Catches other GUID spellings accepted, or a character that is no hex digit read as one.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARSE

- **Proves:** REQ-VALUES-TIME-PARSE
- **Class:** happy
- **Layer:** unit
- **Content:** `2023-11-14T22:13:20.000000001Z` is parsed. The value is 1,700,000,000,000,000,001 ns. Catches a lost fraction.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARSE-RFC3339

- **Proves:** REQ-VALUES-TIME-PARSE
- **Class:** happy
- **Layer:** unit
- **Content:** `2023-11-14T22:13:20Z`, `2023-11-14T22:13:20.5Z`, `2023-11-14T22:13:20.123456789Z`, `2023-11-14T23:13:20+01:00`, `2023-11-14T17:13:20.25-05:00`, and `2023-11-14T22:13:20-00:00` are parsed. They read `time-a`, `time-a` + 500,000,000 ns, `time-a` + 123,456,789 ns, `time-a`, `time-a` + 250,000,000 ns, and `time-a`. Catches a fraction read as a whole number of nanoseconds or an offset added instead of subtracted.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARSE-OFFSET

- **Proves:** REQ-VALUES-TIME-PARSE
- **Class:** boundary
- **Layer:** unit
- **Content:** `2023-12-31T23:30:00-01:00` and `2024-01-01T00:30:00+01:00` read `2024-01-01T00:30:00.000000000Z` and `2023-12-31T23:30:00.000000000Z`; `+23:59` and `-23:59` are accepted; `+24:00`, `+12:60`, and `+1:00` are refused; `2262-04-11T23:47:16Z` is accepted and `2262-04-12T00:47:17+01:00` (the same instant plus 1 s) is refused. Catches an offset that crosses a day or the range edge wrongly.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARSE-FORMS

- **Proves:** REQ-VALUES-TIME-PARSE
- **Class:** error
- **Layer:** unit
- **Content:** `2023-11-14 22:13:20Z` (space for `T`), `2023-11-14T22:13:20.0000000001Z` (ten fraction digits), `2023-11-14T22:13:20.Z` (a dot without digits), `2023-11-14T22:13:20` (no offset), `2023-11-14T22:13Z` (no seconds), `2023-11-14T22:13:20+0100` (offset without colon), `20231114T221320Z` (basic format), `2023-1-14T22:13:20Z` (a one-digit month), `2023-11-14T22:1a:20Z` (a letter in the minute), `2023/11/14T22:13:20Z` (slashes in the date), `2023-11-14T22-13-20Z` (hyphens in the time), and `2023-11-14T22:13:20,5Z` (a comma as the decimal sign) are parsed. Each is refused. Catches a parser that accepts what RFC 3339 does not, such as the comma that ISO 8601 allows, reads a field of another width or a character that is no digit, reads the digit fields by their places without checking the separators between them, or cuts fraction digits silently.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARSE-CALENDAR

- **Proves:** REQ-VALUES-TIME-PARSE
- **Class:** boundary
- **Layer:** unit
- **Content:** `2024-02-29T00:00:00.000000000Z` and `2023-12-31T23:59:59.999999999Z` are accepted; `2023-02-29T00:00:00.000000000Z`, `2023-04-31T00:00:00.000000000Z`, `2023-11-14T24:00:00.000000000Z`, `2023-11-14T00:60:00.000000000Z`, `2016-12-31T23:59:60.000000000Z`, `2023-00-01T00:00:00.000000000Z`, `2023-13-01T00:00:00.000000000Z`, `2023-01-00T00:00:00.000000000Z`, and `2023-01-32T00:00:00.000000000Z` are refused. Catches a day-of-month check that ignores the month or the leap year.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARSE-RANGE

- **Proves:** REQ-VALUES-TIME-PARSE
- **Class:** boundary
- **Layer:** unit
- **Content:** The texts of `time-min` and `time-max` are parsed and read as `time-min` and `time-max`; `1677-09-21T00:12:43.145224191Z`, `2262-04-11T23:47:16.854775808Z`, and `1600-01-01T00:00:00.000000000Z` are refused. Catches a wrapped count at the edges, also one that wraps silently because the whole seconds of `time-min` (−9,223,372,037 s) times 10⁹ leave the signed 64-bit range before its fraction is added.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARSE-LENGTH

- **Proves:** REQ-VALUES-TIME-PARSE, REQ-VALUES-TIME-PARSE-SHORT
- **Class:** boundary
- **Layer:** unit
- **Content:** `2023-11-14T23:13:20.123456789+01:00` (35 characters, the longest text) is parsed without an option, and `2023-11-14 22:13:20` (19 characters, the shortest text) with the short-form option. They read `time-a` + 123,456,789 ns and `time-a`. Catches a length check carried over from the written form of 30 characters, or a smallest length of 20 that refuses the short form without fraction and zone.
- **Out:** the shortest text without an option, `2023-11-14T22:13:20Z` (TEST-VALUES-TIME-PARSE-RFC3339)
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARSE-SHORT

- **Proves:** REQ-VALUES-TIME-PARSE-SHORT
- **Class:** happy
- **Layer:** unit
- **Content:** With the short-form option, `2023-11-14 22:13:20.000000000Z`, `2023-11-14T22:13:20.000000000`, `2023-11-14 22:13:20.000000000`, `2023-11-14 22:13:20.5`, and `2023-11-14T23:13:20+01:00` are parsed. All read `time-a`, except the fourth, `time-a` + 500,000,000 ns. Catches an option that drops the RFC 3339 forms or reads a missing zone as local time.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-SHORT-OFF

- **Proves:** REQ-VALUES-TIME-PARSE-SHORT
- **Class:** error
- **Layer:** unit
- **Content:** Without the option, `2023-11-14 22:13:20.000000000Z`, `2023-11-14T22:13:20.000000000`, and `2023-11-14 22:13:20.000000000` are parsed. Each is refused; a following parse of the same text with the option succeeds. Catches a short form read without the caller's request, or an option that sticks between calls.
- **State:** active · **Status:** ✅

### TEST-VALUES-ROUNDTRIP

- **Proves:** REQ-VALUES-ROUNDTRIP
- **Class:** happy
- **Layer:** unit
- **Content:** 10,000 random values of each type, seed 1, timestamps drawn from the whole time range before and after 1970, are formatted, in upper and lower case where the type has hex text and in all four timestamp forms, and parsed, with the short-form option for the timestamp forms that have a space or no zone. Every parsed value equals its source. Catches a text the parser does not accept.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-ANY-TEXT

- **Proves:** REQ-VALUES-PARSE-FAILURE
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** Every string of `random-text` is parsed as each of the six types. Each call returns a value or a refusal, and the program keeps running. Catches an abort, an index error, or an overflow on hostile text.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-FAILURE-TEXT

- **Proves:** REQ-VALUES-PARSE-FAILURE
- **Class:** error
- **Layer:** unit
- **Content:** For each row of the [failure texts](../../docs/reference/values.md#failure-texts), the text `x` is parsed through the form that gives a message. The message names the row's value type and the refused input. Catches a message that names the wrong type.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-QUOTE

- **Proves:** REQ-VALUES-PARSE-QUOTE
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** For each of the six types, the text `x`, the escape character U+001B, `[2J`, a line feed, and 100 characters `a` is parsed through the form that gives a message. The quote in the message is `x`, U+FFFD, `[2J`, U+FFFD, 26 characters `a`, and `…`: 32 characters of the input and the ellipsis; the message holds no control character. Catches a forged log line, a terminal control sequence, or a message that grows with the input.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-QUOTE-CUT

- **Proves:** REQ-VALUES-PARSE-QUOTE
- **Class:** boundary
- **Layer:** unit
- **Content:** Texts of exactly 32 and of 33 characters `a` are parsed as a MAC address through the form that gives a message. The first quote is the 32 characters without `…`; the second is 32 characters and `…`. Catches an off-by-one at the cut.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-QUOTE-WIDE

- **Proves:** REQ-VALUES-PARSE-QUOTE
- **Class:** boundary
- **Layer:** unit
- **Content:** The text of 31 characters `a`, the character U+1F600, and `b`, and the text of 32 characters `a` and U+1F600, are parsed as a MAC address through the form that gives a message. The first quote is 31 `a`, U+1F600, and `…`; the second is 32 `a` and `…`; neither ends in a part of a character. Catches a count in bytes or in 16-bit units that cuts a character in half or cuts too early.
- **State:** active · **Status:** ✅

### TEST-VALUES-PARSE-QUOTE-LAYOUT

- **Proves:** REQ-VALUES-PARSE-QUOTE
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** For each of the six types, the text `a`, U+2028, `b`, U+2029, `c`, U+202E, `d`, U+2066, and `e` is parsed through the form that gives a message. The quote is `a`, U+FFFD, `b`, U+FFFD, `c`, U+FFFD, `d`, U+FFFD, and `e`; no character of U+2028, U+2029, U+202A to U+202E, or U+2066 to U+2069 remains in the message. Catches a log line split by a separator or reordered by a direction override.
- **State:** active · **Status:** ✅

### TEST-VALUES-MAC-CLASS

- **Proves:** REQ-VALUES-MAC-CLASS
- **Class:** happy
- **Layer:** unit
- **Content:** Every MAC row of the [classification table](../../docs/reference/values.md#classification) is checked with `01:00:5E:00:00:01`, `FF:FF:FF:FF:FF:FF`, `02:00:00:00:00:01`, and `mac-a`. Each class answer matches the table. Catches the I/G and U/L bits swapped.
- **State:** active · **Status:** ✅

### TEST-VALUES-MAC-CLASS-OVERLAP

- **Proves:** REQ-VALUES-MAC-CLASS
- **Class:** boundary
- **Layer:** unit
- **Content:** `FF:FF:FF:FF:FF:FF`, `FF:FF:FF:FF:FF:FE`, and `FE:FF:FF:FF:FF:FF` are classified. The first is broadcast, group, and locally administered at once; the second is group and locally administered but not broadcast; the third is locally administered and individual and not broadcast. Catches classes that exclude each other, or a broadcast test that reads only some of the 48 bits or takes the group and local bits for it.
- **State:** active · **Status:** ✅

### TEST-VALUES-EUI64-CLASS

- **Proves:** REQ-VALUES-EUI64-CLASS
- **Class:** happy
- **Layer:** unit
- **Content:** The EUI-64 values `01:00:00:00:00:00:00:00`, `02:00:00:00:00:00:00:01`, `eui-a`, and `FF:FF:FF:FF:FF:FF:FF:FF` are classified. They read group; locally administered and individual; universal and individual; group and locally administered. Catches EUI-64 bits taken from the wrong byte.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV4-CLASS

- **Proves:** REQ-VALUES-IPV4-CLASS
- **Class:** happy
- **Layer:** unit
- **Content:** Every IPv4 row of the classification table is checked with one address inside its range: 10.1.2.3, 172.20.0.1, 192.168.1.10, 127.0.0.1, 224.0.0.1, 169.254.1.1, 255.255.255.255. Each class answer matches the table. Catches a missing range.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV4-CLASS-EDGES

- **Proves:** REQ-VALUES-IPV4-CLASS
- **Class:** boundary
- **Layer:** unit
- **Content:** For each prefix row of the classification table, the first and the last address of the range are in the class and the addresses just before and just after it are not: private 10.0.0.0, 10.255.255.255, 172.16.0.0, 172.31.255.255, 192.168.0.0, 192.168.255.255 and not 9.255.255.255, 11.0.0.0, 172.15.255.255, 172.32.0.0, 192.167.255.255, 192.169.0.0; loopback 127.0.0.0, 127.255.255.255 and not 126.255.255.255, 128.0.0.0; multicast 224.0.0.0, 239.255.255.255 and not 223.255.255.255, 240.0.0.0; link-local 169.254.0.0, 169.254.255.255 and not 169.253.255.255, 169.255.0.0. 192.168.1.255 and 255.255.255.254 are not broadcast. Catches a prefix length off by one in either direction.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-CLASS

- **Proves:** REQ-VALUES-IPV6-CLASS
- **Class:** happy
- **Layer:** unit
- **Content:** Every IPv6 row of the classification table is checked with `::1`, `ff02::1`, `fe80::1`, `fd00::1`, and `ipv6-mapped`. Each class answer matches the table. Catches a missing class.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-CLASS-EDGES

- **Proves:** REQ-VALUES-IPV6-CLASS
- **Class:** boundary
- **Layer:** unit
- **Content:** For each prefix row of the classification table, the first and the last address of the range are in the class and the addresses just before and just after it are not: multicast `ff00::` and `ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff` and not `feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff`; link-local `fe80::` and `febf:ffff:ffff:ffff:ffff:ffff:ffff:ffff` and not `fe7f:ffff:ffff:ffff:ffff:ffff:ffff:ffff` and `fec0::`; unique local `fc00::` and `fdff:ffff:ffff:ffff:ffff:ffff:ffff:ffff` and not `fbff:ffff:ffff:ffff:ffff:ffff:ffff:ffff` and `fe00::`; IPv4-mapped `::ffff:0:0` and `::ffff:ffff:ffff` and not `::fffe:ffff:ffff` and `::1:0:0:0`. `::`, `::2`, and `1::1` are not loopback. Catches a prefix length off by one in either direction, or a test that reads only one half of the address.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-GROUPS

- **Proves:** REQ-VALUES-IPV6-GROUPS
- **Class:** happy
- **Layer:** unit
- **Content:** The groups of `ipv6-doc` are read. They are 0x2001, 0x0DB8, 0, 0, 0, 0, 0, 1, in this order. Catches a group order by the low half first.
- **State:** active · **Status:** ✅

### TEST-VALUES-IPV6-GROUPS-EXTREMES

- **Proves:** REQ-VALUES-IPV6-GROUPS
- **Class:** boundary
- **Layer:** unit
- **Content:** The groups of `::` and of `ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff` are read. They are eight times 0 and eight times 0xFFFF. Catches a group taken from the wrong half or with a sign extension.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-RANGE

- **Proves:** REQ-VALUES-TIME-RANGE
- **Class:** happy
- **Layer:** unit
- **Content:** The timestamp of 0 ns is formatted. The text is `1970-01-01T00:00:00.000000000Z`. Catches a different epoch.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-RANGE-EDGES

- **Proves:** REQ-VALUES-TIME-RANGE
- **Class:** boundary
- **Layer:** unit
- **Content:** `time-min` and `time-max` are formatted. The texts are `1677-09-21T00:12:43.145224192Z` and `2262-04-11T23:47:16.854775807Z`. Catches an overflow in the calendar conversion at the edges.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-UNITS

- **Proves:** REQ-VALUES-TIME-UNITS
- **Class:** happy
- **Layer:** unit
- **Content:** Timestamps are created from 1,700,000,000 s, 1,700,000,000,000 ms, 1,700,000,000,000,000 µs, and 1,700,000,000,000,000,000 ns. All four equal `time-a`. Catches a wrong unit factor.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-UNITS-RANGE

- **Proves:** REQ-VALUES-TIME-UNITS
- **Class:** boundary
- **Layer:** unit
- **Content:** 9,223,372,036 s is accepted and 9,223,372,037 s refused; −9,223,372,036 s is accepted and −9,223,372,037 s refused; 9,223,372,036,854 ms and −9,223,372,036,854 ms are accepted and 9,223,372,036,855 ms and −9,223,372,036,855 ms refused; 9,223,372,036,854,775 µs and −9,223,372,036,854,775 µs are accepted and 9,223,372,036,854,776 µs and −9,223,372,036,854,776 µs refused. Catches a wrapped multiplication.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-UNITS-NANOS

- **Proves:** REQ-VALUES-TIME-UNITS
- **Class:** boundary
- **Layer:** unit
- **Content:** Timestamps are created from 1 s plus 1,500,000,000 ns, from 1 s plus −500,000,000 ns, and from 0 s plus 3,000,000,000 ns. The texts are `1970-01-01T00:00:02.500000000Z`, `1970-01-01T00:00:00.500000000Z`, and `1970-01-01T00:00:03.000000000Z`; 9,223,372,036 s plus 854,775,807 ns gives `time-max`, and 9,223,372,036 s plus 854,775,808 ns is refused; −9,223,372,036 s plus −854,775,808 ns gives `time-min`, and −9,223,372,036 s plus −854,775,809 ns is refused. Catches nanoseconds that are clamped, held in 32 bits, or that overflow unseen, a sum checked only by its product of seconds, and a sum checked only toward the later end.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARTS

- **Proves:** REQ-VALUES-TIME-PARTS
- **Class:** happy
- **Layer:** unit
- **Content:** The timestamp 1,500,000,999 ns is read in its units. It gives 1,500,000 µs, 1,500 ms, 1 s, and 500,000,999 ns within the second. Catches rounding instead of cutting.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-PARTS-NEGATIVE

- **Proves:** REQ-VALUES-TIME-PARTS
- **Class:** boundary
- **Layer:** unit
- **Content:** The timestamp −1,500,000,000 ns is read in its units. It gives −1 s and −500,000,000 ns within the second, −1,500 ms, and −1,500,000 µs. Catches a floor division where the requirement asks for a cut toward zero.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-FROM-CIVIL

- **Proves:** REQ-VALUES-TIME-FROM-CIVIL
- **Class:** happy
- **Layer:** unit
- **Content:** Timestamps are created from the fields 2023-11-14 22:13:20 with 0 and with 1 ns, and from 1969-12-31 23:59:59 with 999,999,999 ns. They are `time-a`, `time-a` plus 1 ns, and −1 ns. Catches an off-by-one day or a wrong epoch.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-CIVIL-REFUSED

- **Proves:** REQ-VALUES-TIME-FROM-CIVIL
- **Class:** error
- **Layer:** unit
- **Content:** The fields 2023-02-29, 2024-02-30, month 0, month 13, day 0, hour 24, minute 60, second 60, nanosecond 1,000,000,000, a negative nanosecond, the year 1600, 2262-04-11 23:47:16 with 854,775,808 ns, and 1677-09-21 00:12:43 with 145,224,191 ns are given. Each creation is refused, 2024-02-29 is accepted, and 2262-04-11 23:47:16 with 854,775,807 ns and 1677-09-21 00:12:43 with 145,224,192 ns give `time-max` and `time-min`. Catches a calendar check that ignores the leap year or a field range, or a range check by the year alone that wraps an instant of the years 1677 and 2262 outside the time range.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-TO-CIVIL

- **Proves:** REQ-VALUES-TIME-TO-CIVIL
- **Class:** happy
- **Layer:** unit
- **Content:** The fields of `time-a` are read. They are 2023, 11, 14, 22, 13, 20, 0, and Tuesday, and creating a timestamp from them gives `time-a` back. Catches a wrong weekday or month base.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-CIVIL-EDGES

- **Proves:** REQ-VALUES-TIME-TO-CIVIL
- **Class:** boundary
- **Layer:** unit
- **Content:** The fields of −1 ns, `time-min`, and `time-max` are read. They are 1969-12-31 23:59:59.999999999 Wednesday, 1677-09-21 00:12:43.145224192, and 2262-04-11 23:47:16.854775807. Catches negative fields before 1970 or an overflow at the range edges.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-NOW

- **Proves:** REQ-VALUES-TIME-NOW
- **Class:** happy
- **Layer:** unit
- **Content:** The current timestamp and the system clock are read one after the other. They differ by less than one second, and the timestamp lies after `time-a`. Catches local time instead of UTC or a wrong epoch.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-NOW-THREADS

- **Proves:** REQ-VALUES-TIME-NOW
- **Class:** concurrency
- **Layer:** unit
- **Content:** Eight threads, released together by a barrier, each read the current timestamp 1,000 times. Every reading lies within one second of the system clock read before and after the run, and no call fails. Catches a clock read that keeps shared state between calls.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-ARITH

- **Proves:** REQ-VALUES-TIME-ARITH
- **Class:** happy
- **Layer:** unit
- **Content:** 1.5 s is added to `time-a`, 1.5 s is subtracted from the sum, and the difference of the sum minus `time-a` is taken. The texts are `2023-11-14T22:13:21.500000000Z` and `2023-11-14T22:13:20.000000000Z`, and the difference is 1.5 s. Catches a sign error in subtraction.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-ARITH-NEGATIVE

- **Proves:** REQ-VALUES-TIME-ARITH
- **Class:** boundary
- **Layer:** unit
- **Content:** The difference of the timestamp of 1 s minus the timestamp of 5 s is taken, and of 5 s minus 1 s. The first is −4 s and the second 4 s. Catches an unsigned duration that clamps or wraps the negative difference.
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-ARITH-NANOS

- **Proves:** REQ-VALUES-TIME-ARITH
- **Class:** boundary
- **Layer:** unit
- **Content:** The differences `time-a` plus 150 ns minus `time-a`, `time-a` plus 1 ns minus `time-a`, and `time-a` minus `time-a` plus 150 ns are taken. They are exactly 150 ns, 1 ns, and −150 ns. Catches a duration cut to 100 ns or to microseconds, also a negative one rounded toward the earlier end (−200 ns or −1 µs).
- **State:** active · **Status:** ✅

### TEST-VALUES-TIME-ARITH-OVERFLOW

- **Proves:** REQ-VALUES-TIME-ARITH
- **Class:** boundary
- **Layer:** unit
- **Content:** 1 µs is added to `time-max`, 1 µs is subtracted from `time-min`, the largest duration (9,223,372,036,854,775,807 ns) is added to the timestamp 1 ns, and the durations of `time-max` minus the timestamp −1 ns and of `time-min` minus the timestamp 1 ns are asked. All five are refused and yield no result, while `time-max` minus the timestamp 0 gives the largest duration, `time-min` minus the timestamp 0 gives the smallest duration (−9,223,372,036,854,775,808 ns), and the smallest duration subtracted from the timestamp −1 ns gives `time-max`. Catches a result that wraps to the other end of the range, a duration range that stops at −9,223,372,036,854,775,807 ns, and a subtraction that negates the duration first.
- **State:** active · **Status:** ✅

### TEST-VALUES-SCENARIO-SHOW

- **Proves:** REQ-VALUES-FROM-BYTES, REQ-VALUES-TEXT-LENGTH, REQ-VALUES-FORMAT-BUFFER
- **Class:** happy
- **Layer:** integration
- **Content:** A frame of 14 bytes holds `mac-a` as destination and source. The two addresses are created from their offsets and formatted, one after the other, into one buffer sized by the stated maximum. The output is two lines `00:1A:2B:3C:4D:5E`. Catches a buffer that keeps text of the previous value.
- **State:** active · **Status:** ✅

### TEST-VALUES-SCENARIO-CHECK-TEXT

- **Proves:** REQ-VALUES-IPV4-PARSE, REQ-VALUES-PARSE-FAILURE, REQ-VALUES-IPV4-CLASS
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** A list of setting texts `192.168.1.10`, `10.0.0.300`, and `127.0.0.1` is checked. The first is accepted and private, the second is refused and the check goes on, the third is accepted and loopback. Catches a refusal that stops the remaining checks.
- **State:** active · **Status:** ✅

### TEST-VALUES-SCENARIO-WRITE-FRAME

- **Proves:** REQ-VALUES-TO-BYTES
- **Class:** happy
- **Layer:** integration
- **Content:** A 20-byte IPv4 header buffer gets `ipv4-a` as source address at offset 12 and 10.0.0.1 at offset 16. Bytes 12 to 19 are C0 A8 01 0A 0A 00 00 01 and the other bytes are unchanged. Catches a write at the wrong offset or length.
- **State:** active · **Status:** ✅

### TEST-VALUES-SCENARIO-GROUP-SORT

- **Proves:** REQ-VALUES-EQUALITY, REQ-VALUES-ORDER
- **Class:** collection
- **Layer:** integration
- **Content:** Packets with the source addresses 10.0.0.2, 10.0.0.10, 10.0.0.2 are counted per address and listed in order; then the same with an empty and a one-packet list. The lists are 10.0.0.2 ×2, 10.0.0.10 ×1; empty; one entry. Catches a count that splits equal values.
- **State:** active · **Status:** ✅

### TEST-VALUES-SCENARIO-TIME

- **Proves:** REQ-VALUES-TIME-UNITS, REQ-VALUES-TIME-TEXT, REQ-VALUES-TIME-ARITH
- **Class:** happy
- **Layer:** integration
- **Content:** Two frame times are given as seconds plus microseconds, 1,700,000,000 s + 250 µs and 1,700,000,000 s + 1,250 µs. Both are converted and written as text, and the gap of the second minus the first is taken. The texts end in `.000250000Z` and `.001250000Z`, and the gap is 1 ms. Catches a unit mix-up between microseconds and nanoseconds.
- **State:** active · **Status:** ✅

### TEST-VALUES-SCENARIO-EXPORT-LOWER

- **Proves:** REQ-VALUES-HEX-CASE, REQ-VALUES-TEXT-BYTES
- **Class:** happy
- **Layer:** integration
- **Content:** An output row is built in one byte buffer from `mac-a`, `ipv6-doc`, and `uuid-a` in lower case, separated by commas. The row is `00:1a:2b:3c:4d:5e,2001:db8::1,01020304-0506-0708-090a-0b0c0d0e0f10`. Catches a value that writes upper case despite the call.
- **State:** active · **Status:** ✅
