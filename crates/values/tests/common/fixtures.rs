// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! The fixtures of the value types as constants: each constant copies the bytes or the text of one row of the fixture
//! catalog `docs/reference/fixtures.md` § Values and names its fixture. The texts of `time-min` and `time-max` come
//! from the table `docs/reference/values.md` § Time range. The fixture `random-text`, a build rule, is the generator
//! [`RandomText`].
//!
//! Sync: `docs/reference/fixtures.md` § Values — a changed fixture there changes its constant here and the copies in
//! the code tests of `src/`.

// region: Addresses

/// Fixture `mac-a`: a universal individual MAC address, text `00:1A:2B:3C:4D:5E`.
pub const MAC_A: [u8; 6] = [0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E];

/// Fixture `eui-a`: an EUI-64, text `00:11:22:33:44:55:66:77`.
pub const EUI_A: [u8; 8] = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];

/// Fixture `ipv4-a`: a private IPv4 address, text `192.168.1.10`.
pub const IPV4_A: [u8; 4] = [0xC0, 0xA8, 0x01, 0x0A];

/// Fixture `ipv6-doc`: the documentation address `2001:DB8::1` (RFC 3849 prefix).
pub const IPV6_DOC: [u8; 16] = [
    0x20, 0x01, 0x0D, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
];

/// Fixture `ipv6-mapped`: the IPv4-mapped address of 192.0.2.1, ten zero bytes, FF FF, then C0 00 02 01; text
/// `::FFFF:C000:201`.
pub const IPV6_MAPPED: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xC0, 0x00, 0x02, 0x01,
];

/// Fixture `uuid-a`: a UUID whose bytes count up, text `01020304-0506-0708-090A-0B0C0D0E0F10`.
pub const UUID_A: [u8; 16] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10,
];

// endregion: Addresses

// region: Texts

/// Text of fixture `mac-a`.
pub const MAC_A_TEXT: &str = "00:1A:2B:3C:4D:5E";

/// Text of fixture `eui-a`.
pub const EUI_A_TEXT: &str = "00:11:22:33:44:55:66:77";

/// Text of fixture `ipv4-a`.
pub const IPV4_A_TEXT: &str = "192.168.1.10";

/// Text of fixture `ipv6-doc`.
pub const IPV6_DOC_TEXT: &str = "2001:DB8::1";

/// Text of fixture `uuid-a`.
pub const UUID_A_TEXT: &str = "01020304-0506-0708-090A-0B0C0D0E0F10";

/// Text of fixture `time-a`.
pub const TIME_A_TEXT: &str = "2023-11-14T22:13:20.000000000Z";

/// Text of fixture `time-min`, from `docs/reference/values.md` § Time range.
///
/// Sync: `docs/reference/values.md` § Time range — a changed bound there changes this text.
pub const TIME_MIN_TEXT: &str = "1677-09-21T00:12:43.145224192Z";

/// Text of fixture `time-max`, from `docs/reference/values.md` § Time range.
///
/// Sync: `docs/reference/values.md` § Time range — a changed bound there changes this text.
pub const TIME_MAX_TEXT: &str = "2262-04-11T23:47:16.854775807Z";

// endregion: Texts

// region: Time

/// Fixture `time-a` as nanoseconds since 1970-01-01T00:00:00Z: 1,700,000,000 seconds, text
/// `2023-11-14T22:13:20.000000000Z`.
pub const TIME_A_NANOS: i64 = 1_700_000_000_000_000_000;

/// Fixture `time-a` as its binary form: the nanosecond count in network byte order.
pub const TIME_A_BYTES: [u8; 8] = [0x17, 0x97, 0x9C, 0xFE, 0x36, 0x2A, 0x00, 0x00];

/// Fixture `time-min`: the smallest timestamp, −9,223,372,036,854,775,808 ns.
pub const TIME_MIN_NANOS: i64 = -9_223_372_036_854_775_808;

/// Fixture `time-max`: the largest timestamp, 9,223,372,036,854,775,807 ns.
pub const TIME_MAX_NANOS: i64 = 9_223_372_036_854_775_807;

// endregion: Time

// region: Random text

/// Strings of fixture `random-text`.
pub const RANDOM_TEXT_COUNT: usize = 100_000;

/// Longest string of fixture `random-text` in characters (and bytes: every character is ASCII).
pub const RANDOM_TEXT_MAX_LEN: usize = 64;

/// The near-miss characters of fixture `random-text`, `0-9a-fA-F:.-TZ`: the characters the value texts are made of.
pub const RANDOM_TEXT_NEAR_MISS: &[u8] = b"0123456789abcdefABCDEF:.-TZ";

/// Seed of fixture `random-text`.
pub const RANDOM_TEXT_SEED: u64 = 1;

/// The xorshift64 generator of G. Marsaglia (shifts 13, 7, 17): a fixed, seeded sequence of pseudo-random numbers
/// without a dependency.
#[derive(Debug)]
pub struct XorShift64(u64);

impl XorShift64 {
    /// Creates a generator initialized with non-zero `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Returns the next 64-bit number of the sequence; never 0 for a seed other than 0.
    pub fn next_u64(&mut self) -> u64 {
        let mut state = self.0;
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        self.0 = state;
        state
    }

    /// Returns the most significant byte of the next number.
    pub fn next_byte(&mut self) -> u8 {
        self.next_u64().to_be_bytes()[0]
    }

    /// Returns the next 128 bits: two numbers, the first in the high half.
    pub fn next_u128(&mut self) -> u128 {
        let high = self.next_u64();
        let low = self.next_u64();
        (u128::from(high) << 64) | u128::from(low)
    }

    /// Returns 128 random bits with each of the eight 16-bit groups kept or set to zero by one random bit, so zero
    /// runs of every length and position appear and the compressed IPv6 text `::` is exercised too.
    pub fn next_grouped_u128(&mut self) -> u128 {
        let groups = self.next_u64();
        let mut value = self.next_u128();
        for group in 0..8 {
            if (groups >> group) & 1 == 0 {
                value &= !(0xFFFF_u128 << (group * 16));
            }
        }
        value
    }
}

/// The strings of fixture `random-text` in a fixed order: [`RANDOM_TEXT_COUNT`] strings of 0 to
/// [`RANDOM_TEXT_MAX_LEN`] characters, each character drawn by one random bit either from ASCII U+0000 to U+007F or
/// from [`RANDOM_TEXT_NEAR_MISS`], from [`XorShift64`] with seed [`RANDOM_TEXT_SEED`].
///
/// Every run draws the same strings. [`RandomText::next_into`] writes each string into a caller `String`, so a caller
/// that reuses one buffer of [`RANDOM_TEXT_MAX_LEN`] bytes draws all strings without an allocation.
#[derive(Debug)]
pub struct RandomText {
    /// Pseudo-random generator; state is never 0.
    random: XorShift64,
    /// Strings still to draw.
    remaining: usize,
}

impl RandomText {
    /// Starts the fixture at its first string.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            random: XorShift64::new(RANDOM_TEXT_SEED),
            remaining: RANDOM_TEXT_COUNT,
        }
    }

    /// Replaces the content of `text` with the next string and returns `true`, or leaves `text` unchanged and returns
    /// `false` after the last string.
    pub fn next_into(&mut self, text: &mut String) -> bool {
        if self.remaining == 0 {
            return false;
        }
        self.remaining -= 1;

        // The length first, then one draw per character: the lowest bit picks the pool, the high bits the character.
        let length = self.next_below(RANDOM_TEXT_MAX_LEN + 1);
        text.clear();
        for _ in 0..length {
            let byte = if self.random.next_u64() & 1 == 0 {
                // Invariant: `next_below(128)` is below 128, so the cast keeps the value and the byte is ASCII.
                self.next_below(128) as u8
            } else {
                RANDOM_TEXT_NEAR_MISS[self.next_below(RANDOM_TEXT_NEAR_MISS.len())]
            };
            text.push(char::from(byte));
        }
        true
    }

    /// Returns a number below `bound` from the high 32 bits of the next number; `bound` is between 1 and 2^32.
    fn next_below(&mut self, bound: usize) -> usize {
        // Invariant: the high 32 bits fit `usize` on every target of the matrix (32 and 64 bits), and the remainder
        // is below `bound`.
        (self.random.next_u64() >> 32) as usize % bound
    }
}

/// Same as [`RandomText::new`].
impl Default for RandomText {
    fn default() -> Self {
        Self::new()
    }
}

// endregion: Random text
