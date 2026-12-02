<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Agent guide — network-inspector-values

The crate [`network-inspector-values`](../crates/values/) is a Rust library: an agent calls it from Rust code. It has no
network access, no authentication, no files, and no shared state; every call converts one value and returns.

## What an agent can do

- **Create** a `MacAddress`, `Eui64`, `Ipv4Address`, `Ipv6Address`, or `Uuid` from bytes in network order
  (`from_bytes`, `from_array`) or from an integer (`from_u32`, `from_u64`, `from_u128`; `MacAddress::try_from_u64`), and
  a `Timestamp` from nanoseconds, microseconds, milliseconds, or seconds since 1970-01-01T00:00:00Z (`from_nanos` …
  `from_secs_nanos`) or from calendar fields (`from_civil`).
- **Write** the bytes: `to_bytes` returns an array; `write_bytes` copies into a buffer's front and returns the count.
- **Write text** of all six types: `format_into` writes into a caller buffer and returns the text as `&str` (the same
  bytes are the ASCII form); `MAX_TEXT_LEN` sizes the buffer, `text_len` gives the exact length. The hex types take
  `HexCase` (upper by default), `Ipv4Address` no option, `Timestamp` `TimeTextOptions` (a space for `T`, no `Z`).
  `{}` writes the default text, `{:x}` / `{:X}` the hex case; width, fill, and alignment pad, while precision, `+`,
  `-`, `#`, and `0` are refused with `fmt::Error`.
- **Parse text** of all six types: `"…".parse()` ignores space, tab, CR, and LF around the text and reads hex digits,
  `T`, and `Z` in either case ([rules](reference/values.md#parse-rules)). `Timestamp` reads RFC 3339; with
  `Timestamp::parse_with(text, TimeParseOptions::SHORT_FORMS)` also a space for `T` and a missing zone as UTC.
- **Classify** by the [table](reference/values.md#classification), each a `const fn` mask compare: `MacAddress` and
  `Eui64` `is_group`, `is_individual`, `is_locally_administered`, `is_universal` (MAC also `is_broadcast`);
  `Ipv4Address` `is_private`, `is_loopback`, `is_multicast`, `is_link_local`, `is_broadcast`; `Ipv6Address`
  `is_loopback`, `is_multicast`, `is_link_local`, `is_unique_local`, `is_ipv4_mapped`, and `groups` (eight `u16`).
- **Compare and sort**: equality, order, and hash follow the network byte form; `ZERO`, `is_zero`: the empty value.
- **Compute with time**: `checked_add_nanos`, `checked_sub_nanos`, `checked_nanos_since`; the parts `as_secs` …
  `subsec_nanos`; the UTC calendar fields `to_civil` with `CivilTime::weekday`; `Timestamp::now` with the `std` feature
  on targets with a clock.

## Errors

Every call that can fail returns a `Result`; nothing panics. `RangeError`, `CivilField`, and `ValueKind` are
`#[non_exhaustive]`: a `match` needs a `_` arm.

| Error | Means | What to do |
|-------|-------|------------|
| `LengthError` | Input or buffer shorter than the value; nothing read or written. `needed()`, `available()` give both lengths | Pass at least `needed()` bytes |
| `RangeError::IntegerTooWide { bits }` | The integer has a bit set above `bits` (48 for a MAC address) | Pass an integer below 2^`bits` |
| `RangeError::TimeOutOfRange` | The instant lies outside 1677-09-21T00:12:43.145224192Z to 2262-04-11T23:47:16.854775807Z | Stay inside the `i64` nanosecond range |
| `RangeError::DurationOutOfRange` | A difference of two timestamps exceeds the `i64` nanosecond range | Compare timestamps closer together |
| `RangeError::CivilField(field)` | `from_civil` refused the first out-of-range field; `CivilField` is `Year` … `Nanosecond` | Fix that field |
| `ParseError` | The text is no valid value of `kind()`, a `ValueKind`. Message: `input '{quote}' is not a valid {name}`; the quote holds at most 32 characters, a control or direction character as U+FFFD, and `…` when cut | Fix the text by the [rules](reference/values.md#parse-rules) |

## How to call

Add the crate as a path dependency ([README § Quickstart](../README.md#quickstart)); the API reference is
`cargo doc --workspace --no-deps`. At the workspace root, `cargo run --release --example values-core` prints the byte, integer,
order, and time capabilities, `--example values-text` every text form, `--example values-parse` answers stdin
lines `<kind> <text>` (`mac`, `eui64`, `ipv4`, `ipv6`, `uuid`, `time`, `time-short`), and
`--example values-classify -- <address>...` prints the type and classes of each argument; `--target wasm32-wasip1`
runs each under `wasmtime`.

## Worked calls

<!-- Sync: crates/values/examples/values-core.rs, values-text.rs, values-parse.rs, values-classify.rs, and
crates/values/tests/agents_calls.rs — call 1 quotes example outputs and the test verifies all three calls. -->

1. `cargo run --release --example values-core` begins with `mac-a    00 1A 2B 3C 4D 5E  0x001A2B3C4D5E` and ends
   with `gap 1000000 ns`; `--example values-text` begins with `mac-a            00:1A:2B:3C:4D:5E  00:1a:2b:3c:4d:5e`.
   Parsing:

   ```sh
   printf 'ipv4 192.168.1.10\nipv4 192.168.001.010\nmac 00-1A\ntime-short 2023-11-14 22:13:20\nfoo x\n' |
     cargo run -q --release --example values-parse
   ```

   ```text
   ok 192.168.1.10
   refused: input '192.168.001.010' is not a valid IPv4 address
   refused: input '00-1A' is not a valid MAC address
   ok 2023-11-14T22:13:20.000000000Z
   unknown kind
   ```

   Classifying: `--example values-classify -- FF:FF:FF:FF:FF:FF nonsense` prints
   `FF:FF:FF:FF:FF:FF  MAC address  broadcast group locally-administered` and
   `nonsense  refused: not a MAC, EUI-64, IPv4, or IPv6 address`.

2. Write an IPv4 source address into a header (in a function returning `Result<(), Box<dyn std::error::Error>>`):

   ```rust
   use network_inspector_values::Ipv4Address;

   let source = Ipv4Address::from_bytes(&[0xC0, 0xA8, 0x01, 0x0A])?; // 192.168.1.10
   let mut header = [0u8; 20];
   let written = source.write_bytes(&mut header[12..])?;           // Ok(4): bytes 12..16 are C0 A8 01 0A
   let refused = source.write_bytes(&mut header[18..]);            // Err: 4 bytes needed, 2 given
   ```

3. Calendar fields and a gap:

   ```rust
   use network_inspector_values::Timestamp;

   let t = Timestamp::from_secs(1_700_000_000)?;
   let fields = t.to_civil();               // 2023-11-14 22:13:20, nanosecond 0; fields.weekday() is Tuesday
   let later = t.checked_add_nanos(1_000_000)?;
   let gap = later.checked_nanos_since(t)?; // 1000000
   ```
