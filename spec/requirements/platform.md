<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Platform

**Purpose:** State what every library of the product guarantees about the machines it runs on and the sizes it handles.
**Consumers:** every library developer and every consumer who builds for a small or an unusual target.
**Not for:** one library's own behavior; operating-system services beyond what a library needs.

A requirement of another area that cannot hold on a target named here is documented in a decision record under
[decisions](../../docs/decisions/).

### Platform

- **REQ-PLATFORM-TARGETS** — The system shall build every library and pass its tests on 64-bit targets (x64 and ARM64 on
    Windows, Linux, and macOS), on a 32-bit target, and as WebAssembly.
  - **Done when:** A developer runs the test suite of every library for x64, ARM64, a 32-bit ARM target, and a WebAssembly
    target, and every run passes; a test that cannot run on a target names the decision card that allows it.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PLATFORM-WIDE-COUNTS** — The system shall represent counts, sizes, offsets, indices, and identifiers with 64 bits, so
    that no collection, file, or identifier range stops at 2³¹ elements or 2 GiB.
  - **Done when:** A developer on a 64-bit target addresses element 3,000,000,000 of a sequence the product keeps and a byte
    offset of 5 GiB in a file the product reads, and gets the element and the byte.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PLATFORM-NO-PANIC-API** — The system shall report every expected failure and every invalid external or boundary input
    through structured failure or absence return values after entry validation, and shall not abort or crash on expected
    failures or malformed input across any public library surface.
  - **Done when:** A developer supplies malformed, truncated, out-of-range, empty, and conflicting inputs to public library
    entry points across native and WebAssembly targets and observes structured failure or absence return values with zero
    process aborts.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PLATFORM-SIMD-FALLBACK** — The system shall apply vector (SIMD) acceleration on hot paths only when the target or
    runtime CPU supports the required instruction set, and shall always provide a portable scalar fallback (including on
    WebAssembly and targets without vector support) that produces bit-for-bit identical results.
  - **Done when:** A developer executes every vector-accelerated hot-path operation (such as bulk deterministic byte
    generation, roaring bitmap container set operations, and columnar chunk scans) through both its hardware-accelerated path
    and its forced scalar fallback path on the same inputs and observes bit-for-bit identical output.
  - **State:** active · **Met:** ⬜
  - **Proof:** test
