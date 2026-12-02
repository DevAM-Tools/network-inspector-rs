// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Verifies the three worked calls of `docs/agents.md` § Worked calls: the four prebuilt example programs (host-only,
//! because WebAssembly cannot start child processes) and the two Rust API snippets (all targets, WebAssembly included).
//!
//! Run: `cargo test --release`, which builds all four examples beside the tests. A filtered
//! `cargo test --release --test agents_calls` reuses the examples of an earlier unfiltered run or needs
//! `cargo build --release --examples` first (with the same `--target`).
//!
//! Host effect: Contained — four child processes of prebuilt examples the test owns, run one at a time, each with a
//! timeout of 30 s and a kill on timeout; the test starts no build, writes no files, and reads or sets no environment
//! variables.
//!
//! Sync: `docs/agents.md` § Worked calls — a changed worked call or quoted output line changes this test.

#[cfg(not(target_family = "wasm"))]
pub mod common;

use network_inspector_values::{Ipv4Address, Timestamp, Weekday};

/// Worked call 2 of `docs/agents.md`: writes an IPv4 source address into a 20-byte header and refuses a 2-byte slice.
#[test]
fn agents_worked_call_2_ipv4_header_write() {
    let source = Ipv4Address::from_bytes(&[0xC0, 0xA8, 0x01, 0x0A]).unwrap();
    let mut header = [0u8; 20];

    let written = source.write_bytes(&mut header[12..]);
    let refused = source.write_bytes(&mut header[18..]);

    assert_eq!(written, Ok(4));
    assert_eq!(header[12..16], [0xC0, 0xA8, 0x01, 0x0A]);
    assert_eq!(
        refused.map_err(|error| (error.needed(), error.available())),
        Err((4, 2))
    );
}

/// Worked call 3 of `docs/agents.md`: reads the calendar fields and weekday of `time-a` and computes a 1 ms gap.
#[test]
fn agents_worked_call_3_calendar_fields_and_gap() {
    let t = Timestamp::from_secs(1_700_000_000).unwrap();

    let fields = t.to_civil();
    let later = t.checked_add_nanos(1_000_000).unwrap();
    let gap = later.checked_nanos_since(t);

    assert_eq!((fields.year, fields.month, fields.day), (2023, 11, 14));
    assert_eq!(
        (fields.hour, fields.minute, fields.second, fields.nanosecond),
        (22, 13, 20, 0)
    );
    assert_eq!(fields.weekday(), Weekday::Tuesday);
    assert_eq!(gap, Ok(1_000_000));
}

/// Worked call 1 of `docs/agents.md`: runs the prebuilt `values-core`, `values-text`, `values-parse`, and
/// `values-classify` examples and asserts every quoted output line.
///
/// Host-only: WebAssembly cannot start child processes (decision record `docs/decisions/target-matrix.md`).
#[cfg(not(target_family = "wasm"))]
#[test]
fn agents_worked_call_1_examples_match_quoted_output() {
    use common::{artifacts, process};
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::Duration;

    let timeout = Duration::from_secs(30);
    let example_path = |name: &str| -> PathBuf { artifacts::example_binary(name).expect("prebuilt example binary") };

    // Sub-call 1a: `values-core` opening and closing lines.
    let core = process::run(Command::new(example_path("values-core")), timeout).unwrap();
    assert!(core.status.success(), "values-core failed: {}", core.stderr);
    assert!(core.stdout.starts_with("mac-a    00 1A 2B 3C 4D 5E  0x001A2B3C4D5E"));
    assert!(core.stdout.trim_end().ends_with("gap 1000000 ns"));

    // Sub-call 1b: `values-text` opening line.
    let text = process::run(Command::new(example_path("values-text")), timeout).unwrap();
    assert!(text.status.success(), "values-text failed: {}", text.stderr);
    assert!(
        text.stdout
            .starts_with("mac-a            00:1A:2B:3C:4D:5E  00:1a:2b:3c:4d:5e")
    );

    // Sub-call 1c: `values-parse` full five-line transcript.
    let parse_in = b"ipv4 192.168.1.10\nipv4 192.168.001.010\nmac 00-1A\ntime-short 2023-11-14 22:13:20\nfoo x\n";
    let parse = process::run_with_input(Command::new(example_path("values-parse")), parse_in, timeout).unwrap();
    assert!(parse.status.success(), "values-parse failed: {}", parse.stderr);
    assert_eq!(
        parse.stdout,
        "ok 192.168.1.10\n\
         refused: input '192.168.001.010' is not a valid IPv4 address\n\
         refused: input '00-1A' is not a valid MAC address\n\
         ok 2023-11-14T22:13:20.000000000Z\n\
         unknown kind\n"
    );

    // Sub-call 1d: `values-classify` broadcast MAC and refused token.
    let mut classify_cmd = Command::new(example_path("values-classify"));
    classify_cmd.args(["FF:FF:FF:FF:FF:FF", "nonsense"]);
    let classify = process::run(classify_cmd, timeout).unwrap();
    assert!(classify.status.success(), "values-classify failed: {}", classify.stderr);
    assert_eq!(
        classify.stdout,
        "FF:FF:FF:FF:FF:FF  MAC address  broadcast group locally-administered\n\
         nonsense  refused: not a MAC, EUI-64, IPv4, or IPv6 address\n"
    );
}

// region: Artifact layout

/// Removes a temporary layout directory when dropped, even when a test fails mid-run.
#[cfg(not(target_family = "wasm"))]
struct TempLayoutDir(std::path::PathBuf);

#[cfg(not(target_family = "wasm"))]
impl Drop for TempLayoutDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Creates a fresh empty directory under the temp directory for testing [`common::artifacts`].
///
/// # Errors
/// A text naming the failure when a stale directory cannot be removed or the new one cannot be created.
#[cfg(not(target_family = "wasm"))]
fn temp_layout_dir(label: &str) -> Result<TempLayoutDir, String> {
    let dir = std::env::temp_dir().join(format!("ni-values-artifacts-{label}-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|error| format!("remove stale {}: {error}", dir.display()))?;
    }
    std::fs::create_dir_all(&dir).map_err(|error| format!("create {}: {error}", dir.display()))?;
    Ok(TempLayoutDir(dir))
}

/// Infers [`common::artifacts::BuildLayout::Deps`] and [`common::artifacts::BuildLayout::BuildUnit`] for native and
/// cross-target paths, and refuses paths that match neither layout.
#[cfg(not(target_family = "wasm"))]
#[test]
fn artifacts_layout_from_exe_recognizes_deps_and_build_unit_layouts() {
    use common::artifacts::{BuildLayout, layout_from_exe};
    use std::path::PathBuf;

    let deps_exe = PathBuf::from("target")
        .join("release")
        .join("deps")
        .join("agents_calls-1234");
    let build_unit_exe = PathBuf::from("target")
        .join("i686-pc-windows-msvc")
        .join("release")
        .join("build")
        .join("network-inspector-values")
        .join("7db8c97013000d73")
        .join("out")
        .join("agents_calls-7db8c97013000d73.exe");
    let bad_exe = PathBuf::from("target")
        .join("release")
        .join("other")
        .join("agents_calls");

    assert_eq!(
        layout_from_exe(&deps_exe),
        Ok(BuildLayout::Deps {
            profile_dir: PathBuf::from("target").join("release"),
            deps_dir: PathBuf::from("target").join("release").join("deps"),
        })
    );
    assert_eq!(
        layout_from_exe(&build_unit_exe),
        Ok(BuildLayout::BuildUnit {
            profile_dir: PathBuf::from("target").join("i686-pc-windows-msvc").join("release"),
            package_build_dir: PathBuf::from("target")
                .join("i686-pc-windows-msvc")
                .join("release")
                .join("build")
                .join("network-inspector-values"),
        })
    );
    let err = layout_from_exe(&bad_exe).unwrap_err();
    assert!(err.contains("unrecognized Cargo layout"), "unexpected error: {err}");
}

/// Resolves examples and crate `.rlib` files inside a per-unit `build/<pkg>/<hash>/out/` directory tree and reports a
/// clear error when either artifact is missing.
#[cfg(not(target_family = "wasm"))]
#[test]
fn artifacts_build_unit_layout_resolves_example_and_rlib() {
    use common::artifacts::{crate_rlib_in_layout, example_in_layout, layout_from_exe};
    use std::fs;

    let root = temp_layout_dir("build-unit").unwrap();
    let profile = root.0.join("release");
    let test_exe = profile
        .join("build")
        .join("network-inspector-values")
        .join("aaaa")
        .join("out")
        .join("compile_fail-aaaa");
    let lib_out = profile
        .join("build")
        .join("network-inspector-values")
        .join("bbbb")
        .join("out");
    let examples_dir = profile.join("examples");
    fs::create_dir_all(test_exe.parent().unwrap()).unwrap();
    fs::create_dir_all(&lib_out).unwrap();
    fs::create_dir_all(&examples_dir).unwrap();

    let layout = layout_from_exe(&test_exe).unwrap();
    let missing_example = example_in_layout(&layout, "values-core").unwrap_err();
    assert!(
        missing_example.contains("values-core"),
        "unexpected error: {missing_example}"
    );
    let missing_rlib = crate_rlib_in_layout(&layout, "network_inspector_values").unwrap_err();
    assert!(
        missing_rlib.contains("libnetwork_inspector_values-*.rlib"),
        "unexpected error: {missing_rlib}"
    );

    let example_file = examples_dir.join(format!("values-core{}", std::env::consts::EXE_SUFFIX));
    let rlib_file = lib_out.join("libnetwork_inspector_values-bbbb.rlib");
    fs::write(&example_file, b"").unwrap();
    fs::write(&rlib_file, b"").unwrap();

    assert_eq!(example_in_layout(&layout, "values-core"), Ok(example_file));
    assert_eq!(crate_rlib_in_layout(&layout, "network_inspector_values"), Ok(rlib_file));
}

// endregion: Artifact layout
