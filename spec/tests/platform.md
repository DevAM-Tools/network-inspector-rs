<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Platform — test cards

Requirements: [platform](../requirements/platform.md).

### TEST-PLATFORM-TARGETS

- **Proves:** REQ-PLATFORM-TARGETS
- **Class:** happy
- **Layer:** integration
- **Content:** The build runs the test suite of every library for x64, ARM64, 32-bit ARM, and WebAssembly. Every suite passes on every target, and each skipped test names its decision card. Catches code that assumes 64-bit pointers or an operating system a target lacks.
- **State:** active · **Status:** ⬜

### TEST-PLATFORM-WIDE-COUNTS

- **Proves:** REQ-PLATFORM-WIDE-COUNTS
- **Class:** boundary
- **Layer:** unit
- **Content:** On a 64-bit target, each public count, index, offset, and identifier type of every library is checked for its width, and a count of 2³¹ + 1 and an offset of 2³² + 1 are passed through each public call that takes one. Every width is 64 bits and every call accepts the values. Catches a 32-bit field that wraps above 2³¹.
- **State:** active · **Status:** ⬜

### TEST-PLATFORM-WIDE-COUNTS-32BIT

- **Proves:** REQ-PLATFORM-WIDE-COUNTS, REQ-PLATFORM-TARGETS
- **Class:** boundary
- **Layer:** unit
- **Content:** On a 32-bit target, a count of 2³² + 1 is passed through the same public calls. Each call either handles it or refuses it with a failure that names the bound; none wraps to 1. Catches a narrowing conversion on 32-bit targets.
- **State:** active · **Status:** ⬜

### TEST-PLATFORM-NO-PANIC-API

- **Proves:** REQ-PLATFORM-NO-PANIC-API
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** A developer drives public parsing, limit, setting, codec, reassembly, index, and value-cache entry points with empty, truncated, out-of-range, and malformed inputs on native and WebAssembly targets. Every invalid input returns a structured failure or absence value with zero aborts. Catches unchecked indexing, overflow aborts, or exception-dependent error handling.
- **State:** active · **Status:** ⬜

### TEST-PLATFORM-SIMD-FALLBACK

- **Proves:** REQ-PLATFORM-SIMD-FALLBACK
- **Class:** happy
- **Layer:** unit
- **Content:** A developer runs every vector-accelerated hot-path kernel (bulk deterministic byte fill across lengths `0..100`, roaring bitmap bitwise/popcount and sorted intersection kernels, and columnar chunk scans) with both hardware SIMD detection enabled and the forced portable scalar fallback on identical inputs. Both paths produce bit-for-bit identical outputs on every input. Catches SIMD/scalar divergence or missing fallback builds on WebAssembly and baseline CPUs.
- **State:** active · **Status:** ⬜
