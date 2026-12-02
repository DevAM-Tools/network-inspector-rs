// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card test that the text forms do not follow the language, region, or number format a program is set to: the example
//! `values-parse` reads the six fixture texts and writes each parsed value back as text, once without a setting, once
//! set to German, and once to Arabic, and all three answers are the same.
//!
//! Each run starts the example program that the same `cargo test` built: `examples/values-parse` (with the executable
//! suffix of the target) in the profile folder, the parent of the `deps` folder that holds this test binary. The
//! example writes each text form with `format_into`, so one answer line shows the character and the byte form at once.
//!
//! Run: `cargo test --release`, which builds every example of the package beside the tests. A filtered
//! `cargo test --release --test culture` builds only the library and this test, not the example: it reuses the
//! example of an earlier unfiltered run, or needs `cargo build --release --example values-parse` first (with the same
//! `--target`); a missing example fails the test with its path and that command. A filtered run after a change of the
//! library tests the example of the earlier build, so run unfiltered to test a change.
//!
//! Host effect: Contained — three child processes of the prebuilt example the test owns, one at a time, each with a
//! timeout of 30 s and a kill on timeout; the test starts no build and neither it nor the example writes a file.
//! The language settings `LANG` and `LC_ALL` are given only to the child, through `Command::env`; no environment
//! variable of the test process is read or set.
//!
//! Host-only: WebAssembly cannot start a process, so the file is empty there (decision record
//! `docs/decisions/target-matrix.md`).

#![cfg(not(target_family = "wasm"))]

pub mod common;

use common::fixtures::{EUI_A_TEXT, IPV4_A_TEXT, IPV6_DOC_TEXT, MAC_A_TEXT, TIME_A_TEXT, UUID_A_TEXT};
use common::process::{self, ProcessRun};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

// region: Harness

/// Longest wait for one run of the example before the test kills it and fails; the example answers six lines and
/// ends, far below this on any machine.
const EXAMPLE_TIMEOUT: Duration = Duration::from_secs(30);

/// The input lines of every run: the kind word and the text of `mac-a`, `eui-a`, `ipv4-a`, `ipv6-doc`, `uuid-a`, and
/// `time-a`.
///
/// Sync: `examples/values-parse.rs` — the kind words of its input lines.
const KINDS_AND_TEXTS: [(&str, &str); 6] = [
    ("mac", MAC_A_TEXT),
    ("eui64", EUI_A_TEXT),
    ("ipv4", IPV4_A_TEXT),
    ("ipv6", IPV6_DOC_TEXT),
    ("uuid", UUID_A_TEXT),
    ("time", TIME_A_TEXT),
];

/// The language settings of the runs: none, German (Germany), and Arabic (Saudi Arabia), each set through both `LANG`
/// and `LC_ALL`, the variables that choose the language, region, and number format of a program on Linux and macOS.
const LOCALES: [Option<&str>; 3] = [None, Some("de_DE.UTF-8"), Some("ar_SA.UTF-8")];

/// Returns the path of the example `values-parse` that `cargo test` built for this test run: the folder above `deps`
/// (the folder of this test binary), then `examples`, then `values-parse` with the executable suffix of the target.
///
/// # Errors
/// A text naming the failure when the path of the test binary is unknown or has no folder two levels up, or when no
/// example program lies at the path; the last names the path and the command that builds it.
fn example_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|error| format!("path of the test binary: {error}"))?;
    let profile = exe
        .parent()
        .and_then(|deps| deps.parent())
        .ok_or_else(|| format!("no profile folder two levels above {}", exe.display()))?;
    let example = profile
        .join("examples")
        .join(format!("values-parse{}", std::env::consts::EXE_SUFFIX));
    if example.is_file() {
        Ok(example)
    } else {
        Err(format!(
            "no example program at {}; build it with `cargo test --release` (unfiltered) or \
             `cargo build --release --example values-parse` (with the same --target)",
            example.display()
        ))
    }
}

/// Runs the example `values-parse` with `input` on stdin and, for `locale` `Some`, `LANG` and `LC_ALL` set to it in
/// the child's own environment; returns what it reported.
///
/// # Errors
/// A text naming the failure when the example program is missing or cannot start, stdin cannot be written, or its run
/// times out.
fn run_example(input: &str, locale: Option<&str>) -> Result<ProcessRun, String> {
    let mut command = Command::new(example_path()?);
    if let Some(locale) = locale {
        // The setting goes only to the child, never to the environment of this process.
        command.env("LANG", locale).env("LC_ALL", locale);
    }
    process::run_with_input(command, input.as_bytes(), EXAMPLE_TIMEOUT)
}

// endregion: Harness

/// The six fixture texts parsed and written back by a program set to German and by one set to Arabic give the same
/// answers as a program without a setting, and each answer is `ok` and the fixture text itself: no decimal separator,
/// digit shape, or calendar comes from the setting, in the text form or in the parsed value.
// card: TEST-VALUES-CULTURE
#[test]
fn parse_and_format_of_six_fixtures_ignore_german_and_arabic_settings() {
    let input: String = KINDS_AND_TEXTS
        .iter()
        .map(|(kind, text)| format!("{kind} {text}\n"))
        .collect();
    let expected: String = KINDS_AND_TEXTS.iter().map(|(_, text)| format!("ok {text}\n")).collect();

    let runs = LOCALES.map(|locale| run_example(&input, locale));

    // Per run: (exit success, stdout); stderr only for the failure message.
    let answers = runs.each_ref().map(|run| {
        run.as_ref()
            .map(|run| (run.status.success(), run.stdout.clone()))
            .map_err(String::as_str)
    });
    let stderr = runs
        .each_ref()
        .map(|run| run.as_ref().map_or("", |run| run.stderr.as_str()));
    let expected_answer: Result<(bool, String), &str> = Ok((true, expected));
    assert_eq!(
        answers,
        [expected_answer.clone(), expected_answer.clone(), expected_answer],
        "runs (no setting, de_DE, ar_SA): {runs:?}\nstderr of each:\n{stderr:?}"
    );
}
