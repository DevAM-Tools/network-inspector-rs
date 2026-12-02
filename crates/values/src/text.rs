// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! What every text form shares: reserving the front of a caller buffer for direct ASCII writes, viewing ASCII bytes as
//! `&str`, the 2-digit decimal lookup table, and checking `Display` formatting flags before any formatting work runs.
//!
//! Invariant: every text writer of the crate writes ASCII only, so every text is valid UTF-8 with one byte per
//! character. Nothing here allocates.
//!
//! Architecture: `docs/architecture.md` § Values.

use crate::error::LengthError;
use core::fmt;

/// Lookup table of all two-digit decimal pairs `00` through `99` (200 ASCII bytes), indexed by `value * 2`.
const DEC_PAIRS: &[u8; 200] = b"\
00010203040506070809\
10111213141516171819\
20212223242526272829\
30313233343536373839\
40414243444546474849\
50515253545556575859\
60616263646566676869\
70717273747576777879\
80818283848586878889\
90919293949596979899";

/// Returns the two ASCII decimal digits of `value % 100` from [`DEC_PAIRS`].
///
/// Cost: one table load of two bytes, no division when the caller bounds `value` below 100.
#[inline]
pub(crate) const fn dec2(value: usize) -> [u8; 2] {
    // Perf: `(value % 100) * 2` stays in `0..=198`, so both indexes are statically inside `DEC_PAIRS` with no panic.
    let offset = (value % 100) * 2;
    [DEC_PAIRS[offset], DEC_PAIRS[offset + 1]]
}

/// Reserves the first `needed` bytes of `out` for a direct ASCII write; bytes behind `needed` stay untouched.
///
/// # Errors
/// [`LengthError`] with `needed` and `available = out.len()` when `out` is shorter than `needed`; `out` is left
/// completely unchanged.
///
/// # Related
/// - [`ascii_str`] — converts the written front slice into `&str`.
/// - [`crate::bytes::write_array`] — the binary front-copy counterpart.
#[inline]
pub(crate) fn take_buffer(out: &mut [u8], needed: usize) -> Result<&mut [u8], LengthError> {
    let available = out.len();
    out.get_mut(..needed).ok_or_else(|| LengthError::new(needed, available))
}

/// Returns `bytes` as `&str`, without a copy.
///
/// Omitted validation: the caller passes ASCII only (module invariant). Bytes that are not UTF-8 would give the empty
/// text instead of a panic; no writer of the crate reaches that branch.
#[inline]
pub(crate) fn ascii_str(bytes: &[u8]) -> &str {
    // Invariant: every writer writes ASCII, so the check always succeeds; the empty fallback keeps the crate free of
    // panic and `unsafe` (`from_utf8_unchecked`) for a case that cannot happen.
    core::str::from_utf8(bytes).unwrap_or_default()
}

/// Refuses formatting flags that would change the characters of a value text, before any formatting work runs.
///
/// # Errors
/// [`fmt::Error`] when the format asks for a precision (`{:.3}`), a sign (`{:+}`, `{:-}`), the alternate form
/// (`{:#}`), or zero padding (`{:08}`). Width, fill, and alignment are accepted and applied by [`fmt::Formatter::pad`].
///
/// # Related
/// - [`take_buffer`] — reserves the caller buffer for `format_into`.
#[inline]
pub(crate) fn check_flags(formatter: &fmt::Formatter<'_>) -> fmt::Result {
    // A flag that would change the characters of the text is a text option the type does not have: refuse it before
    // formatting or writing, never ignore it. Width, fill, and alignment only pad around the text.
    if formatter.precision().is_some()
        || formatter.sign_plus()
        || formatter.sign_minus()
        || formatter.alternate()
        || formatter.sign_aware_zero_pad()
    {
        return Err(fmt::Error);
    }
    Ok(())
}

// region: Code tests

/// Code tests of the four helpers: `dec2` across every pair 00..=99 and wrap above 99, `take_buffer` for exact,
/// longer, short, and empty buffers, `ascii_str` on ASCII and invalid UTF-8, and `check_flags` on every refused flag
/// plus width, fill, and alignment padding.
#[cfg(test)]
mod tests {
    extern crate std;

    use super::{ascii_str, check_flags, dec2, take_buffer};
    use core::fmt::{self, Write};
    use std::string::String;

    /// Checks flags via [`check_flags`] and writes a fixed text via [`fmt::Formatter::pad`], as every value does.
    struct Probe(&'static str);

    impl fmt::Display for Probe {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            check_flags(formatter)?;
            formatter.pad(self.0)
        }
    }

    /// Formats `args` into a new string and returns the result of the write together with what it wrote.
    fn render(args: fmt::Arguments<'_>) -> (fmt::Result, String) {
        let mut out = String::new();
        let result = out.write_fmt(args);
        (result, out)
    }

    /// Every value 0 to 99 maps to its exact two ASCII decimal digits, and 100 wraps to `00`.
    #[test]
    fn dec2_every_pair_and_mod_100() {
        for value in 0..100_usize {
            let expected = [b'0' + (value / 10) as u8, b'0' + (value % 10) as u8];
            assert_eq!(dec2(value), expected, "value {value}");
        }
        assert_eq!(dec2(100), *b"00");
        assert_eq!(dec2(199), *b"99");
    }

    /// A buffer exactly as long as `needed` returns the whole slice for writing.
    #[test]
    fn take_buffer_exact_buffer_returns_front() {
        let mut out = [b'#'; 3];

        let front = take_buffer(&mut out, 3).unwrap();
        front.copy_from_slice(b"A:B");

        assert_eq!(out, *b"A:B");
    }

    /// A longer buffer returns only the front slice; the bytes behind it stay unchanged.
    #[test]
    fn take_buffer_longer_buffer_leaves_tail_unchanged() {
        let mut out = [b'#'; 5];

        let front = take_buffer(&mut out, 3).unwrap();
        front.copy_from_slice(b"A:B");

        assert_eq!(out, *b"A:B##");
    }

    /// A buffer one byte short is refused with both lengths and stays unchanged.
    #[test]
    fn take_buffer_one_short_returns_length_error_and_leaves_buffer_untouched() {
        let mut out = [b'#'; 2];

        let lengths = take_buffer(&mut out, 3)
            .map(|slice| slice.len())
            .map_err(|error| (error.needed(), error.available()));

        assert_eq!((lengths, out), (Err((3, 2)), *b"##"));
    }

    /// Zero bytes needed fits an empty buffer.
    #[test]
    fn take_buffer_zero_into_empty_buffer_is_empty() {
        let front = take_buffer(&mut [], 0);

        assert_eq!(front.map(|slice| slice.len()), Ok(0));
    }

    /// ASCII bytes are the same characters as `&str`.
    #[test]
    fn ascii_str_ascii_bytes_are_same_text() {
        let text = ascii_str(b"00:1A");

        assert_eq!(text, "00:1A");
    }

    /// Bytes that are not UTF-8 give the empty text instead of a panic.
    #[test]
    fn ascii_str_invalid_utf8_gives_empty_text() {
        let text = ascii_str(&[0x41, 0xFF]);

        assert_eq!(text, "");
    }

    /// Without any flag the text is written unchanged.
    #[test]
    fn display_without_flags_writes_text() {
        let written = render(format_args!("{}", Probe("A:B")));

        assert_eq!(written, (Ok(()), String::from("A:B")));
    }

    /// Precision, `+`, `-`, `#`, and `0` are each refused, and nothing is written.
    #[test]
    fn display_refused_flag_writes_nothing() {
        let probe = Probe("A:B");
        let refused = [
            ("precision", render(format_args!("{probe:.1}"))),
            ("plus", render(format_args!("{probe:+}"))),
            ("minus", render(format_args!("{probe:-}"))),
            ("alternate", render(format_args!("{probe:#}"))),
            ("zero", render(format_args!("{probe:05}"))),
        ];

        for (flag, written) in refused {
            assert_eq!(written, (Err(fmt::Error), String::new()), "{flag}");
        }
    }

    /// Width pads with spaces on the side the alignment names; the default alignment is left.
    #[test]
    fn display_width_pads_by_alignment() {
        let probe = Probe("A:B");
        let padded = [
            render(format_args!("{probe:7}")),
            render(format_args!("{probe:<7}")),
            render(format_args!("{probe:>7}")),
            render(format_args!("{probe:^7}")),
        ];

        let texts = padded.map(|(result, text)| result.map(|()| text));

        assert_eq!(
            texts,
            [
                Ok(String::from("A:B    ")),
                Ok(String::from("A:B    ")),
                Ok(String::from("    A:B")),
                Ok(String::from("  A:B  ")),
            ]
        );
    }

    /// A fill character replaces the spaces of the padding.
    #[test]
    fn display_fill_pads_with_fill_character() {
        let written = render(format_args!("{:*^8}", Probe("A:B")));

        assert_eq!(written, (Ok(()), String::from("**A:B***")));
    }

    /// A width smaller than the text, or equal to it, leaves the text unchanged: padding never cuts.
    #[test]
    fn display_width_not_above_text_length_writes_text() {
        let probe = Probe("A:B");

        let written = (render(format_args!("{probe:2}")), render(format_args!("{probe:3}")));

        let unchanged = (Ok(()), String::from("A:B"));
        assert_eq!(written, (unchanged.clone(), unchanged));
    }
}

// endregion: Code tests
