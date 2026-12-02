<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Decision — libraries on `core`, the operating system behind the `std` feature

**Status:** accepted

**Context:** Every library shall also run as a 32-bit build, for example on microcontrollers, and as WebAssembly
([REQ-PLATFORM-TARGETS](../../spec/requirements/platform.md)). A microcontroller program has no operating system, so
Rust's standard library `std` (files, threads, clock) is missing there; only `core` exists. In the browser
(`wasm32-unknown-unknown`) reading the `std` clock aborts the program. Of the Values requirements only reading the current
time needs the operating system.

**Decision:** The Values crate is `#![no_std]` and uses only `core`. A default feature `std` links the standard library
and adds what needs the operating system: `Timestamp::now`, which exists only with `std` on a target with a clock, so
not on `wasm32-unknown-unknown`. Without the feature, or on such a target, the caller reads its own clock and builds a
timestamp from its count. Later libraries follow the same pattern where they can; where a library cannot work without
`std`, that is decided per library.

**Rejected:** `std` always — simplest, but no microcontroller target · `core` only without `now` — no switch, but the
requirement to read the current time would be retired.

**Consequences:** Every test run covers both configurations (`cargo test --workspace --release` and
`--no-default-features`), and the microcontroller build (`cargo build-mcu`) proves that the crate builds without `std`.
The `cfg` condition of `now`, [README § Usage](../../README.md#usage), and this record must say the same
([architecture § Values](../architecture.md#values), Easy to miss).

**Enforced in:** `#![no_std]` in [`crates/values/src/lib.rs`](../../crates/values/src/lib.rs), feature `std` in
[`crates/values/Cargo.toml`](../../crates/values/Cargo.toml), alias `build-mcu` in
[`.cargo/config.toml`](../../.cargo/config.toml)
