// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Classifies each command-line argument as an address and prints one line per argument: the text form, the type, and
//! the classes that hold, or the refusal. Run:
//! `cargo run -q --release --example values-classify -- fe80::1 192.168.1.10 FF:FF:FF:FF:FF:FF`.
//!
//! Each argument is tried as a MAC address, an EUI-64, an IPv4 address, and an IPv6 address, in this order; the first
//! type that reads it wins, so `00:11:22:33:44:55:66:77` is an EUI-64, although it is also an IPv6 text. The classes
//! are those of the table `docs/reference/values.md` § Classification, in its order, with a hyphen for a space
//! (`locally-administered`); `none` when no class holds. Without an argument the program prints one usage line.
//!
//! Sync: `docs/agents.md` § Worked calls and `README.md` § Quickstart quote output lines; a changed line changes the
//! quotes.

mod common;
#[path = "common/size.rs"]
mod size;

use size::max;
use std::error::Error;
use std::io::{self, Write};

use network_inspector_values::{Eui64, HexCase, Ipv4Address, Ipv6Address, LengthError, MacAddress, ValueKind};

/// The buffer length that holds the text of every address type: the longest of the four `MAX_TEXT_LEN`, which is
/// IPv6 (39).
const BUFFER_LEN: usize = max(
    max(MacAddress::MAX_TEXT_LEN, Eui64::MAX_TEXT_LEN),
    max(Ipv4Address::MAX_TEXT_LEN, Ipv6Address::MAX_TEXT_LEN),
);

/// The line printed when no argument is given.
const USAGE: &str = "usage: values-classify <address>... (MAC address, EUI-64, IPv4 or IPv6 address)";

// region: Addresses

/// One parsed address of any of the four address types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Address {
    /// A MAC address.
    Mac(MacAddress),
    /// An EUI-64.
    Eui64(Eui64),
    /// An IPv4 address.
    Ipv4(Ipv4Address),
    /// An IPv6 address.
    Ipv6(Ipv6Address),
}

impl Address {
    /// Reads `text` as a MAC address, an EUI-64, an IPv4 address, or an IPv6 address, the first type that accepts it;
    /// `None` when none does.
    fn parse(text: &str) -> Option<Self> {
        if let Ok(value) = text.parse() {
            return Some(Self::Mac(value));
        }
        if let Ok(value) = text.parse() {
            return Some(Self::Eui64(value));
        }
        if let Ok(value) = text.parse() {
            return Some(Self::Ipv4(value));
        }
        text.parse().ok().map(Self::Ipv6)
    }

    /// Returns the value type of the address; its [`ValueKind::name`] is the type name the line prints, as the
    /// refusal texts of the crate write it: `MAC address`, `EUI-64`, `IPv4 address`, or `IPv6 address`.
    const fn kind(self) -> ValueKind {
        match self {
            Self::Mac(_) => ValueKind::MacAddress,
            Self::Eui64(_) => ValueKind::Eui64,
            Self::Ipv4(_) => ValueKind::Ipv4Address,
            Self::Ipv6(_) => ValueKind::Ipv6Address,
        }
    }

    /// Writes the text of the address into the front of `buffer` in the default form, upper-case hex or dotted
    /// decimal, and returns that front as `&str`.
    ///
    /// # Errors
    /// A [`LengthError`] when `buffer` is shorter than the text; a buffer of [`BUFFER_LEN`] never is.
    fn format_into(self, buffer: &mut [u8]) -> Result<&str, LengthError> {
        match self {
            Self::Mac(value) => value.format_into(buffer, HexCase::Upper),
            Self::Eui64(value) => value.format_into(buffer, HexCase::Upper),
            Self::Ipv4(value) => value.format_into(buffer),
            Self::Ipv6(value) => value.format_into(buffer, HexCase::Upper),
        }
    }

    /// Returns each class name of the table with whether it holds for this address, in the order of the table: five
    /// classes for a MAC address and an IP address, four for an EUI-64. The array lives on the stack.
    fn classes(self) -> [(&'static str, bool); 5] {
        // An EUI-64 has four classes; the fifth entry is an empty name that never holds, so it is never printed.
        match self {
            Self::Mac(value) => [
                ("broadcast", value.is_broadcast()),
                ("group", value.is_group()),
                ("individual", value.is_individual()),
                ("locally-administered", value.is_locally_administered()),
                ("universal", value.is_universal()),
            ],
            Self::Eui64(value) => [
                ("group", value.is_group()),
                ("individual", value.is_individual()),
                ("locally-administered", value.is_locally_administered()),
                ("universal", value.is_universal()),
                ("", false),
            ],
            Self::Ipv4(value) => [
                ("private", value.is_private()),
                ("loopback", value.is_loopback()),
                ("multicast", value.is_multicast()),
                ("link-local", value.is_link_local()),
                ("broadcast", value.is_broadcast()),
            ],
            Self::Ipv6(value) => [
                ("loopback", value.is_loopback()),
                ("multicast", value.is_multicast()),
                ("link-local", value.is_link_local()),
                ("unique-local", value.is_unique_local()),
                ("ipv4-mapped", value.is_ipv4_mapped()),
            ],
        }
    }
}

// endregion: Addresses

// region: Lines

/// Prints one line per command-line argument, or the usage line when there is none.
///
/// # Errors
/// An [`io::Error`] when stdout cannot be written; a [`LengthError`] when the buffer is shorter than a text, which
/// [`BUFFER_LEN`] never is. A refused argument is no error: it is answered with `refused:`.
fn main() -> Result<(), Box<dyn Error>> {
    common::set_console_utf8();
    let mut out = io::stdout().lock();
    let mut buffer = [0u8; BUFFER_LEN];

    // The first argument is the program path. An argument that is not UTF-8 is read lossily: its replaced characters
    // make no address, so it is refused like any other text.
    let mut arguments = std::env::args_os().skip(1).peekable();
    if arguments.peek().is_none() {
        writeln!(out, "{USAGE}")?;
        return Ok(());
    }
    for argument in arguments {
        answer(&mut out, &mut buffer, &argument.to_string_lossy())?;
    }
    Ok(())
}

/// Writes the answer to one `argument`: `<text form>  <type>  <classes>` or `<argument>  refused: …`.
///
/// # Errors
/// An [`io::Error`] when `out` cannot be written; a [`LengthError`] when `buffer` is shorter than the text form.
fn answer(out: &mut impl Write, buffer: &mut [u8], argument: &str) -> Result<(), Box<dyn Error>> {
    let Some(address) = Address::parse(argument) else {
        // Security: the argument may come from an untrusted source through an agent; `escape_debug` writes a control
        // character as an escape, so no argument can move the cursor or recolor the terminal. A plain argument is
        // written unchanged. Rejected: writing it raw.
        writeln!(
            out,
            "{}  refused: not a MAC, EUI-64, IPv4, or IPv6 address",
            argument.escape_debug()
        )?;
        return Ok(());
    };

    // The text form is the parsed value written back, so the case and the shortening of the crate show; the classes
    // follow, separated by one space.
    let text_form = address.format_into(buffer)?;
    write!(out, "{text_form}  {}  ", address.kind().name())?;
    let mut any = false;
    for (name, holds) in address.classes() {
        if holds {
            let separator = if any { " " } else { "" };
            write!(out, "{separator}{name}")?;
            any = true;
        }
    }
    if !any {
        write!(out, "none")?;
    }
    writeln!(out)?;
    Ok(())
}

// endregion: Lines
