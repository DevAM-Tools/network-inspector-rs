// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Reads lines `<kind> <text>` from stdin and answers each with one line: `ok` and the text form of the parsed value,
//! or `refused:` and the refusal message, or `unknown kind`. Run:
//! `printf 'ipv4 192.168.1.10\nmac 00-1A\n' | cargo run -q --release --example values-parse`.
//!
//! The kinds are `mac`, `eui64`, `ipv4`, `ipv6`, `uuid`, `time` (RFC 3339 only), and `time-short` (also a space for `T`
//! and a missing zone as UTC). The text is everything after the first space, without the line ending; space, tab,
//! carriage return, and line feed around it are the parser's to ignore. The text form is written by `format_into` in
//! the default case and options into one reused stack buffer, so it is the character and the byte form at once.
//!
//! A demo the person feeds: it reads until the end of the input and has no limit on the length or count of lines, since
//! it is no product trust boundary; a program that reads untrusted text bounds its lines itself.
//!
//! Sync: `docs/agents.md` § Worked calls and `README.md` § Quickstart quote output lines; a changed line changes the
//! quotes. `tests/culture.rs` feeds the six fixture texts and expects `ok` and the same text back.

mod common;
#[path = "common/size.rs"]
mod size;

use size::max;
use std::error::Error;
use std::io::{self, BufRead, Write};

use network_inspector_values::{
    Eui64, HexCase, Ipv4Address, Ipv6Address, LengthError, MacAddress, ParseError, TimeParseOptions, TimeTextOptions,
    Timestamp, Uuid,
};

/// The buffer length that holds the text of every type: the longest of the six `MAX_TEXT_LEN`, which is IPv6 (39).
const BUFFER_LEN: usize = max(
    max(
        max(MacAddress::MAX_TEXT_LEN, Eui64::MAX_TEXT_LEN),
        max(Ipv4Address::MAX_TEXT_LEN, Ipv6Address::MAX_TEXT_LEN),
    ),
    max(Uuid::MAX_TEXT_LEN, Timestamp::MAX_TEXT_LEN),
);

// region: Kinds

/// The kind word at the start of an input line: which value type, and for a timestamp which options, read the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// `mac`: a [`MacAddress`].
    Mac,
    /// `eui64`: an [`Eui64`].
    Eui64,
    /// `ipv4`: an [`Ipv4Address`].
    Ipv4,
    /// `ipv6`: an [`Ipv6Address`].
    Ipv6,
    /// `uuid`: a [`Uuid`].
    Uuid,
    /// `time`: a [`Timestamp`] in RFC 3339 only ([`TimeParseOptions::RFC3339`]).
    Time,
    /// `time-short`: a [`Timestamp`] with [`TimeParseOptions::SHORT_FORMS`].
    TimeShort,
}

impl Kind {
    /// Returns the kind named by `word`, compared exactly (lower case); `None` for any other word, the empty one
    /// included.
    fn from_word(word: &str) -> Option<Self> {
        match word {
            "mac" => Some(Self::Mac),
            "eui64" => Some(Self::Eui64),
            "ipv4" => Some(Self::Ipv4),
            "ipv6" => Some(Self::Ipv6),
            "uuid" => Some(Self::Uuid),
            "time" => Some(Self::Time),
            "time-short" => Some(Self::TimeShort),
            _ => None,
        }
    }

    /// Parses `text` as the value type of this kind; a timestamp with the options of this kind.
    ///
    /// # Errors
    /// The [`ParseError`] of the parser when it refuses `text`.
    fn parse(self, text: &str) -> Result<Value, ParseError> {
        match self {
            Self::Mac => text.parse().map(Value::Mac),
            Self::Eui64 => text.parse().map(Value::Eui64),
            Self::Ipv4 => text.parse().map(Value::Ipv4),
            Self::Ipv6 => text.parse().map(Value::Ipv6),
            Self::Uuid => text.parse().map(Value::Uuid),
            Self::Time => text.parse().map(Value::Time),
            Self::TimeShort => Timestamp::parse_with(text, TimeParseOptions::SHORT_FORMS).map(Value::Time),
        }
    }
}

/// One parsed value of any of the six types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Value {
    /// A MAC address.
    Mac(MacAddress),
    /// An EUI-64.
    Eui64(Eui64),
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
    /// Writes the text of the value into the front of `buffer` in the default form: upper-case hex, dotted decimal, or
    /// `yyyy-MM-ddTHH:mm:ss.nnnnnnnnnZ`; returns that front as `&str`.
    ///
    /// # Errors
    /// A [`LengthError`] when `buffer` is shorter than the text; a buffer of [`BUFFER_LEN`] never is.
    fn format_into(self, buffer: &mut [u8]) -> Result<&str, LengthError> {
        match self {
            Self::Mac(value) => value.format_into(buffer, HexCase::Upper),
            Self::Eui64(value) => value.format_into(buffer, HexCase::Upper),
            Self::Ipv4(value) => value.format_into(buffer),
            Self::Ipv6(value) => value.format_into(buffer, HexCase::Upper),
            Self::Uuid(value) => value.format_into(buffer, HexCase::Upper),
            Self::Time(value) => value.format_into(buffer, TimeTextOptions::new()),
        }
    }
}

// endregion: Kinds

// region: Lines

/// Answers every line of stdin on stdout, one answer line per input line, until the end of the input.
///
/// # Errors
/// An [`io::Error`] when stdin cannot be read or holds text that is not UTF-8, or when stdout cannot be written; a
/// [`LengthError`] when the buffer is shorter than a text, which [`BUFFER_LEN`] never is. A refused text is no error:
/// it is answered with `refused:`.
fn main() -> Result<(), Box<dyn Error>> {
    common::set_console_utf8();
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    let mut line = String::new();
    let mut buffer = [0u8; BUFFER_LEN];

    // One reused line: `read_line` appends, so the line is cleared before each read; it reads 0 bytes only at the end
    // of the input.
    while input.read_line(&mut line)? != 0 {
        answer(&mut out, &mut buffer, &line)?;
        line.clear();
    }
    Ok(())
}

/// Writes the answer to one input `line`: `ok {text form}`, `refused: {message}`, or `unknown kind`.
///
/// The line ending (`\n` or `\r\n`) is cut first, so it never shows in a refusal quote. The kind is the word before the
/// first space; a line without a space is a kind alone with an empty text, which its parser refuses.
///
/// # Errors
/// An [`io::Error`] when `out` cannot be written; a [`LengthError`] when `buffer` is shorter than the text form.
fn answer(out: &mut impl Write, buffer: &mut [u8], line: &str) -> Result<(), Box<dyn Error>> {
    let content = line.strip_suffix('\n').unwrap_or(line);
    let content = content.strip_suffix('\r').unwrap_or(content);
    let (word, text) = content.split_once(' ').unwrap_or((content, ""));

    let Some(kind) = Kind::from_word(word) else {
        writeln!(out, "unknown kind")?;
        return Ok(());
    };
    match kind.parse(text) {
        Ok(value) => {
            let text_form = value.format_into(buffer)?;
            writeln!(out, "ok {text_form}")?;
        }
        Err(refusal) => {
            writeln!(out, "refused: {refusal}")?;
        }
    }
    Ok(())
}

// endregion: Lines
