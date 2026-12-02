// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Prints what values-core offers: bytes and integer form of every fixture, the IPv4 fixtures in order, the calendar
//! fields of two frame times, and the duration between them. Run: `cargo run --release --example values-core`.
//!
//! The fixture bytes copy the fixture catalog `docs/reference/fixtures.md` (mac-a, eui-a, ipv4-a, ipv6-doc, uuid-a,
//! time-a). This example exercises only the binary, integer, order, and calendar APIs (see `values-text` for text
//! formatting), so it prints raw bytes and dotted octets directly from `to_bytes`.
//!
//! Sync: `docs/agents.md` § Worked calls quotes the first output lines; a changed line changes the quote.

mod common;

use std::io::{self, Write};

use network_inspector_values::{Eui64, Ipv4Address, Ipv6Address, MacAddress, Timestamp, Uuid};

/// Seconds of both frame times since 1970-01-01T00:00:00Z: 2023-11-14T22:13:20Z, a Tuesday.
const FRAME_SECS: i64 = 1_700_000_000;

/// Nanoseconds in one microsecond, to build the frame times from their microsecond offsets.
const NANOS_PER_MICRO: i64 = 1_000;

/// Writes every capability of values-core to stdout, one fact per line.
///
/// # Errors
/// An [`io::Error`] when stdout cannot be written; a value error of the crate when a fixture is refused, which the
/// fixed inputs here never cause.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    common::set_console_utf8();
    let mut out = io::stdout().lock();

    // One line per fixture: name, bytes in hex pairs, integer in hex. The addresses come from their bytes (the form a
    // capture holds), the timestamp from its seconds; its integer is the signed count of nanoseconds, in decimal.
    let mac = MacAddress::from_bytes(&[0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E])?;
    write_name_and_bytes(&mut out, "mac-a", &mac.to_bytes())?;
    writeln!(out, "  0x{:012X}", mac.to_u64())?;
    let eui = Eui64::from_bytes(&[0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77])?;
    write_name_and_bytes(&mut out, "eui-a", &eui.to_bytes())?;
    writeln!(out, "  0x{:016X}", eui.to_u64())?;
    let ipv4 = Ipv4Address::from_bytes(&[0xC0, 0xA8, 0x01, 0x0A])?;
    write_name_and_bytes(&mut out, "ipv4-a", &ipv4.to_bytes())?;
    writeln!(out, "  0x{:08X}", ipv4.to_u32())?;
    let ipv6 = Ipv6Address::from_bytes(&[0x20, 0x01, 0x0D, 0xB8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x01])?;
    write_name_and_bytes(&mut out, "ipv6-doc", &ipv6.to_bytes())?;
    writeln!(out, "  0x{:032X}", ipv6.to_u128())?;
    let uuid = Uuid::from_bytes(&[
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10,
    ])?;
    write_name_and_bytes(&mut out, "uuid-a", &uuid.to_bytes())?;
    writeln!(out, "  0x{:032X}", uuid.to_u128())?;
    let time = Timestamp::from_secs(FRAME_SECS)?;
    write_name_and_bytes(&mut out, "time-a", &time.to_bytes())?;
    writeln!(out, "  {}", time.as_nanos())?;

    // IPv4 fixtures sorted: the order is that of the network byte form, so 9.255.255.255 comes before 10.0.0.2, and
    // 10.0.0.2 before 10.0.0.10 (numeric, not text order). Each prints as dotted octets built from `to_bytes`.
    let mut addresses = [
        Ipv4Address::from_array([10, 0, 0, 10]),
        Ipv4Address::from_array([9, 255, 255, 255]),
        Ipv4Address::from_array([10, 0, 0, 2]),
    ];
    addresses.sort();
    for address in addresses {
        let [a, b, c, d] = address.to_bytes();
        writeln!(out, "sorted   {a}.{b}.{c}.{d}")?;
    }

    // Frame times 1,700,000,000 s + 250 µs and + 1,250 µs: calendar fields and weekday, then the gap in ns, which is
    // the later frame minus the earlier one.
    let first = Timestamp::from_secs_nanos(FRAME_SECS, 250 * NANOS_PER_MICRO)?;
    let second = Timestamp::from_secs_nanos(FRAME_SECS, 1_250 * NANOS_PER_MICRO)?;
    write_frame(&mut out, "frame-1", first)?;
    write_frame(&mut out, "frame-2", second)?;
    let gap = second.checked_nanos_since(first)?;
    writeln!(out, "gap {gap} ns")?;

    Ok(())
}

/// Writes the start of one fixture line: `name` padded to 8 columns, then the `bytes` as upper-case hex pairs, each
/// after one space, for example `mac-a    00 1A 2B 3C 4D 5E`. The caller ends the line with the integer form.
///
/// # Errors
/// An [`io::Error`] when `out` cannot be written.
fn write_name_and_bytes(out: &mut impl Write, name: &str, bytes: &[u8]) -> io::Result<()> {
    write!(out, "{name:<8}")?;
    for byte in bytes {
        write!(out, " {byte:02X}")?;
    }
    Ok(())
}

/// Writes one frame line: `name`, the UTC calendar fields of `time` from year to nanosecond, and its weekday, for
/// example `frame-1 year 2023 month 11 day 14 hour 22 minute 13 second 20 nanosecond 250000 weekday Tuesday`.
///
/// # Errors
/// An [`io::Error`] when `out` cannot be written.
fn write_frame(out: &mut impl Write, name: &str, time: Timestamp) -> io::Result<()> {
    let fields = time.to_civil();
    writeln!(
        out,
        "{name} year {} month {} day {} hour {} minute {} second {} nanosecond {} weekday {:?}",
        fields.year,
        fields.month,
        fields.day,
        fields.hour,
        fields.minute,
        fields.second,
        fields.nanosecond,
        fields.weekday(),
    )
}
