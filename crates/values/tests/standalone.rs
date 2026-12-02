// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card test that the value library stands alone: its resolved list of normal dependencies holds the library itself
//! and nothing else, and a program that uses only it formats `mac-a`.
//!
//! The list comes from `cargo tree -p network-inspector-values -e normal --prefix none --offline`, run in the crate
//! folder through the `cargo` that runs this test: the path in the variable `CARGO` that cargo gives every test it
//! starts, only read. Run: `cargo test --release --test standalone`; slower than an in-process test, because it starts
//! one `cargo`.
//!
//! Host effect: Contained — one `cargo tree` child process the test owns, offline, with a timeout of 60 s and a kill on
//! timeout; it reads the workspace manifests and the lock file and writes nothing. No environment variable is set.
//!
//! Host-only: WebAssembly cannot start a process, so the file is empty there (decision record
//! `docs/decisions/target-matrix.md`).

#![cfg(not(target_family = "wasm"))]

pub mod common;

use common::fixtures::{MAC_A, MAC_A_TEXT};
use common::process::{self, ProcessRun};
use network_inspector_values::MacAddress;
use std::process::Command;
use std::time::Duration;

// region: Harness

/// Longest wait for the `cargo tree` run before the test kills it and fails.
const CARGO_TIMEOUT: Duration = Duration::from_secs(60);

/// Runs `cargo tree` for the normal dependencies of this crate and returns what it reported.
///
/// # Errors
/// A text naming the failure when `CARGO` is not set, `cargo` cannot start, or its run times out.
fn cargo_tree() -> Result<ProcessRun, String> {
    // Read only: cargo sets `CARGO` for every test it runs, so the list comes from the same toolchain as the build.
    let cargo = std::env::var_os("CARGO").ok_or_else(|| String::from("CARGO is not set; run through cargo test"))?;
    let mut command = Command::new(cargo);
    command.current_dir(env!("CARGO_MANIFEST_DIR")).args([
        "tree",
        "-p",
        "network-inspector-values",
        "-e",
        "normal",
        "--prefix",
        "none",
        "--offline",
    ]);
    process::run(command, CARGO_TIMEOUT)
}

// endregion: Harness

/// The normal dependency list of the value library is the one line of the library itself, so no other library of
/// the product (parse engine, limits) is pulled in; a program that references only it formats `mac-a`.
// card: TEST-VALUES-STANDALONE
#[test]
fn value_library_has_no_dependency_and_formats_mac_a() {
    let mac = MacAddress::from_array(MAC_A);

    let run = cargo_tree();
    let text = mac.to_string();

    // (built the list, its line count, the first line is the library itself)
    let list = run.as_ref().map(|run| {
        (
            run.status.success(),
            run.stdout.lines().count(),
            run.stdout.starts_with("network-inspector-values v"),
        )
    });
    let stderr = run.as_ref().map_or("", |run| run.stderr.as_str());
    assert_eq!(
        list,
        Ok((true, 1, true)),
        "cargo tree: {run:?}\nstderr of cargo:\n{stderr}"
    );
    assert_eq!(text, MAC_A_TEXT);
}
