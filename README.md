<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# NetworkInspector Libraries in Rust

[![CI](https://github.com/DevAM-Tools/network-inspector-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/DevAM-Tools/network-inspector-rs/actions/workflows/ci.yml)
[![MSRV 1.85+](https://img.shields.io/badge/MSRV-1.85%2B-dea584?logo=rust&logoColor=white)](Cargo.toml)
[![no_std](https://img.shields.io/badge/no__std-core--only-blue)](docs/decisions/no-std-core.md)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen)](Cargo.toml)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-WASI%20%2B%20browser-654ff0?logo=webassembly&logoColor=white)](docs/decisions/target-matrix.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Modular Rust and WebAssembly libraries for reading network and automotive captures, dissecting frames, filtering, and
exporting results — designed so every crate can be used standalone with predictable performance and strict safety
guarantees.

## Highlights

- **Zero `unsafe` and zero panics:** library code enforces `#![forbid(unsafe_code)]` and denies `unwrap`, `expect`, and
  `panic!` via workspace lints ([`Cargo.toml`](Cargo.toml)).
- **Portable from servers to microcontrollers:** `network-inspector-values` is `#![no_std]` without `alloc` and runs
  on 64-bit, 32-bit, embedded Cortex-M, and WebAssembly (`wasm32-wasip1` and `wasm32-unknown-unknown`) targets
  ([no-std decision](docs/decisions/no-std-core.md)).
- **Zero-allocation hot paths:** binary decoding, text parsing, formatting into caller buffers, and address
  classification allocate no heap memory and run in linear time.
- **Standalone crates:** zero third-party runtime dependencies in the values foundation crate.

## Workspace crates

| Crate | Path | Purpose | Status |
|-------|------|---------|--------|
| `network-inspector-values` | [`crates/values/`](crates/values/) | Immutable network and time value types (`MacAddress`, `Eui64`, `Ipv4Address`, `Ipv6Address`, `Uuid`, `Timestamp`) | Implemented |

## Quickstart

Prerequisites: Rust **1.85** or later through `rustup`. Add the crate to your project as a path dependency:

```sh
cargo add network-inspector-values --path <path-to>/crates/values
```

Run the test suite and interactive examples from the repository root:

- **Smallest run:** `cargo test --workspace --release` → every test target ends with `test result: ok`.
- **Core values:** `cargo run --release --example values-core` → one line per value capability, ending with
  `gap 1000000 ns`.
- **Text formatting:** `cargo run --release --example values-text` → every fixture and default value as text, in both
  cases.
- **Text parsing:** `echo "ipv4 192.168.001.010" | cargo run -q --release --example values-parse` →
  `refused: input '192.168.001.010' is not a valid IPv4 address`; each stdin line `<kind> <text>` gets one answer.
- **Address classification:** `cargo run -q --release --example values-classify -- 192.168.1.10` →
  `192.168.1.10  IPv4 address  private`.

## Usage

The API reference is the rustdoc of the crate: `cargo doc --workspace --no-deps`, then open
`target/doc/network_inspector_values/index.html`. Every call that can fail returns a `Result` with one of the error types
`LengthError` (input or buffer too short), `RangeError` (integer, instant, duration, or calendar field out of range), or
`ParseError` (text is no valid value of its type).

Text: `format_into` writes the text of a value into a buffer you own and returns it as `&str`; the same bytes are its
ASCII byte form. `MAX_TEXT_LEN` sizes a buffer for any value of the type, `text_len` gives the exact length. The hex
types (`MacAddress`, `Eui64`, `Ipv6Address`, `Uuid`) take the letter case `HexCase`, upper by default; `Ipv4Address`
takes no option. `Timestamp` writes `2023-11-14T22:13:20.000000000Z` and takes `TimeTextOptions`:
`TimeTextOptions::new().space_separator()` writes a space instead of `T`, `.no_zone_mark()` leaves out the `Z`, and `{}`
writes the default. A buffer shorter than the text is refused with `LengthError` and keeps its bytes.

```rust
use network_inspector_values::{HexCase, MacAddress};

let mac = MacAddress::from_array([0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E]);
let mut buffer = [0u8; MacAddress::MAX_TEXT_LEN];
let text = mac.format_into(&mut buffer, HexCase::Lower)?; // "00:1a:2b:3c:4d:5e"
let line = format!("{mac} {mac:x} {mac:>19}"); // "00:1A:2B:3C:4D:5E 00:1a:2b:3c:4d:5e   00:1A:2B:3C:4D:5E"
```

`{}` and `{:X}` write upper case, `{:x}` lower case; width, fill, and alignment (`{mac:>19}`, `{mac:*^21}`) pad the
text. Precision, `+`, `-`, `#`, and `0` (`{mac:.3}`, `{mac:#x}`, `{mac:020}`) would change the characters, so the value
refuses them with `fmt::Error` before it writes; `format!` then panics, `write!` returns the error.

| Feature | Default | Adds |
|---------|---------|------|
| `std` | on | What needs the operating system: reading the current time, on every target with a clock. Off, the crate needs only `core` ([decision](docs/decisions/no-std-core.md)) |

## Build and test

Run every command in this folder. The aliases live in [`.cargo/config.toml`](.cargo/config.toml); the targets and why
some only build are in the [target matrix decision](docs/decisions/target-matrix.md).
<!-- Sync: .cargo/config.toml (aliases, WebAssembly runner) — this table names every alias and target there. -->

| Target | Run | Command |
|--------|-----|---------|
| Windows x64 | tests | `cargo test --workspace --release` |
| Windows 32-bit x86 | tests | `cargo test-x86` |
| Linux x64 | tests | `cargo test --workspace --release` (from WSL on Windows: `CARGO_TARGET_DIR=target/wsl cargo test --workspace --release`) |
| WebAssembly (WASI) | tests | `cargo test-wasm` |
| Both feature sets | tests | `cargo test --workspace --release --no-default-features` |
| Minimum toolchain | build | `cargo +1.85 build --workspace` |
| Browser WebAssembly, ARM64, 32-bit ARM, microcontroller, macOS | build only | `cargo build-wasm-web`, `build-arm64`, `build-armv7`, `build-mcu`, `build-macos` |
| Lint, format, docs | check | `cargo lint` · `cargo fmt --check` · `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` |

- Targets: `rustup target add i686-pc-windows-msvc wasm32-wasip1 wasm32-unknown-unknown aarch64-pc-windows-msvc
  armv7-unknown-linux-gnueabihf thumbv7em-none-eabihf x86_64-apple-darwin`, and `rustup toolchain install 1.85`.
- 32-bit x86 links with the x86 libraries of the Visual Studio C++ build tools.
- WebAssembly tests run on `wasm32-wasip1` under `wasmtime-cli` 51.0.0
  (`cargo install wasmtime-cli --version 51.0.0 --locked`).
- When running Linux tests from WSL on Windows, set `CARGO_TARGET_DIR=target/wsl` so Windows and Linux builds never
  share artifacts.
- PowerShell: set `$env:RUSTDOCFLAGS = "-D warnings"` before `cargo doc`.

## Documentation

[Architecture](docs/architecture.md) · [Concepts](docs/concepts.md) · [Domain](docs/domain/index.md) ·
[Spec](spec/index.md) · [Decisions](docs/decisions/) · [Values reference](docs/reference/values.md) ·
[Agent guide](docs/agents.md)

## License

MIT — see [LICENSE](LICENSE) in the repository root.
