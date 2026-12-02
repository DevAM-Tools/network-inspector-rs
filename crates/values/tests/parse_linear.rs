// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card test that parsing costs no more per character for a long hostile text than for a short one: three texts of
//! 1,000 and of 100,000 characters are parsed as each of the six value types, and the time per character of the long
//! texts stays within four times that of the short ones.
//!
//! A timing test, slower and more sensitive to the load of the machine than the other card tests, so it is a target of
//! its own; run it alone with `cargo test --release --test parse_linear`. Each measurement runs in [`ROUNDS`] rounds
//! and the card compares the smallest round of each, so a round stretched by other work on the machine does not
//! decide. A failing assertion names every measurement.
//!
//! Host effect: Contained — in-process parsing and the clock read by `Instant` only; the texts take 0.3 MB.

use core::fmt;
use core::hint::black_box;
use core::str::FromStr;
use network_inspector_values::{Eui64, Ipv4Address, Ipv6Address, MacAddress, Timestamp, Uuid};
use std::time::{Duration, Instant};

// region: Texts

/// Characters of the short texts.
const SHORT_CHARS: usize = 1_000;

/// Characters of the long texts.
const LONG_CHARS: usize = 100_000;

/// Parses of a short text per round: [`LONG_CHARS`] / [`SHORT_CHARS`], so the short and the long measurement each
/// parse the same 100,000 characters and their times compare directly, without a division per character.
const SHORT_REPEATS: usize = LONG_CHARS / SHORT_CHARS;

/// Rounds of every measurement; the card compares the smallest round of each.
const ROUNDS: usize = 3;

/// Largest allowed factor between the time per character of a long text and that of a short one.
const MAX_FACTOR: u128 = 4;

/// The hostile text shapes: spaces before `1` (the trim walks all of them), colons only (separators without
/// digits), and the hex digit `a` repeated (a digit run without separators).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// Spaces, then one `1` at the end.
    SpacesThenOne,
    /// `:` only.
    Colons,
    /// `a` only.
    DigitA,
}

/// The three shapes in the order of [`Shape`].
const SHAPES: [Shape; 3] = [Shape::SpacesThenOne, Shape::Colons, Shape::DigitA];

impl Shape {
    /// Returns the text of this shape of `chars` characters, all ASCII; `chars` is at least 1.
    fn text(self, chars: usize) -> String {
        match self {
            Self::SpacesThenOne => {
                let mut text = " ".repeat(chars.saturating_sub(1));
                text.push('1');
                text
            }
            Self::Colons => ":".repeat(chars),
            Self::DigitA => "a".repeat(chars),
        }
    }
}

// endregion: Texts

// region: Measurement

/// Parses `text` as `V` and returns whether it was accepted; `black_box` on the input and the result keeps the
/// compiler from moving the parse out of a timed loop or dropping it.
fn accepts<V: FromStr>(text: &str) -> bool {
    black_box(black_box(text).parse::<V>().is_ok())
}

/// The parse of one value type taken as a function: whether the text was accepted.
type Parse = fn(&str) -> bool;

/// The six value types by name, each with its parse taken as a function.
const PARSERS: [(&str, Parse); 6] = [
    ("MacAddress", accepts::<MacAddress>),
    ("Eui64", accepts::<Eui64>),
    ("Ipv4Address", accepts::<Ipv4Address>),
    ("Ipv6Address", accepts::<Ipv6Address>),
    ("Uuid", accepts::<Uuid>),
    ("Timestamp", accepts::<Timestamp>),
];

/// Returns the time of `repeats` parses of `text` with `parse`.
fn time_parses(parse: Parse, text: &str, repeats: usize) -> Duration {
    let start = Instant::now();
    for _ in 0..repeats {
        parse(text);
    }
    start.elapsed()
}

/// One measurement: the shape and the type, and the smallest round of [`SHORT_REPEATS`] parses of the short text and
/// of one parse of the long text, both in nanoseconds over the same count of characters.
#[derive(Debug, Clone, Copy)]
struct Measurement {
    /// The text shape.
    shape: Shape,
    /// The name of the value type.
    type_name: &'static str,
    /// Smallest round of the short text, in ns.
    short_nanos: u128,
    /// Smallest round of the long text, in ns.
    long_nanos: u128,
}

impl Measurement {
    /// Whether the long text took at most [`MAX_FACTOR`] times the short text per character; both cover the same count
    /// of characters, so the per-character times compare as the plain times.
    fn is_linear(&self) -> bool {
        self.long_nanos <= self.short_nanos.saturating_mul(MAX_FACTOR)
    }
}

/// Writes one line, for example `Colons as Ipv6Address: short 2100 ns, long 400 ns, long/short 19 %`; the percentage
/// is `-` for a short time of 0 ns.
impl fmt::Display for Measurement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (shape, type_name, short, long) = (self.shape, self.type_name, self.short_nanos, self.long_nanos);
        write!(
            formatter,
            "{shape:?} as {type_name}: short {short} ns, long {long} ns, long/short "
        )?;
        match long.saturating_mul(100).checked_div(short) {
            Some(percent) => write!(formatter, "{percent} %"),
            None => write!(formatter, "-"),
        }
    }
}

/// All measurements of a run, one [`Measurement`] line each, for the failure message.
#[derive(Debug)]
struct Report<'a>(&'a [Measurement]);

/// Writes each measurement on a line of its own.
impl fmt::Display for Report<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for measurement in self.0 {
            writeln!(formatter, "{measurement}")?;
        }
        Ok(())
    }
}

// endregion: Measurement

/// Texts of spaces before `1`, of colons only, and of the digit `a` repeated, at 1,000 and at 100,000 characters,
/// parsed as each of the six types in three rounds: in the smallest round, the time per character of each long text is
/// at most four times that of its short text.
// card: TEST-VALUES-PARSE-LINEAR
#[test]
fn parse_time_per_character_of_long_hostile_text_stays_within_four_times_short() {
    let mut measurements = Vec::with_capacity(SHAPES.len() * PARSERS.len());

    for shape in SHAPES {
        let short = shape.text(SHORT_CHARS);
        let long = shape.text(LONG_CHARS);
        for (type_name, parse) in PARSERS {
            let mut short_rounds = [Duration::MAX; ROUNDS];
            let mut long_rounds = [Duration::MAX; ROUNDS];
            for (short_round, long_round) in short_rounds.iter_mut().zip(&mut long_rounds) {
                *short_round = time_parses(parse, &short, SHORT_REPEATS);
                *long_round = time_parses(parse, &long, 1);
            }
            measurements.push(Measurement {
                shape,
                type_name,
                short_nanos: short_rounds.iter().min().map_or(u128::MAX, Duration::as_nanos),
                long_nanos: long_rounds.iter().min().map_or(u128::MAX, Duration::as_nanos),
            });
        }
    }

    assert_eq!(measurements.len(), SHAPES.len() * PARSERS.len());
    assert!(
        measurements.iter().all(Measurement::is_linear),
        "smallest rounds, {SHORT_REPEATS} × {SHORT_CHARS} characters against 1 × {LONG_CHARS}:\n{}",
        Report(&measurements)
    );
}
