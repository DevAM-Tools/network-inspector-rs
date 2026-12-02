<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Decision — which targets test and which only build

**Status:** accepted

**Context:** Every library shall build and pass its tests on x64 and ARM64, on a 32-bit target, and as WebAssembly
([REQ-PLATFORM-TARGETS](../../spec/requirements/platform.md)). A target that only builds proves that the code compiles,
not that it is right (byte order, 32-bit lengths). Local x64 workstations and standard CI runners cover Windows x64,
Windows 32-bit x86, Linux x64, macOS ARM64 (in CI), and WebAssembly (WASI); cross-compiled targets without a dedicated
runner remain build-only, accepting that those targets are not executed locally.

**Decision:**

| Target | Triple | Run |
|--------|--------|-----|
| Windows x64 | `x86_64-pc-windows-msvc` | tests, both feature sets, and a build with the minimum toolchain 1.85 |
| Windows 32-bit x86 | `i686-pc-windows-msvc` | tests |
| Linux x64 | `x86_64-unknown-linux-gnu` (native, CI, or WSL with `target/wsl`) | tests |
| macOS ARM64 | `aarch64-apple-darwin` (CI) | tests |
| WebAssembly (WASI) | `wasm32-wasip1` under `wasmtime-cli` 51.0.0 | tests |
| Browser WebAssembly | `wasm32-unknown-unknown` | library build |
| ARM64 | `aarch64-pc-windows-msvc` | library build |
| 32-bit ARM | `armv7-unknown-linux-gnueabihf` | library build |
| Microcontroller | `thumbv7em-none-eabihf`, without `std` | library build |
| macOS | `x86_64-apple-darwin` | library build |

Each local run is one command ([README § Build and test](../../README.md#build-and-test)), and GitHub Actions runs
the host, macOS ARM64, WebAssembly, cross-target, and MSRV jobs in [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml).
When running Linux tests from WSL on Windows, `CARGO_TARGET_DIR=target/wsl` keeps Windows and Linux artifacts separate. WebAssembly tests run on plain WASI because `wasmtime` 51 no longer
offers the WASI threads imports (`-S threads`): a `wasm32-wasip1-threads` test binary cannot start there. A test that
starts a thread therefore cannot run on WebAssembly, and neither can one that starts a child process. Both are left out
there, and only there: the thread cards
TEST-VALUES-TIME-NOW-THREADS, TEST-VALUES-IMMUTABLE, TEST-LIMIT-DECLARE-THREADS, TEST-LIMIT-LIVE-READ,
TEST-LIMIT-LIVE-READ-32BIT, TEST-LIMIT-WRITE-CONCURRENT, the child-process cards TEST-VALUES-STANDALONE,
TEST-VALUES-CULTURE, TEST-LIMIT-STANDALONE, and the compile-fail cards TEST-VALUES-HEX-OPTION-UNKNOWN and
TEST-VALUES-TEXT-OPTION-NONE (they run `rustc` as a child process); code tests that start a thread or child process
follow the same rule. A program without threads has no race to prove, and the child-process tests check the build, the
compiler, the examples, and the host's locale, not code that runs as WebAssembly.

**Rejected:** WebAssembly build-only — no new tool, but WebAssembly stays untested · `wasm32-wasip1-threads` under
`wasmtime run -W threads=y -S threads=y` — `wasmtime` 51 refuses `-S threads` (`the -Sthreads flag is no longer
supported`) · ARM tests now in WSL with `qemu-user` and cross linkers — all targets would run, but with more setup and
slower runs; due when a library first depends on byte order in a way only ARM shows.

**Consequences:** Windows x64, 32-bit x86, Linux x64, macOS ARM64 (CI), and WebAssembly behavior is tested; Windows
ARM64, 32-bit ARM, microcontroller, browser WebAssembly, and macOS x64 cross-targets only prove that the code compiles. Tests that need threads, child
processes, or files are not portable to WebAssembly as written. A new target is one alias in `.cargo/config.toml` and one
README row.

**Enforced in:** `[alias]` and `[target.wasm32-wasip1]` in [`.cargo/config.toml`](../../.cargo/config.toml)
