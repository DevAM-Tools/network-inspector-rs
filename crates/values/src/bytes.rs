// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Reading and writing the fixed-length binary form that every value type shares: take the first `N` bytes of an
//! untrusted byte sequence, or copy `N` bytes into the front of a caller buffer.
//!
//! Both checks happen once, before any byte moves, so a refused call reads or writes nothing. Neither allocates.

use crate::error::LengthError;

/// Takes the first `N` bytes of `bytes` as an array; ignores the rest.
///
/// `bytes` is untrusted: any length is valid input, and only its length decides the outcome.
///
/// # Errors
/// [`LengthError`] with `needed` = `N` and `available` = `bytes.len()` when fewer than `N` bytes exist.
///
/// # Related
/// - [`write_array`] — the other direction: copies an array into the front of a buffer.
/// - [`crate::MacAddress::from_bytes`] — a typical caller; each value type creates itself from the array.
#[inline]
pub(crate) fn read_array<const N: usize>(bytes: &[u8]) -> Result<[u8; N], LengthError> {
    match bytes.first_chunk::<N>() {
        Some(head) => Ok(*head),
        None => Err(LengthError::new(N, bytes.len())),
    }
}

/// Copies `source` into the first `N` bytes of `out` and returns `N`, the number of bytes written; bytes of `out`
/// behind the first `N` stay unchanged.
///
/// # Errors
/// [`LengthError`] with `needed` = `N` and `available` = `out.len()` when `out` is shorter than `N`; `out` is then left
/// unchanged, so a short buffer never holds a partial value.
///
/// # Related
/// - [`read_array`] — the other direction: takes an array from the front of a byte sequence.
#[inline]
pub(crate) fn write_array<const N: usize>(source: [u8; N], out: &mut [u8]) -> Result<usize, LengthError> {
    let available = out.len();
    let Some(head) = out.first_chunk_mut::<N>() else {
        return Err(LengthError::new(N, available));
    };
    *head = source;
    Ok(N)
}

// region: Code tests

/// Code tests of both functions: the accepted branch with exactly `N` and more bytes, the refused branch one byte
/// short and empty, and that a refused write leaves the buffer as it was.
#[cfg(test)]
mod tests {
    use super::{read_array, write_array};

    /// Exactly `N` bytes give the whole sequence as the array.
    #[test]
    fn read_array_exact_length_returns_all_bytes() {
        let bytes = [1, 2, 3];

        let array = read_array::<3>(&bytes);

        assert_eq!(array, Ok([1, 2, 3]));
    }

    /// More than `N` bytes give the first `N`; the rest is ignored.
    #[test]
    fn read_array_longer_input_returns_first_bytes() {
        let bytes = [1, 2, 3, 4, 5];

        let array = read_array::<3>(&bytes);

        assert_eq!(array, Ok([1, 2, 3]));
    }

    /// One byte too few is refused with both lengths.
    #[test]
    fn read_array_one_short_returns_length_error() {
        let bytes = [1, 2];

        let lengths = read_array::<3>(&bytes).map_err(|error| (error.needed(), error.available()));

        assert_eq!(lengths, Err((3, 2)));
    }

    /// An empty sequence is refused with zero bytes available.
    #[test]
    fn read_array_empty_returns_length_error() {
        let lengths = read_array::<3>(&[]).map_err(|error| (error.needed(), error.available()));

        assert_eq!(lengths, Err((3, 0)));
    }

    /// A buffer of exactly `N` bytes is filled completely and the count is `N`.
    #[test]
    fn write_array_exact_buffer_writes_all_and_returns_count() {
        let mut out = [0xAA; 3];

        let written = write_array([1, 2, 3], &mut out);

        assert_eq!((written, out), (Ok(3), [1, 2, 3]));
    }

    /// A longer buffer gets the array in front; the bytes behind it stay unchanged.
    #[test]
    fn write_array_longer_buffer_writes_front_only() {
        let mut out = [0xAA; 5];

        let written = write_array([1, 2, 3], &mut out);

        assert_eq!((written, out), (Ok(3), [1, 2, 3, 0xAA, 0xAA]));
    }

    /// A buffer one byte short is refused with both lengths and stays unchanged.
    #[test]
    fn write_array_one_short_returns_length_error_and_writes_nothing() {
        let mut out = [0xAA; 2];

        let lengths = write_array([1, 2, 3], &mut out).map_err(|error| (error.needed(), error.available()));

        assert_eq!((lengths, out), (Err((3, 2)), [0xAA, 0xAA]));
    }
}

// endregion: Code tests
