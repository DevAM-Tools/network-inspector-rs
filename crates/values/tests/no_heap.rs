// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests that formatting, parsing, and the creation from bytes allocate no heap memory, also when they refuse
//! their input, and the code tests of the counting allocator that measures it.
//!
//! The test binary installs [`CountingAllocator`] as its global allocator: it forwards every call to the system
//! allocator and counts the allocations of a thread only while that thread has switched measuring on, so the other
//! test threads of the run never disturb a count. Each measurement runs in [`ROUNDS`] rounds and the cards assert on
//! the smallest round: a real per-value allocation shows in every round, a one-time setup of the runtime in one only.
//! The refused texts come from the fixture `random-text` through [`common::fixtures::RandomText`].
//!
//! Run: `cargo test --release --test no_heap`. A failing assertion names the count of every round.
//!
//! Host effect: Contained — in-process formatting, parsing, and allocation only; one code test starts a thread of its
//! own.

pub mod common;

use common::fixtures::{RANDOM_TEXT_MAX_LEN, RandomText, XorShift64};
use core::cell::Cell;
use core::fmt::{self, Write as _};
use core::hint::black_box;
use network_inspector_values::{
    Eui64, HexCase, Ipv4Address, Ipv6Address, LengthError, MacAddress, ParseError, TimeParseOptions, TimeTextOptions,
    Timestamp, Uuid,
};
use std::alloc::{GlobalAlloc, Layout, System};

// region: Counting allocator

thread_local! {
    /// Whether the allocations of this thread are counted now; off until [`allocations_during`] switches it on.
    /// `const` initialised and without a destructor, so reading it from the allocator never allocates itself.
    static MEASURING: Cell<bool> = const { Cell::new(false) };

    /// Allocations of this thread counted while [`MEASURING`] was on: calls of `alloc`, `alloc_zeroed`, and
    /// `realloc`. `const` initialised and without a destructor, like [`MEASURING`].
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

/// The global allocator of this test binary: the system allocator plus a count of the allocations of the measuring
/// thread.
///
/// # Thread Safety
/// Stateless itself; the flag and the count are thread-local, so no thread ever reads or writes the count of another,
/// and no synchronization is needed.
#[derive(Debug)]
struct CountingAllocator;

/// Adds one to [`ALLOCATIONS`] when [`MEASURING`] is on for the calling thread.
///
/// `try_with` instead of `with`: an allocation can come while the thread-local storage of an ending thread is torn
/// down, and the allocator must never panic. Such a thread is not measuring, so nothing is lost when the read fails.
fn count_allocation() {
    let measuring = MEASURING.try_with(Cell::get).unwrap_or(false);
    if measuring {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get().saturating_add(1)));
    }
}

/// Counts each `alloc`, `alloc_zeroed`, and `realloc` of the measuring thread with [`count_allocation`], then forwards
/// the call to [`System`]; `dealloc` only forwards, since freeing is no allocation.
#[expect(
    unsafe_code,
    reason = "Test-only counting allocator delegating to System. Scope: this impl."
)]
// SAFETY: every method forwards its arguments unchanged to `System`, which upholds the `GlobalAlloc` contract; the
// added counting touches only thread-local `Cell`s, never allocates, never unwinds, and never sees the memory.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count_allocation();
        // SAFETY: the caller guarantees a layout of non-zero size, the contract of `System.alloc`; passed unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count_allocation();
        // SAFETY: the caller guarantees a layout of non-zero size, the contract of `System.alloc_zeroed`; passed
        // unchanged.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count_allocation();
        // SAFETY: the caller guarantees that `ptr` came from this allocator with `layout` and that `new_size` is
        // non-zero and fits `layout.align()`; this allocator hands out only memory of `System`, so the block is one
        // of `System`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller guarantees that `ptr` came from this allocator with `layout`; this allocator hands out
        // only memory of `System`, so the block is one of `System`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

/// Installs the counting allocator for every allocation of this test binary.
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// Rounds of every measurement; the assertions use the smallest round.
const ROUNDS: usize = 3;

/// Runs `work` on the calling thread with measuring on and returns the allocations it made on this thread.
///
/// Allocations of other threads, and of this thread before and after `work`, are not counted.
fn allocations_during(work: impl FnOnce()) -> u64 {
    let before = ALLOCATIONS.with(Cell::get);
    MEASURING.with(|measuring| measuring.set(true));
    work();
    MEASURING.with(|measuring| measuring.set(false));
    ALLOCATIONS.with(Cell::get).saturating_sub(before)
}

// endregion: Counting allocator

// region: Values

/// Seed of the random values: the fixed seed 1, so every round and every run formats the same values.
const RANDOM_SEED: u64 = 1;

/// Values of each type per round.
const VALUES_PER_TYPE: usize = 10_000;

/// The longest text of the six types: the IPv6 address, 39 characters.
const BUFFER_LEN: usize = Ipv6Address::MAX_TEXT_LEN;

/// Returns the letter case of the lowest bit of the next random number, so both cases appear.
fn next_case(random: &mut XorShift64) -> HexCase {
    if random.next_u64() & 1 == 0 {
        HexCase::Upper
    } else {
        HexCase::Lower
    }
}

/// Returns one of the four timestamp text options, chosen by the two lowest bits of the next random number.
fn next_time_options(random: &mut XorShift64) -> TimeTextOptions {
    let bits = random.next_u64();
    let mut options = TimeTextOptions::new();
    if bits & 1 != 0 {
        options = options.space_separator();
    }
    if bits & 2 != 0 {
        options = options.no_zone_mark();
    }
    options
}

/// Returns an IPv6 address whose eight groups are each kept or set to zero by one random bit, so zero runs of every
/// length and position appear and the compressed text `::` is formatted too.
fn next_ipv6(random: &mut XorShift64) -> Ipv6Address {
    Ipv6Address::from_u128(random.next_grouped_u128())
}

/// What the formatting of one round found apart from allocations: how many texts were written and how many calls
/// answered other than expected.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Tally {
    /// Texts written into the full buffer.
    written: usize,
    /// Calls that answered other than expected: a full buffer refused or a text of a length other than `text_len`,
    /// a short buffer accepted or refused with another pair than (`text_len`, `text_len` − 1).
    wrong: usize,
}

/// Formats one value twice into `buffer`: once into its front of exactly `text_len` characters, which must succeed
/// with that length, and once into a front one character shorter, which must be refused with the pair (`text_len`,
/// `text_len` − 1). Counts the outcome in `tally`; asserts nothing, so the measured block never builds a message.
fn format_twice(
    buffer: &mut [u8],
    text_len: usize,
    format_into: impl Fn(&mut [u8]) -> Result<&str, LengthError>,
    tally: &mut Tally,
) {
    // Full buffer: the text, read as characters; its length is the count of bytes written.
    let full = buffer.get_mut(..text_len).map(|front| format_into(front).map(str::len));
    if full == Some(Ok(text_len)) {
        tally.written += 1;
    } else {
        tally.wrong += 1;
    }

    // One character short: the refusal names both lengths. Every text has at least one character.
    let short_len = text_len.saturating_sub(1);
    let short = buffer.get_mut(..short_len).map(|front| {
        format_into(front)
            .map(str::len)
            .map_err(|error| (error.needed(), error.available()))
    });
    if short != Some(Err((text_len, short_len))) {
        tally.wrong += 1;
    }
    black_box(&buffer[..]);
}

/// Formats [`VALUES_PER_TYPE`] random values of each of the six types with [`format_twice`] into one reused stack
/// buffer, in random letter cases and timestamp options; returns the tally.
fn format_all_types() -> Tally {
    let mut random = XorShift64::new(RANDOM_SEED);
    let mut buffer = [0u8; BUFFER_LEN];
    let mut tally = Tally::default();
    for _ in 0..VALUES_PER_TYPE {
        let [a, b, c, d, e, f, g, h] = random.next_u64().to_be_bytes();
        let case = next_case(&mut random);

        let mac = black_box(MacAddress::from_array([a, b, c, d, e, f]));
        format_twice(
            &mut buffer,
            mac.text_len(case),
            |out| mac.format_into(out, case),
            &mut tally,
        );

        let eui = black_box(Eui64::from_u64(random.next_u64()));
        format_twice(
            &mut buffer,
            eui.text_len(case),
            |out| eui.format_into(out, case),
            &mut tally,
        );

        let ipv4 = black_box(Ipv4Address::from_array([e, f, g, h]));
        format_twice(&mut buffer, ipv4.text_len(), |out| ipv4.format_into(out), &mut tally);

        let ipv6 = black_box(next_ipv6(&mut random));
        format_twice(
            &mut buffer,
            ipv6.text_len(case),
            |out| ipv6.format_into(out, case),
            &mut tally,
        );

        let uuid = black_box(Uuid::from_u128(random.next_u128()));
        format_twice(
            &mut buffer,
            uuid.text_len(case),
            |out| uuid.format_into(out, case),
            &mut tally,
        );

        let time = black_box(Timestamp::from_nanos(i64::from_be_bytes(
            random.next_u64().to_be_bytes(),
        )));
        let options = next_time_options(&mut random);
        format_twice(
            &mut buffer,
            time.text_len(options),
            |out| time.format_into(out, options),
            &mut tally,
        );
    }
    tally
}

// endregion: Values

// region: Parsing

/// Bytes of the stack buffer a refusal message is written into: more than the longest message, 7 bytes of `input '`,
/// 32 quoted characters of at most 4 bytes each, 3 bytes of `…`, and 29 bytes of `' is not a valid IPv6 address`.
const MESSAGE_CAPACITY: usize = 256;

/// What the parsing and the creation from bytes of one round found apart from allocations.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct ParseTally {
    /// Valid texts read back as the value they were written from.
    read_back: usize,
    /// Random texts refused, each with a refusal message that fit [`MessageText`].
    refused: usize,
    /// Random texts accepted: a random string that happens to be a valid text. Not wrong, but then not refused.
    accepted: usize,
    /// Values created from bytes of their type's byte count, equal to the value of the same array.
    created: usize,
    /// Byte sequences one byte shorter than the type's byte count, refused with that pair of lengths.
    refused_short: usize,
    /// Calls that answered other than expected: a valid text refused or read as another value, a message too long
    /// for [`MessageText`], a creation from bytes refused or of another value, a short sequence accepted or refused
    /// with another pair, or the fixture `random-text` ending early.
    wrong: usize,
}

/// A refusal message written through [`fmt::Write`] into a fixed stack array, the way a logger with a fixed line
/// buffer writes it; refuses with [`fmt::Error`] a text that does not fit, keeping what was written before.
#[derive(Debug)]
struct MessageText {
    /// The written bytes in `bytes[..len]`.
    bytes: [u8; MESSAGE_CAPACITY],
    /// Count of written bytes; at most [`MESSAGE_CAPACITY`].
    len: usize,
}

impl MessageText {
    /// Starts an empty message.
    const fn new() -> Self {
        Self {
            bytes: [0; MESSAGE_CAPACITY],
            len: 0,
        }
    }
}

/// Appends `text` after the written bytes, or refuses with [`fmt::Error`] when it does not fit the rest.
impl fmt::Write for MessageText {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.len.checked_add(text.len()).ok_or(fmt::Error)?;
        let target = self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?;
        target.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// Parses the text `written` with `parse` and counts in `tally` whether it reads back as `value`; a text that could
/// not be written counts as wrong.
fn read_back<V: PartialEq>(
    written: Result<&str, LengthError>,
    parse: fn(&str) -> Result<V, ParseError>,
    value: V,
    tally: &mut ParseTally,
) {
    let parsed = written.ok().map(parse);
    if parsed == Some(Ok(value)) {
        tally.read_back += 1;
    } else {
        tally.wrong += 1;
    }
}

/// Counts one parse of a random text in `tally`: a refusal as refused when its message fits `message`, else as wrong;
/// an accepted text as accepted. The message is written, so its building is measured too.
fn count_refusal<V>(parsed: Result<V, ParseError>, message: &mut MessageText, tally: &mut ParseTally) {
    match parsed {
        Ok(value) => {
            black_box(value);
            tally.accepted += 1;
        }
        Err(refusal) => {
            message.len = 0;
            if write!(message, "{refusal}").is_ok() {
                tally.refused += 1;
            } else {
                tally.wrong += 1;
            }
            black_box(&message.bytes[..]);
        }
    }
}

/// Creates a value with `from_bytes` twice and counts the outcome in `tally`: from the first `byte_len` bytes of
/// `bytes`, which must give `value`, and from one byte fewer, which must be refused with the pair (`byte_len`,
/// `byte_len` − 1). `bytes` holds at least `byte_len` bytes, and `byte_len` is at least 1.
fn from_bytes_twice<V: PartialEq>(
    from_bytes: fn(&[u8]) -> Result<V, LengthError>,
    bytes: &[u8],
    byte_len: usize,
    value: V,
    tally: &mut ParseTally,
) {
    // Full count: the value of the same bytes.
    let full = bytes.get(..byte_len).map(from_bytes);
    if full == Some(Ok(value)) {
        tally.created += 1;
    } else {
        tally.wrong += 1;
    }

    // One byte fewer: the refusal names both lengths.
    let short_len = byte_len.saturating_sub(1);
    let short = bytes.get(..short_len).map(|front| {
        from_bytes(front)
            .map(black_box)
            .map_err(|error| (error.needed(), error.available()))
    });
    if short == Some(Err((byte_len, short_len))) {
        tally.refused_short += 1;
    } else {
        tally.wrong += 1;
    }
}

/// Parses a timestamp text in the short forms: a space for `T`, a missing zone as UTC, or RFC 3339.
///
/// # Errors
/// The [`ParseError`] of [`Timestamp::parse_with`].
fn parse_time_short(text: &str) -> Result<Timestamp, ParseError> {
    Timestamp::parse_with(text, TimeParseOptions::SHORT_FORMS)
}

/// Parses and creates from bytes [`VALUES_PER_TYPE`] values of each of the six types, and parses as each type
/// [`VALUES_PER_TYPE`] strings of the fixture `random-text`, the timestamp both in RFC 3339 and in the short forms;
/// returns the tally.
///
/// The valid texts are written by `format_into` into one reused stack buffer from random values, in random letter
/// cases and timestamp options; a timestamp in the default options is read through `FromStr`, one in another option
/// through [`parse_time_short`]. The random strings are drawn into `text`, which the caller sizes to
/// [`RANDOM_TEXT_MAX_LEN`] bytes before measuring, so drawing never grows it.
fn parse_all_types(text: &mut String) -> ParseTally {
    let mut random = XorShift64::new(RANDOM_SEED);
    let mut buffer = [0u8; BUFFER_LEN];
    let mut tally = ParseTally::default();

    // Valid texts read back, and creation from bytes of the full count and one byte fewer.
    for _ in 0..VALUES_PER_TYPE {
        let bytes = random.next_u128().to_be_bytes();
        let [a, b, c, d, e, f, g, h, ..] = bytes;
        let case = next_case(&mut random);

        let mac = black_box(MacAddress::from_array([a, b, c, d, e, f]));
        read_back(mac.format_into(&mut buffer, case), str::parse, mac, &mut tally);
        from_bytes_twice(MacAddress::from_bytes, &bytes, MacAddress::BYTE_LEN, mac, &mut tally);

        let eui = black_box(Eui64::from_array([a, b, c, d, e, f, g, h]));
        read_back(eui.format_into(&mut buffer, case), str::parse, eui, &mut tally);
        from_bytes_twice(Eui64::from_bytes, &bytes, Eui64::BYTE_LEN, eui, &mut tally);

        let ipv4 = black_box(Ipv4Address::from_array([e, f, g, h]));
        read_back(ipv4.format_into(&mut buffer), str::parse, ipv4, &mut tally);
        let ipv4_front = Ipv4Address::from_array([a, b, c, d]);
        from_bytes_twice(
            Ipv4Address::from_bytes,
            &bytes,
            Ipv4Address::BYTE_LEN,
            ipv4_front,
            &mut tally,
        );

        let ipv6 = black_box(next_ipv6(&mut random));
        read_back(ipv6.format_into(&mut buffer, case), str::parse, ipv6, &mut tally);
        let ipv6_all = Ipv6Address::from_array(bytes);
        from_bytes_twice(
            Ipv6Address::from_bytes,
            &bytes,
            Ipv6Address::BYTE_LEN,
            ipv6_all,
            &mut tally,
        );

        let uuid = black_box(Uuid::from_u128(random.next_u128()));
        read_back(uuid.format_into(&mut buffer, case), str::parse, uuid, &mut tally);
        let uuid_all = Uuid::from_array(bytes);
        from_bytes_twice(Uuid::from_bytes, &bytes, Uuid::BYTE_LEN, uuid_all, &mut tally);

        let time = black_box(Timestamp::from_array([a, b, c, d, e, f, g, h]));
        let options = next_time_options(&mut random);
        let parse: fn(&str) -> Result<Timestamp, ParseError> = if options == TimeTextOptions::new() {
            str::parse
        } else {
            parse_time_short
        };
        read_back(time.format_into(&mut buffer, options), parse, time, &mut tally);
        from_bytes_twice(Timestamp::from_bytes, &bytes, Timestamp::BYTE_LEN, time, &mut tally);
    }

    // Random texts as each type; each refusal writes its message.
    let mut message = MessageText::new();
    let mut random_text = RandomText::new();
    for _ in 0..VALUES_PER_TYPE {
        if !random_text.next_into(text) {
            tally.wrong += 1;
            break;
        }
        let text = black_box(text.as_str());
        count_refusal(text.parse::<MacAddress>(), &mut message, &mut tally);
        count_refusal(text.parse::<Eui64>(), &mut message, &mut tally);
        count_refusal(text.parse::<Ipv4Address>(), &mut message, &mut tally);
        count_refusal(text.parse::<Ipv6Address>(), &mut message, &mut tally);
        count_refusal(text.parse::<Uuid>(), &mut message, &mut tally);
        count_refusal(text.parse::<Timestamp>(), &mut message, &mut tally);
        count_refusal(parse_time_short(text), &mut message, &mut tally);
    }
    tally
}

// endregion: Parsing

// region: Cards

/// 10,000 random values of each of the six types are formatted into one reused buffer and once more into a buffer
/// one character shorter than the text, in three rounds; the smallest round allocates nothing. The returned `&str`
/// is the text as characters and the buffer front holds the same bytes, so one call covers both forms.
// card: TEST-VALUES-FORMAT-NO-HEAP
#[test]
fn format_into_of_six_types_allocates_nothing_also_on_refusal() {
    let mut counts = [0u64; ROUNDS];
    let mut tallies = [Tally::default(); ROUNDS];

    for (count, tally) in counts.iter_mut().zip(&mut tallies) {
        *count = allocations_during(|| *tally = format_all_types());
    }

    let expected = Tally {
        written: 6 * VALUES_PER_TYPE,
        wrong: 0,
    };
    assert_eq!(tallies, [expected; ROUNDS]);
    assert_eq!(counts.iter().min(), Some(&0), "allocations per round: {counts:?}");
}

/// 10,000 valid texts of each of the six types and 10,000 strings of the fixture `random-text` as each type are
/// parsed, and 10,000 values of each type are created from bytes of the type's byte count and from one byte fewer, in
/// three rounds; the smallest round allocates nothing, also for the refusals and the messages written from them.
// card: TEST-VALUES-PARSE-NO-HEAP
#[test]
fn parse_and_from_bytes_of_six_types_allocate_nothing_also_on_refusal() {
    let mut text = String::with_capacity(RANDOM_TEXT_MAX_LEN);
    let mut counts = [0u64; ROUNDS];
    let mut tallies = [ParseTally::default(); ROUNDS];

    for (count, tally) in counts.iter_mut().zip(&mut tallies) {
        *count = allocations_during(|| *tally = parse_all_types(&mut text));
    }

    // Seven parses per random string: the six types, and the timestamp once more in the short forms. One of the first
    // 10,000 strings of the fixture is `::`, the valid IPv6 text of the zero address, so one parse accepts.
    let expected = ParseTally {
        read_back: 6 * VALUES_PER_TYPE,
        refused: 7 * VALUES_PER_TYPE - 1,
        accepted: 1,
        created: 6 * VALUES_PER_TYPE,
        refused_short: 6 * VALUES_PER_TYPE,
        wrong: 0,
    };
    assert_eq!(tallies, [expected; ROUNDS]);
    assert_eq!(counts.iter().min(), Some(&0), "allocations per round: {counts:?}");
}

// endregion: Cards

// region: Message buffer code tests

/// The message buffer takes a text that fills it exactly and refuses one byte more with `fmt::Error`, keeping what
/// it holds: a refusal message too long for it counts as wrong in the card instead of passing cut.
#[test]
fn message_text_refuses_text_beyond_capacity_and_keeps_written() {
    let mut message = MessageText::new();
    let full = "a".repeat(MESSAGE_CAPACITY - 1);

    let first = message.write_str(&full);
    let last = message.write_str("b");
    let beyond = message.write_str("c");

    assert_eq!((first, last, beyond), (Ok(()), Ok(()), Err(fmt::Error)));
    assert_eq!(message.len, MESSAGE_CAPACITY);
    assert_eq!(message.bytes.last(), Some(&b'b'));
}

// endregion: Message buffer code tests

// region: Allocator code tests

/// An allocation inside the measured block is counted, one per call of `alloc`, `alloc_zeroed`, and `realloc`, in
/// every round: the card's zero can fail.
#[test]
fn allocations_during_counts_each_allocation_kind_on_this_thread() {
    let mut counts = [[0u64; 3]; ROUNDS];

    for round in &mut counts {
        let alloc = allocations_during(|| drop(black_box(Vec::<u8>::with_capacity(16))));
        let zeroed = allocations_during(|| drop(black_box(vec![0u8; 16])));
        let mut grown = black_box(Vec::<u8>::with_capacity(16));
        let realloc = allocations_during(|| grown.reserve_exact(64));
        drop(black_box(grown));
        *round = [alloc, zeroed, realloc];
    }

    assert_eq!(counts, [[1, 1, 1]; ROUNDS]);
}

/// An allocation of this thread while measuring is off leaves the count unchanged.
#[test]
fn allocation_while_measuring_is_off_is_not_counted() {
    let before = ALLOCATIONS.with(Cell::get);

    drop(black_box(Vec::<u8>::with_capacity(16)));

    assert_eq!(ALLOCATIONS.with(Cell::get), before);
}

/// An allocation of another thread while this thread measures is counted only on that thread: this thread reads 0,
/// the other thread, measuring itself, reads 1.
///
/// Host-only: WebAssembly cannot start a thread (decision record `docs/decisions/target-matrix.md`).
#[cfg(not(target_family = "wasm"))]
#[test]
fn allocation_of_another_thread_is_not_counted_here() {
    use std::sync::{Arc, Barrier};
    use std::thread;

    // Share one barrier across all rounds and pass it once before measuring: OS mutex and condition-variable
    // implementations (such as pthreads on macOS) may heap-allocate once on first use.
    let gate = Arc::new(Barrier::new(2));
    let other_gate = Arc::clone(&gate);
    let other = thread::Builder::new()
        .name(String::from("no-heap-other"))
        .spawn(move || {
            let mut counts = [0u64; ROUNDS];
            other_gate.wait();
            for count in &mut counts {
                other_gate.wait();
                *count = allocations_during(|| drop(black_box(Vec::<u8>::with_capacity(16))));
                other_gate.wait();
            }
            counts
        })
        .expect("start the other thread");

    gate.wait();
    let mut here = [0u64; ROUNDS];
    for count in &mut here {
        // The first wait releases the other thread while measuring is on here; the second waits until its allocation
        // has completed, so its allocation happens strictly inside this thread's measured window.
        *count = allocations_during(|| {
            gate.wait();
            gate.wait();
        });
    }
    let there = other.join().expect("join the other thread");

    assert_eq!(here.iter().min(), Some(&0), "allocations here per round: {here:?}");
    assert_eq!(there, [1; ROUNDS]);
}

// endregion: Allocator code tests
