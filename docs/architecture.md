<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Architecture — NetworkInspector libraries in Rust

## Overview

The workspace builds the NetworkInspector product as Rust libraries that a consumer takes one by one; each library runs
on 64-bit and 32-bit targets and as WebAssembly. The workspace root is [`Cargo.toml`](../Cargo.toml) with every crate
under [`crates/`](../crates/) ([layout decision](decisions/workspace-layout.md)).

| Component | Folder · entry | Responsibility | May depend on |
|-----------|----------------|----------------|---------------|
| [Values](#values) | [`crates/values/`](../crates/values/) · `network_inspector_values` | The six value types: binary, integer, and text forms, parsing, classification, time arithmetic, calendar fields | — (`core` only; `std` behind the feature) |

A dependency not listed in **May depend on** is a defect or needs a decision record.

No component diagram: the Overview has one row.

## Values

Holds the value types of network identifiers and time: MAC address, EUI-64, IPv4 and IPv6 address, UUID, and timestamp
([concepts § Values](concepts.md#values), [reference](reference/values.md)). Every conversion takes the input as untrusted and
answers with a value or a typed refusal.

Key types:

- `MacAddress` — a 48-bit IEEE 802 MAC address in a `u64` whose bits 48–63 stay zero; 6 bytes.
- `Eui64` — a 64-bit IEEE extended unique identifier in a `u64`; 8 bytes.
- `Ipv4Address` — an IPv4 address in a `u32`; 4 bytes.
- `Ipv6Address` — an IPv6 address in a `u128`; 16 bytes.
- `Uuid` — a UUID (RFC 9562) in a `u128`; 16 bytes.
- `Timestamp` — an instant in UTC as a signed `i64` count of nanoseconds since 1970-01-01T00:00:00Z; 8 bytes. Durations
  are plain `i64` nanoseconds.
- `CivilTime` — the UTC calendar fields of an instant (year to nanosecond), converted to and from a `Timestamp` on
  request by the crate's own day-count algorithms in [`civil.rs`](../crates/values/src/civil.rs).
- `Weekday` — the day of the week of a `CivilTime`, Monday first.
- `HexCase` — the letter case of the hex digits, upper by default; the only text option of `MacAddress`, `Eui64`,
  `Ipv6Address`, and `Uuid`, passed to each `format_into` call and picked by `{:x}` and `{:X}`. `Ipv4Address` writes
  dotted decimal and takes no text option.
- `TimeTextOptions` — the two switches of the `Timestamp` text, both off by default: a space instead of `T`, and no
  closing `Z`; passed to each `Timestamp::format_into` and `text_len` call, written by
  [`time_text.rs`](../crates/values/src/time_text.rs). `{}` writes the default text.
- `LengthError` — a byte sequence or caller buffer is shorter than the value needs; carries both lengths.
- `RangeError` — an integer, instant, duration, or calendar field lies outside the range of its value type.
- `CivilField` — names the calendar field a `RangeError` refuses.
- `ParseError` — a text is no valid value of its type; returned by the `FromStr` of all six types and by
  `Timestamp::parse_with`. Names the type by `ValueKind` and keeps a cleaned quote of the input (crate-private
  `Quote`); `Display` writes `input '{quote}' is not a valid {name}`. The shared parse steps (`trim_bytes`,
  `hex_digit`, `hex_pair`) live in [`parse.rs`](../crates/values/src/parse.rs), each address grammar in a private
  `parse_ascii` of its type, the timestamp grammar in [`time_parse.rs`](../crates/values/src/time_parse.rs).
- `ValueKind` — names the value type of a `ParseError`.
- `TimeParseOptions` — the reading options of the `Timestamp` text: `RFC3339` (the default, and what `FromStr`
  reads) or `SHORT_FORMS` (also a space for `T` and a missing zone as UTC); passed to each `Timestamp::parse_with`
  call, nothing remembers them.

**Flow:** none — each call converts one value in place and crosses no component.

**Invariants:**

- One integer per value: each value type holds exactly one integer of its width, and equality, order, and hash are those
  of the integer ([reference § Integer forms](reference/values.md#integer-forms)).
- A MAC address keeps bits 48–63 of its integer zero; an integer with any of them set is refused with
  `RangeError::IntegerTooWide`, never cut.
- Time never wraps: a creation, sum, or difference outside the time range or the `i64` duration range is refused with
  `RangeError`. The parts of a timestamp are cut toward zero, so before 1970 they are zero or negative; the calendar
  fields of `Timestamp::to_civil` are never negative, also before 1970.
- Every text is ASCII: each writer writes ASCII directly into the caller buffer from fixed characters, a hex digit
  table, and a two-digit decimal table, so a text is valid UTF-8 with one byte per character and serves as `&str` and
  as byte form alike. `format_into` checks the caller buffer length before writing and leaves a short one unchanged.
  The standard formatting refuses precision, `+`, `-`, `#`, and `0` before formatting or writing; width, fill, and
  alignment only pad. Enforced in [`crates/values/src/text.rs`](../crates/values/src/text.rs) and
  [`hex.rs`](../crates/values/src/hex.rs).
- One timestamp text length: every number of the timestamp text has a fixed count of digits (a four-digit year,
  nine fraction digits), so `Timestamp::text_len` is 30, or 29 without the zone mark, for every instant. Enforced in
  [`crates/values/src/time_text.rs`](../crates/values/src/time_text.rs).
- One IPv6 layout per call: `text_len` and `format_into` of `Ipv6Address` each build one `Ipv6Layout` (the eight
  groups of `Ipv6Address::groups`, the one split of an address into groups, and the longest run of two or more zero
  groups, the first on a tie) and walk its pieces, so the length asked up front always equals the count written.
  Enforced in [`crates/values/src/ipv6.rs`](../crates/values/src/ipv6.rs).
- Classification is a mask compare: each class test (`is_group`, `is_private`, `is_link_local`, …) is a `const fn`
  that masks the integer form and compares it with a named prefix constant, one pair per row of
  [reference § Classification](reference/values.md#classification) with its RFC or IEEE source. It never reads text,
  costs a few instructions, and evaluates in a `const`. The classes are independent tests: the broadcast MAC address is
  also a group address and locally administered. Enforced in the `Classification` regions of
  [`mac.rs`](../crates/values/src/mac.rs), [`eui64.rs`](../crates/values/src/eui64.rs),
  [`ipv4.rs`](../crates/values/src/ipv4.rs), and [`ipv6.rs`](../crates/values/src/ipv6.rs).
- A quote is bounded and clean: the quote of a `ParseError` holds at most 32 characters (Unicode scalar values, never
  split) of the untrimmed input and no control character (category Cc), no U+2028 or U+2029, and no bidirectional
  formatting character (U+202A–U+202E, U+2066–U+2069): each becomes U+FFFD, and a longer input ends the quote with `…`.
  Each character is stored in three bytes, so `ParseError` stays below 128 bytes (`clippy::result_large_err`).
  Enforced in [`crates/values/src/error.rs`](../crates/values/src/error.rs).
- Parse is linear: each parser removes only space, tab, carriage return, and line feed around the text directly on
  UTF-8 bytes, checks the length of the rest against its type's text lengths before reading a character, and then walks
  at most that many ASCII bytes; the work is linear in the input (the trim) and constant after it. MAC address, EUI-64,
  and UUID match fixed-size byte arrays directly with the hex lookup table. Enforced in
  [`crates/values/src/parse.rs`](../crates/values/src/parse.rs) and the `parse_ascii` of each type.
- Instant before offset: the timestamp parser checks the calendar fields (month to nanosecond; the four-digit year is
  free), counts the instant of the fields in `i128` as if they were UTC, subtracts the offset, and only then checks
  the time range; so `2262-04-12T00:30:00+01:00` is read, `2262-04-12T00:47:17+01:00` is refused, and no count
  wraps. `Timestamp::from_civil` shares the field check and the count and keeps its order: year, fields, range.
  Enforced in [`crates/values/src/time_parse.rs`](../crates/values/src/time_parse.rs) and
  [`civil.rs`](../crates/values/src/civil.rs) (`check_fields`, `local_nanos`).
- Nothing panics and nothing allocates: the crate is `#![no_std]` without `alloc` and `#![forbid(unsafe_code)]`; the
  workspace lints deny `unwrap`, `expect`, and `panic!` in library code. Enforced in
  [`crates/values/src/lib.rs`](../crates/values/src/lib.rs) and [`Cargo.toml`](../Cargo.toml).

**Easy to miss:** the `std` feature and the target condition of reading the clock (`feature = "std"` and not
`wasm32-unknown-unknown`) are stated in three places that the compiler does not compare: the `cfg` at the code,
[README § Usage](../README.md#usage), and the [no-std decision](decisions/no-std-core.md). Change all three together.
The fixture bytes and texts of the tests (`crates/values/tests/common/fixtures.rs` and the code tests in `src/`) copy
the [fixture catalog](reference/fixtures.md), and the texts of `time-min` and `time-max` copy
[reference § Time range](reference/values.md#time-range); a changed fixture changes every copy. The six refusal texts
of [reference § Failure texts](reference/values.md#failure-texts) are asserted word for word in
`crates/values/tests/parse_all.rs`; a changed text changes both. The class prefix constants copy the rows of
[reference § Classification](reference/values.md#classification), and `crates/values/tests/classify.rs` checks each
row at its edges; a changed row changes the constant and the test. The output of the
example programs is quoted in [agents](agents.md) § Worked calls and in [README § Quickstart](../README.md#quickstart);
a changed example changes both.

## Cross-cutting

| Concern | Approach | Enforced in |
|---------|----------|-------------|
| Errors | Expected failures return `Result` with `LengthError` or `RangeError`; a refused text returns `ParseError`. Errors are `Copy`, without heap memory, with lower-case `Display` texts | [`error.rs`](../crates/values/src/error.rs) |
| Configuration and limits | None: no bound on input is configurable; every length is the fixed size of a binary or text form (`FACT`), or the 32-character refusal quote display rule (`PRESENT`) | — |
| Security boundaries | Every byte, integer, and text input is untrusted: its length and range are checked before a value exists; no `unsafe` in libraries | [`Cargo.toml`](../Cargo.toml) lints, `#![forbid(unsafe_code)]` |
| Concurrency | Values are `Copy` and immutable; no shared state, so no synchronization | — |
| Performance | No allocation on any path; byte and integer conversions take constant time | `#![no_std]` without `alloc` |
| Platforms | Tests on Windows x64, Windows 32-bit x86, Linux x64, macOS ARM64 (CI), and WebAssembly (WASI); Windows ARM64, 32-bit ARM, a microcontroller, browser WebAssembly, and macOS x64 build only | [target matrix](decisions/target-matrix.md), [`.cargo/config.toml`](../.cargo/config.toml), [`ci.yml`](../.github/workflows/ci.yml) |
