// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! What the card test files share: the fixture values of the fixture catalog, the `format_owned` helper for checking
//! `format_into` buffers, and on hosts that can start processes the routines that locate Cargo test artifacts and run
//! one child process with a timeout.

/// Host-only artifact lookup across Cargo build layouts (decision record `docs/decisions/target-matrix.md`).
#[cfg(not(target_family = "wasm"))]
pub mod artifacts;
pub mod fixtures;

/// Left out on WebAssembly, which cannot start a process (decision record `docs/decisions/target-matrix.md`).
#[cfg(not(target_family = "wasm"))]
pub mod process;

use network_inspector_values::LengthError;

/// Fill byte `#` of caller buffers in [`format_owned`]: every byte still equal to it after a format was left alone.
pub const FILL: u8 = b'#';

/// Formats into a buffer of `N` bytes filled with [`FILL`] and returns the text the call reports, as an owned copy,
/// together with the whole buffer, so a test can compare both exactly.
pub fn format_owned<const N: usize>(
    format: impl FnOnce(&mut [u8]) -> Result<&str, LengthError>,
) -> (Result<String, (usize, usize)>, [u8; N]) {
    let mut buffer = [FILL; N];
    let text = format(&mut buffer)
        .map(str::to_owned)
        .map_err(|error| (error.needed(), error.available()));
    (text, buffer)
}
