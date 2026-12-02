// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Tests that a call with a wrong text option does not build: each snippet is compiled by `rustc` against the crate
//! this test run built, and must fail with the expected error code; a control snippet with the right option must
//! build.
//!
//! Run: `cargo test --release --test compile_fail`. A failure message carries the snippet and the whole `rustc`
//! output, so `-- --nocapture` is not needed to see why. Slower than the other card tests: each snippet starts one
//! `rustc`, and the snippets run one after the other.
//!
//! Host effect: Contained — each `rustc` is a child process the test owns, with a timeout of 60 s and a kill on
//! timeout; at most one runs at a time; it reads and writes only a fresh directory of its own under the temp directory,
//! removed afterwards. No environment variable of the test process is read or set.
//!
//! Host-only: WebAssembly cannot start a process, so the file is empty there (decision record
//! `docs/decisions/target-matrix.md`).

#![cfg(not(target_family = "wasm"))]

pub mod common;

use common::process::{self, ProcessRun};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

// region: Harness

/// Longest wait for one `rustc` run before the test kills it and fails.
const RUSTC_TIMEOUT: Duration = Duration::from_secs(60);

/// Lets one `rustc` run at a time across the test threads of this binary, so the run never starts more processes than
/// the resource budget of half the logical cores allows on any machine. A blocking hand-off by design: the waiting
/// test has nothing else to do. A poisoned lock (a test failed while holding it) still serialises, so it is taken
/// over.
static RUSTC_SLOT: Mutex<()> = Mutex::new(());

/// Numbers the snippet directories of this process, so two snippets never share one.
static SNIPPET_COUNT: AtomicUsize = AtomicUsize::new(0);

/// The triple `rustc` compiles a snippet for: the target this test binary was built for, so the crate rlib beside it
/// fits (32-bit x86 runs from a 64-bit host). `None` keeps the default of `rustc`, the host, which is right for every
/// native build; a cross-built target missing here fails with `rustc`'s own error, never silently.
const SNIPPET_TARGET: Option<&str> = if cfg!(all(target_arch = "x86", target_os = "windows", target_env = "msvc")) {
    Some("i686-pc-windows-msvc")
} else if cfg!(all(target_arch = "x86_64", target_os = "windows", target_env = "msvc")) {
    Some("x86_64-pc-windows-msvc")
} else if cfg!(all(target_arch = "x86_64", target_os = "linux", target_env = "gnu")) {
    Some("x86_64-unknown-linux-gnu")
} else {
    None
};

/// Removes the snippet directory when dropped, also when the test fails between creating and removing it.
struct SnippetDir(PathBuf);

impl Drop for SnippetDir {
    fn drop(&mut self) {
        // A failed removal leaves one small directory in the temp directory; panicking in drop would hide the test's
        // own failure, so the result is deliberately dropped.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Returns the directory of this test binary: cargo's `deps` folder, which also holds the crate rlib.
///
/// # Errors
/// A text naming the failure when the path of the test binary is unknown.
fn deps_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|error| format!("path of the test binary: {error}"))?;
    let parent = exe
        .parent()
        .ok_or_else(|| format!("no folder above {}", exe.display()))?;
    Ok(parent.to_path_buf())
}

/// Returns the newest `libnetwork_inspector_values-*.rlib` in `deps`: the crate the current cargo run built last.
///
/// # Errors
/// A text naming the failure when `deps` cannot be read or holds no crate rlib.
fn crate_rlib(deps: &Path) -> Result<PathBuf, String> {
    let entries = fs::read_dir(deps).map_err(|error| format!("read {}: {error}", deps.display()))?;
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.starts_with("libnetwork_inspector_values-") && name.ends_with(".rlib")
        })
        .max_by_key(|entry| entry.metadata().and_then(|meta| meta.modified()).ok())
        .map(|entry| entry.path())
        .ok_or_else(|| format!("no libnetwork_inspector_values-*.rlib in {}", deps.display()))
}

/// Creates a fresh, empty directory for one snippet under the temp directory, named by the test, the process id, and
/// a running number.
///
/// # Errors
/// A text naming the failure when a stale directory cannot be removed or the new one cannot be created.
fn snippet_dir() -> Result<SnippetDir, String> {
    let test = thread::current()
        .name()
        .unwrap_or("test")
        .replace(|c: char| !c.is_ascii_alphanumeric(), "_");
    let number = SNIPPET_COUNT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ni-values-compile-fail-{test}-{}-{number}", std::process::id()));
    // A directory left by an earlier process with the same id would not be fresh; remove it first.
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|error| format!("remove stale {}: {error}", dir.display()))?;
    }
    fs::create_dir_all(&dir).map_err(|error| format!("create {}: {error}", dir.display()))?;
    Ok(SnippetDir(dir))
}

/// Compiles `snippet` as a library that uses this crate and returns what `rustc` reported.
///
/// The command is `rustc --edition 2024 --crate-type lib --error-format short -L dependency=<deps> --extern
/// network_inspector_values=<rlib> src.rs`, with `--target` from [`SNIPPET_TARGET`], run inside the snippet directory
/// so its output stays there. `rustc` comes from `PATH`; under cargo that is the toolchain of the run.
///
/// # Errors
/// A text naming the failure when the crate rlib is missing, the snippet cannot be written, `rustc` cannot start, or
/// its run times out.
fn compile(snippet: &str) -> Result<ProcessRun, String> {
    let deps = deps_dir()?;
    let rlib = crate_rlib(&deps)?;
    let dir = snippet_dir()?;
    fs::write(dir.0.join("src.rs"), snippet).map_err(|error| format!("write snippet: {error}"))?;
    let mut command = Command::new("rustc");
    command
        .current_dir(&dir.0)
        .args(["--edition", "2024", "--crate-type", "lib", "--error-format", "short"])
        .arg("-L")
        .arg(format!("dependency={}", deps.display()))
        .arg("--extern")
        .arg(format!("network_inspector_values={}", rlib.display()));
    if let Some(target) = SNIPPET_TARGET {
        command.args(["--target", target]);
    }
    command.arg("src.rs");

    // One rustc at a time; the slot is held until this run has ended.
    let _slot = RUSTC_SLOT.lock().unwrap_or_else(PoisonError::into_inner);
    process::run(command, RUSTC_TIMEOUT)
}

/// Asserts that `snippet` does not build and that `rustc` names `error[{error_code}]`, for example `E0308`.
fn assert_does_not_build(snippet: &str, error_code: &str) {
    let run = compile(snippet);

    let expected = format!("error[{error_code}]");
    let outcome = run
        .as_ref()
        .map(|run| (run.status.success(), run.stderr.contains(&expected)));
    assert_eq!(
        outcome,
        Ok((false, true)),
        "(built, names {expected}) for:\n{snippet}\nrustc: {run:#?}"
    );
}

/// Asserts that `snippet` builds: `rustc` exits with 0.
fn assert_builds(snippet: &str) {
    let run = compile(snippet);

    let built = run.as_ref().map(|run| run.status.success());
    assert_eq!(built, Ok(true), "built for:\n{snippet}\nrustc: {run:#?}");
}

// endregion: Harness

// region: Option other than the letter case

/// A MAC address asked for its text with a format letter, a flag, or the timestamp options in place of the letter case
/// does not build.
// card: TEST-VALUES-HEX-OPTION-UNKNOWN
#[test]
fn mac_format_into_option_other_than_case_does_not_build() {
    let letter = "pub fn text(mac: network_inspector_values::MacAddress, b: &mut [u8]) {\n\
                  let _ = mac.format_into(b, \"D\");\n}\n";
    let flag = "pub fn text(mac: network_inspector_values::MacAddress, b: &mut [u8]) {\n\
                let _ = mac.format_into(b, true);\n}\n";
    let time_options = "use network_inspector_values::{MacAddress, TimeTextOptions};\n\
                        pub fn text(mac: MacAddress, b: &mut [u8]) {\n\
                        let _ = mac.format_into(b, TimeTextOptions::new());\n}\n";

    assert_does_not_build(letter, "E0308");
    assert_does_not_build(flag, "E0308");
    assert_does_not_build(time_options, "E0308");
}

/// An EUI-64 asked for its text with a format letter, a flag, or the timestamp options in place of the letter case
/// does not build.
// card: TEST-VALUES-HEX-OPTION-UNKNOWN
#[test]
fn eui64_format_into_option_other_than_case_does_not_build() {
    let letter = "pub fn text(eui: network_inspector_values::Eui64, b: &mut [u8]) {\n\
                  let _ = eui.format_into(b, \"D\");\n}\n";
    let flag = "pub fn text(eui: network_inspector_values::Eui64, b: &mut [u8]) {\n\
                let _ = eui.format_into(b, true);\n}\n";
    let time_options = "use network_inspector_values::{Eui64, TimeTextOptions};\n\
                        pub fn text(eui: Eui64, b: &mut [u8]) {\n\
                        let _ = eui.format_into(b, TimeTextOptions::new());\n}\n";

    assert_does_not_build(letter, "E0308");
    assert_does_not_build(flag, "E0308");
    assert_does_not_build(time_options, "E0308");
}

/// An IPv6 address asked for its text with a format letter, a flag, or the timestamp options in place of the letter
/// case does not build.
// card: TEST-VALUES-HEX-OPTION-UNKNOWN
#[test]
fn ipv6_format_into_option_other_than_case_does_not_build() {
    let letter = "pub fn text(ip: network_inspector_values::Ipv6Address, b: &mut [u8]) {\n\
                  let _ = ip.format_into(b, \"D\");\n}\n";
    let flag = "pub fn text(ip: network_inspector_values::Ipv6Address, b: &mut [u8]) {\n\
                let _ = ip.format_into(b, true);\n}\n";
    let time_options = "use network_inspector_values::{Ipv6Address, TimeTextOptions};\n\
                        pub fn text(ip: Ipv6Address, b: &mut [u8]) {\n\
                        let _ = ip.format_into(b, TimeTextOptions::new());\n}\n";

    assert_does_not_build(letter, "E0308");
    assert_does_not_build(flag, "E0308");
    assert_does_not_build(time_options, "E0308");
}

/// A UUID asked for its text with a format letter, a flag, or the timestamp options in place of the letter case does
/// not build.
// card: TEST-VALUES-HEX-OPTION-UNKNOWN
#[test]
fn uuid_format_into_option_other_than_case_does_not_build() {
    let letter = "pub fn text(uuid: network_inspector_values::Uuid, b: &mut [u8]) {\n\
                  let _ = uuid.format_into(b, \"D\");\n}\n";
    let flag = "pub fn text(uuid: network_inspector_values::Uuid, b: &mut [u8]) {\n\
                let _ = uuid.format_into(b, true);\n}\n";
    let time_options = "use network_inspector_values::{TimeTextOptions, Uuid};\n\
                        pub fn text(uuid: Uuid, b: &mut [u8]) {\n\
                        let _ = uuid.format_into(b, TimeTextOptions::new());\n}\n";

    assert_does_not_build(letter, "E0308");
    assert_does_not_build(flag, "E0308");
    assert_does_not_build(time_options, "E0308");
}

/// Control: the same calls with the letter case build, so a refusal above comes from the option, not the harness.
#[test]
fn format_into_with_letter_case_builds() {
    let snippet = "use network_inspector_values::{Eui64, HexCase, Ipv6Address, MacAddress, Uuid};\n\
                   pub fn texts(mac: MacAddress, eui: Eui64, ip: Ipv6Address, uuid: Uuid, b: &mut [u8]) {\n\
                   let _ = mac.format_into(b, HexCase::Lower);\n\
                   let _ = eui.format_into(b, HexCase::Upper);\n\
                   let _ = ip.format_into(b, HexCase::Lower);\n\
                   let _ = uuid.format_into(b, HexCase::default());\n}\n";

    assert_builds(snippet);
}

// endregion: Option other than the letter case

// region: No text option

/// An IPv4 address asked for its text in lower case does not build: its `format_into` takes no option, so the extra
/// argument is refused (`E0061`), and it has no `{:x}` form (`E0277`).
// card: TEST-VALUES-TEXT-OPTION-NONE
#[test]
fn ipv4_text_in_lower_case_does_not_build() {
    let argument = "use network_inspector_values::{HexCase, Ipv4Address};\n\
                    pub fn text(ip: Ipv4Address, b: &mut [u8]) {\n\
                    let _ = ip.format_into(b, HexCase::Lower);\n}\n";
    let lower_hex = "pub fn text(ip: network_inspector_values::Ipv4Address) -> String {\n\
                     format!(\"{ip:x}\")\n}\n";

    assert_does_not_build(argument, "E0061");
    assert_does_not_build(lower_hex, "E0277");
}

/// A timestamp asked for its text in lower case does not build: its `format_into` takes the timestamp options, not a
/// letter case (`E0308`), and it has no `{:x}` form (`E0277`).
// card: TEST-VALUES-TEXT-OPTION-NONE
#[test]
fn timestamp_text_in_lower_case_does_not_build() {
    let argument = "use network_inspector_values::{HexCase, Timestamp};\n\
                    pub fn text(t: Timestamp, b: &mut [u8]) {\n\
                    let _ = t.format_into(b, HexCase::Lower);\n}\n";
    let lower_hex = "pub fn text(t: network_inspector_values::Timestamp) -> String {\n\
                     format!(\"{t:x}\")\n}\n";

    assert_does_not_build(argument, "E0308");
    assert_does_not_build(lower_hex, "E0277");
}

/// Control: the IPv4 address without an option, the timestamp with its options, and `{}` of both build, so a refusal
/// above comes from the letter case, not the harness.
#[test]
fn ipv4_and_timestamp_text_with_their_options_build() {
    let snippet = "use network_inspector_values::{Ipv4Address, TimeTextOptions, Timestamp};\n\
                   pub fn texts(ip: Ipv4Address, t: Timestamp, b: &mut [u8]) -> String {\n\
                   let _ = ip.format_into(b);\n\
                   let _ = t.format_into(b, TimeTextOptions::new().space_separator().no_zone_mark());\n\
                   format!(\"{ip} {t}\")\n}\n";

    assert_builds(snippet);
}

// endregion: No text option
