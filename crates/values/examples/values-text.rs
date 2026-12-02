// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Prints what values-text offers: the text of every fixture and of the default value of every type, in upper and lower
//! case where the type has hex text, the four timestamp text forms of `time-a`, and one line through the standard
//! formatting. Run: `cargo run --release --example values-text`.
//!
//! Every text except the last line is written by `format_into` into one reused stack buffer, without an intermediate
//! string, the way an exporter writes millions of values. The fixture bytes copy the fixture catalog
//! `docs/reference/fixtures.md` (mac-a, eui-a, ipv4-a, ipv6-doc, uuid-a, time-a).
//!
//! Sync: `docs/agents.md` § Worked calls and `README.md` § Quickstart quote output lines; a changed line changes the
//! quotes.

mod common;
#[path = "common/size.rs"]
mod size;

use size::max;
use std::error::Error;
use std::io::{self, Write};

use network_inspector_values::{
    Eui64, HexCase, Ipv4Address, Ipv6Address, LengthError, MacAddress, TimeTextOptions, Timestamp, Uuid,
};

/// Seconds of fixture `time-a` since 1970-01-01T00:00:00Z: 2023-11-14T22:13:20Z.
const TIME_A_SECS: i64 = 1_700_000_000;

/// The buffer length that holds the text of every type: the longest of the six `MAX_TEXT_LEN`, which is IPv6 (39).
const BUFFER_LEN: usize = max(
    max(
        max(MacAddress::MAX_TEXT_LEN, Eui64::MAX_TEXT_LEN),
        max(Ipv4Address::MAX_TEXT_LEN, Ipv6Address::MAX_TEXT_LEN),
    ),
    max(Uuid::MAX_TEXT_LEN, Timestamp::MAX_TEXT_LEN),
);

/// The `format_into` of a hex type taken as a function: the value, the caller buffer, and the letter case in; the text
/// in the front of the buffer out, or a [`LengthError`] for a buffer shorter than the text.
type HexFormat<V> = fn(V, &mut [u8], HexCase) -> Result<&str, LengthError>;

/// Writes the text of every value of values-text to stdout, one value per line.
///
/// # Errors
/// An [`io::Error`] when stdout cannot be written; a value error of the crate when a fixture is refused or the buffer
/// is too short, which the fixed inputs and [`BUFFER_LEN`] here never cause.
fn main() -> Result<(), Box<dyn Error>> {
    common::set_console_utf8();
    let mut out = io::stdout().lock();
    let mut buffer = [0u8; BUFFER_LEN];

    // Fixtures: name, then the text in upper case and, for the hex types, in lower case.
    let mac = MacAddress::from_array([0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E]);
    let eui = Eui64::from_array([0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77]);
    let ipv4 = Ipv4Address::from_array([0xC0, 0xA8, 0x01, 0x0A]);
    let ipv6 = Ipv6Address::from_array([0x20, 0x01, 0x0D, 0xB8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x01]);
    let uuid = Uuid::from_array([
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10,
    ]);
    let time = Timestamp::from_secs(TIME_A_SECS)?;
    let names = ["mac-a", "eui-a", "ipv4-a", "ipv6-doc", "uuid-a", "time-a"];
    write_values(&mut out, &mut buffer, names, (mac, eui, ipv4, ipv6, uuid, time))?;

    // Default values: the zero of every type; IPv6 compresses all eight zero groups to `::`.
    let defaults = (
        MacAddress::default(),
        Eui64::default(),
        Ipv4Address::default(),
        Ipv6Address::default(),
        Uuid::default(),
        Timestamp::default(),
    );
    let names = [
        "mac-default",
        "eui-default",
        "ipv4-default",
        "ipv6-default",
        "uuid-default",
        "time-default",
    ];
    write_values(&mut out, &mut buffer, names, defaults)?;

    // The four timestamp text forms of time-a: `T` or a space between date and time, with or without the zone mark.
    let forms = [
        ("time-a T Z", TimeTextOptions::new()),
        ("time-a space Z", TimeTextOptions::new().space_separator()),
        ("time-a T", TimeTextOptions::new().no_zone_mark()),
        ("time-a space", TimeTextOptions::new().space_separator().no_zone_mark()),
    ];
    for (name, options) in forms {
        let text = time.format_into(&mut buffer, options)?;
        writeln!(out, "{name:<16} {text}")?;
    }

    // The standard formatting: `{:x}` writes lower-case hex, `{}` the default text of every type.
    writeln!(out, "{:<16} {mac:x} {ipv4} {time}", "{:x} {} {}")?;

    Ok(())
}

/// Writes one line per type for `values`: its name from `names` (same order) padded to 16 columns, then the text from
/// `format_into` into `buffer`; for the hex types the upper-case text, two spaces, and the lower-case text. For example
/// `mac-a            00:1A:2B:3C:4D:5E  00:1a:2b:3c:4d:5e`.
///
/// # Errors
/// An [`io::Error`] when `out` cannot be written; a [`LengthError`] when `buffer` is shorter than a text.
fn write_values(
    out: &mut impl Write,
    buffer: &mut [u8],
    names: [&str; 6],
    values: (MacAddress, Eui64, Ipv4Address, Ipv6Address, Uuid, Timestamp),
) -> Result<(), Box<dyn Error>> {
    let [mac_name, eui_name, ipv4_name, ipv6_name, uuid_name, time_name] = names;
    let (mac, eui, ipv4, ipv6, uuid, time) = values;
    write_hex(out, buffer, mac_name, mac, MacAddress::format_into)?;
    write_hex(out, buffer, eui_name, eui, Eui64::format_into)?;
    let ipv4_text = ipv4.format_into(buffer)?;
    writeln!(out, "{ipv4_name:<16} {ipv4_text}")?;
    write_hex(out, buffer, ipv6_name, ipv6, Ipv6Address::format_into)?;
    write_hex(out, buffer, uuid_name, uuid, Uuid::format_into)?;
    let time_text = time.format_into(buffer, TimeTextOptions::new())?;
    writeln!(out, "{time_name:<16} {time_text}")?;
    Ok(())
}

/// Writes one hex line: `name` padded to 16 columns, the text of `value` in upper case, two spaces, and the text in
/// lower case, each written by `format_into` into `buffer`.
///
/// # Errors
/// An [`io::Error`] when `out` cannot be written; a [`LengthError`] when `buffer` is shorter than the text.
fn write_hex<V: Copy>(
    out: &mut impl Write,
    buffer: &mut [u8],
    name: &str,
    value: V,
    format_into: HexFormat<V>,
) -> Result<(), Box<dyn Error>> {
    let upper = format_into(value, buffer, HexCase::Upper)?;
    write!(out, "{name:<16} {upper}")?;
    let lower = format_into(value, buffer, HexCase::Lower)?;
    writeln!(out, "  {lower}")?;
    Ok(())
}
