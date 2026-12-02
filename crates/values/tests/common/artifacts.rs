// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Locates prebuilt example binaries and crate `.rlib` archives from the path of the running test executable across
//! both Cargo build-directory layouts: the flat `<profile>/deps/<bin>` layout and the per-unit
//! `<profile>/build/<package>/<hash>/out/<bin>` layout.
//!
//! Host effect: Contained — reads only the current executable path and directory entries under Cargo's target folder;
//! writes no files and reads or sets no environment variables.
//!
//! Host-only: WebAssembly cannot inspect host build directories or start child processes (decision record
//! `docs/decisions/target-matrix.md`).

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Cargo target layout inferred from the path of the running test executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildLayout {
    /// Flat dependency layout: `<profile>/deps/<bin>`.
    Deps {
        /// Profile output directory (`target/<triple?>/<profile>`), parent of `examples/`.
        profile_dir: PathBuf,
        /// Dependency directory (`<profile>/deps`) holding compiled `.rlib` archives.
        deps_dir: PathBuf,
    },
    /// Per-unit build-directory layout: `<profile>/build/<package>/<unit-hash>/out/<bin>`.
    BuildUnit {
        /// Profile output directory (`target/<triple?>/<profile>`), parent of `examples/`.
        profile_dir: PathBuf,
        /// Package build directory (`<profile>/build/<package>`) whose `<unit-hash>/out/` folders hold unit outputs.
        package_build_dir: PathBuf,
    },
}

impl BuildLayout {
    /// Returns the profile directory (`target/<triple?>/<profile>`) holding uplifted `examples/`.
    #[must_use]
    pub fn profile_dir(&self) -> &Path {
        match self {
            Self::Deps { profile_dir, .. } | Self::BuildUnit { profile_dir, .. } => profile_dir,
        }
    }
}

/// Infers the Cargo [`BuildLayout`] from `exe`, the path of a Cargo-built test executable.
///
/// Recognizes `<profile>/deps/<bin>` and `<profile>/build/<package>/<unit-hash>/out/<bin>`.
///
/// # Errors
/// A text naming `exe` when its parent folders match neither supported Cargo layout.
pub fn layout_from_exe(exe: &Path) -> Result<BuildLayout, String> {
    let exe_dir = exe
        .parent()
        .ok_or_else(|| format!("no folder above {}", exe.display()))?;

    // Flat `<profile>/deps/<bin>` layout.
    if exe_dir.file_name() == Some(OsStr::new("deps")) {
        let profile_dir = exe_dir
            .parent()
            .ok_or_else(|| format!("no profile folder above {}", exe_dir.display()))?;
        return Ok(BuildLayout::Deps {
            profile_dir: profile_dir.to_path_buf(),
            deps_dir: exe_dir.to_path_buf(),
        });
    }

    // Per-unit `<profile>/build/<package>/<unit-hash>/out/<bin>` layout.
    if exe_dir.file_name() == Some(OsStr::new("out")) {
        if let Some(build_unit) = parse_build_unit_layout(exe_dir) {
            return Ok(build_unit);
        }
    }

    Err(format!(
        "unrecognized Cargo layout for test binary {}; expected `<profile>/deps/<bin>` or \
         `<profile>/build/<package>/<hash>/out/<bin>`",
        exe.display()
    ))
}

/// Parses `<profile>/build/<package>/<unit-hash>/out` into [`BuildLayout::BuildUnit`], returning `None` when the
/// ancestor chain does not match.
fn parse_build_unit_layout(out_dir: &Path) -> Option<BuildLayout> {
    let unit_dir = out_dir.parent()?;
    let package_build_dir = unit_dir.parent()?;
    let build_dir = package_build_dir.parent()?;
    if build_dir.file_name() != Some(OsStr::new("build")) {
        return None;
    }
    let profile_dir = build_dir.parent()?;
    Some(BuildLayout::BuildUnit {
        profile_dir: profile_dir.to_path_buf(),
        package_build_dir: package_build_dir.to_path_buf(),
    })
}

/// Returns the path of the prebuilt example `name` built beside the current test binary.
///
/// # Errors
/// A text naming the failure when the test executable path or Cargo layout cannot be resolved, or when no example
/// binary exists at `<profile>/examples/{name}{EXE_SUFFIX}`.
pub fn example_binary(name: &str) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|error| format!("path of the test binary: {error}"))?;
    let layout = layout_from_exe(&exe)?;
    example_in_layout(&layout, name)
}

/// Resolves the prebuilt example `name` inside `layout` under `<profile>/examples/`.
///
/// # Errors
/// A text naming the expected path and the build command when no file exists there.
pub fn example_in_layout(layout: &BuildLayout, name: &str) -> Result<PathBuf, String> {
    let example = layout
        .profile_dir()
        .join("examples")
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    if example.is_file() {
        Ok(example)
    } else {
        Err(format!(
            "example `{name}` not found at {}; build it with `cargo test --release` (unfiltered) or \
             `cargo build --release --example {name}` (with the same --target)",
            example.display()
        ))
    }
}

/// Returns the newest compiled `lib{crate_name}-*.rlib` (or `lib{crate_name}.rlib`) archive in the current Cargo
/// build layout.
///
/// # Errors
/// A text naming the failure when the test executable path or Cargo layout cannot be resolved, or when no matching
/// `.rlib` exists in the layout's artifact folders.
pub fn crate_rlib(crate_name: &str) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|error| format!("path of the test binary: {error}"))?;
    let layout = layout_from_exe(&exe)?;
    crate_rlib_in_layout(&layout, crate_name)
}

/// Searches `layout` for the newest `lib{crate_name}-*.rlib` (or `lib{crate_name}.rlib`) archive.
///
/// For [`BuildLayout::Deps`], searches `deps_dir`. For [`BuildLayout::BuildUnit`], searches every `<unit>/out/` and
/// `<unit>/` directory under `package_build_dir`, and also `<profile>/deps` when present.
///
/// # Errors
/// A text naming the searched folder when it cannot be read or contains no matching `.rlib`.
pub fn crate_rlib_in_layout(layout: &BuildLayout, crate_name: &str) -> Result<PathBuf, String> {
    let mut best: Option<(Option<SystemTime>, PathBuf)> = None;
    let search_root: &Path = match layout {
        BuildLayout::Deps { deps_dir, .. } => {
            collect_matching_rlibs(deps_dir, crate_name, &mut best)?;
            deps_dir
        }
        BuildLayout::BuildUnit {
            profile_dir,
            package_build_dir,
        } => {
            let units = fs::read_dir(package_build_dir)
                .map_err(|error| format!("read {}: {error}", package_build_dir.display()))?;
            for entry in units.filter_map(Result::ok) {
                let unit_path = entry.path();
                if !unit_path.is_dir() {
                    continue;
                }
                let out_dir = unit_path.join("out");
                if out_dir.is_dir() {
                    collect_matching_rlibs(&out_dir, crate_name, &mut best)?;
                }
                collect_matching_rlibs(&unit_path, crate_name, &mut best)?;
            }
            let legacy_deps = profile_dir.join("deps");
            if legacy_deps.is_dir() {
                collect_matching_rlibs(&legacy_deps, crate_name, &mut best)?;
            }
            package_build_dir
        }
    };

    best.map(|(_, path)| path)
        .ok_or_else(|| format!("no lib{crate_name}-*.rlib in {}", search_root.display()))
}

/// Inspects direct file entries of `dir` and records the newest matching `.rlib` for `crate_name` into `best`.
///
/// # Errors
/// A text naming `dir` when it cannot be read.
fn collect_matching_rlibs(
    dir: &Path,
    crate_name: &str,
    best: &mut Option<(Option<SystemTime>, PathBuf)>,
) -> Result<(), String> {
    let exact = format!("lib{crate_name}.rlib");
    let hashed_prefix = format!("lib{crate_name}-");
    let entries = fs::read_dir(dir).map_err(|error| format!("read {}: {error}", dir.display()))?;
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let matches = name == exact || (name.starts_with(&hashed_prefix) && name.ends_with(".rlib"));
        if !matches {
            continue;
        }
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let modified = entry.metadata().and_then(|meta| meta.modified()).ok();
        let replace = match best {
            None => true,
            Some((best_modified, _)) => modified > *best_modified,
        };
        if replace {
            *best = Some((modified, path));
        }
    }
    Ok(())
}
