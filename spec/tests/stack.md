<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Test cards — Stack

Test content proving [stack](../requirements/stack.md). All cards are Contained and isolated for parallel execution.

### TEST-STACK-STANDALONE-TARGETS

- **Proves:** REQ-STACK-STANDALONE
- **Class:** happy
- **Layer:** integration
- **Content:** The core library manifest lists only the values, limits, and settings libraries as runtime dependencies, and a smoke harness using the public primitives builds and runs on native 64-bit, 32-bit, and WebAssembly targets with identical public signatures. Catches accidental third-party dependency drift or target-specific API splits.
- **State:** active · **Status:** ⬜

### TEST-STACK-NAME-VALID

- **Proves:** REQ-STACK-NAME-GRAMMAR
- **Class:** happy
- **Layer:** unit
- **Content:** A developer validates `ip`, `ip.src`, `tcp.flags.syn`, and `_a.b_2` as identifier names, `"Ethernet"`, `"   "`, and `"Übung 1"` as display names, `"eth0"` and `"Loopback 1"` as interface display names, and `""`, `"TCP flags & options (100%)\nLine 2"`, and `"Übersicht\r\nDetail"` as descriptions. All return true. Catches overly strict character rejection on valid identifiers, Unicode display labels, or multi-line tooltip descriptions.
- **State:** active · **Status:** ⬜

### TEST-STACK-NAME-REFUSED

- **Proves:** REQ-STACK-NAME-GRAMMAR
- **Class:** error
- **Layer:** unit
- **Content:** A developer validates `""`, `.a`, `a.`, `a..b`, `1a`, `a.1b`, `a-b`, `a b`, and Unicode letters/digits (`"ä"`, `"٣"`) as identifier names; `""`, `"a\nb"`, `"a\tb"`, `"a\0b"`, and `"a\u{0085}b"` as display names; `""`, `"   "`, and `"eth0\n"` as interface display names; and `"a\0b"`, `"a\x1Bb"`, `"a\tb"`, `"a\u{007F}b"`, and `"a\u{0085}b"` as descriptions. All return false. Catches leading/trailing dots, leading digits, Unicode identifiers, control characters, or blank interface names slipping through.
- **Out:** valid name forms (TEST-STACK-NAME-VALID)
- **State:** active · **Status:** ⬜

### TEST-STACK-NAME-NO-ALLOC

- **Proves:** REQ-STACK-NAME-GRAMMAR
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer validates 10,000 identifier, display, interface display, and long multi-line description texts in a loop (including single-character `"_"`, long dotted chains, and > 10,000-character descriptions confirming no formal length cap) while measuring heap allocations. The minimum allocation count across rounds is zero. Catches regex or temporary string allocation inside name/description validation or artificial description length caps.
- **State:** active · **Status:** ⬜

### TEST-STACK-SETTINGS-LAYOUT

- **Proves:** REQ-STACK-SETTINGS-LAYOUT
- **Class:** happy
- **Layer:** unit
- **Content:** A developer inspects the core storage layout and setting scopes and observes application folder `"NetworkInspector"`, reserved folders `["logs", "plugins", "plugins-data", "plugin-scan-cache", "host", "app", "presets"]`, lock file `".ni-settings.lock"`, ownership manifest `".ni-settings-owned"`, and scope values `Application = 0`, `Profile = 1`, `Session = 2`. Catches silent rename of on-disk bookkeeping files or scope discriminants.
- **State:** active · **Status:** ⬜

### TEST-STACK-LIMIT-POLICY-HIT

- **Proves:** REQ-STACK-LIMIT-POLICY
- **Class:** happy
- **Layer:** unit
- **Content:** A developer formats the change hint and hit sentence for `valuecache.maxRows` with event `"Recorded 1,000,001 rows"` and effective limit `1,000,000`. The change hint equals `"Change it with ni settings set valuecache.maxRows <value> or --set valuecache.maxRows=<value>."` and the hit sentence equals `"Recorded 1,000,001 rows. Limit: 1,000,000 (setting valuecache.maxRows). Change it with ni settings set valuecache.maxRows <value> or --set valuecache.maxRows=<value>."`. Catches wording or punctuation drift in limit hit diagnostics.
- **State:** active · **Status:** ⬜

### TEST-STACK-LIMIT-POLICY-BLANK

- **Proves:** REQ-STACK-LIMIT-POLICY
- **Class:** error
- **Layer:** unit
- **Content:** A developer calls hit-sentence formatting with an empty string `""` and with whitespace `"   "` as the event description. Both calls are refused as invalid input. Catches emitting malformed hit sentences without an event cause.
- **State:** active · **Status:** ⬜

### TEST-STACK-LIMIT-CATALOG-ALL

- **Proves:** REQ-STACK-LIMIT-CATALOG
- **Class:** happy
- **Layer:** unit
- **Content:** A developer inspects all ten declarations in the core limit catalog against [core-primitives § Core limit catalog](../../docs/reference/core-primitives.md#core-limit-catalog), checks duplicate-key validation passes, verifies every declaration has a finite default inside its range, allows `off`, is not read-only, and carries all seven non-empty help texts, and verifies `frames.maxInterfaces` accepts values above `2^31 - 1` up to the maximum finite 64-bit limit value. Catches missing catalog entries, duplicate keys, or 32-bit range truncation.
- **State:** active · **Status:** ⬜

### TEST-STACK-LIMIT-SET-LIVE

- **Proves:** REQ-STACK-LIMIT-CATALOG
- **Class:** concurrency
- **Layer:** integration
- **Content:** A developer reads the standalone defaults limit set (observing all ten default ceilings), creates a settings manager registering the core catalog, binds a live limit set, updates `valuecache.maxRows` to `5000` on one thread while reading its ceiling from four reader threads, and verifies readers observe `5000` while the standalone defaults remain `100,000,000`; creating a live limit set from a manager missing a key falls back to that key's immutable default. Catches stale cached ceilings, missing fallback on unregistered keys, or mutation leaking into global defaults.
- **State:** active · **Status:** ⬜

### TEST-STACK-LINK-TYPES-TABLE

- **Proves:** REQ-STACK-LINK-TYPES
- **Class:** happy
- **Layer:** unit
- **Content:** A developer checks every one of the 165 named link types in [core-primitives § Link types](../../docs/reference/core-primitives.md#link-types) for its exact numeric value and display name (including `0 -> "Null/Loopback"`, `1 -> "Ethernet (IEEE 802.3)"`, `101 -> "Raw IP"`, `252 -> "Upper PDU"`, `276 -> "Linux Cooked Capture v2"`, `301 -> "DECT NR"`). Every entry matches verbatim. Catches mismatched `LINKTYPE_*` numbers or typos in UI labels.
- **State:** active · **Status:** ⬜

### TEST-STACK-LINK-TYPES-UNKNOWN

- **Proves:** REQ-STACK-LINK-TYPES
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer constructs open link types for unknown numeric values `11`, `999`, and `65535`. Each preserves its numeric value unchanged and returns `"11"`, `"999"`, and `"65535"` as its display name without error. Catches aborting or mapping unknown capture link types to a sentinel.
- **State:** active · **Status:** ⬜

### TEST-STACK-ENDIAN-READ-SWAP

- **Proves:** REQ-STACK-ENDIAN-READ
- **Class:** happy
- **Layer:** unit
- **Content:** A developer reads big-endian and little-endian 16-, 32-, and 64-bit signed and unsigned integers (including `-1` and `-2^63`) from byte slices and conditionally byte-swaps 16-, 32-, and 64-bit signed and unsigned values with both byte-swapped and native readers, verifying exact bit patterns and zero heap allocation across a loop. Catches wrong endianness dispatch or missing signed/unsigned swap behavior.
- **State:** active · **Status:** ⬜

### TEST-STACK-ENDIAN-SHORT

- **Proves:** REQ-STACK-ENDIAN-READ
- **Class:** error
- **Layer:** unit
- **Content:** A developer calls 16-bit read on a 1-byte slice, 32-bit read on a 3-byte slice, and 64-bit read on a 7-byte slice for both big-endian and little-endian readers. Every call returns an expected short-buffer refusal without reading out of bounds. Catches aborts or out-of-bounds reads on truncated capture slices.
- **State:** active · **Status:** ⬜

### TEST-STACK-LZ4-ROUNDTRIP

- **Proves:** REQ-STACK-LZ4-CODEC
- **Class:** happy
- **Layer:** unit
- **Content:** A developer computes the worst-case compressed size bound for 1,024 bytes (`1044`), compresses a 1,024-byte repetitive pattern into a caller buffer, observes compressed length strictly below 1,024, decompresses into a 1,024-byte output buffer, and observes exact byte-for-byte equality; empty input compresses and decompresses to `0` bytes. Catches broken token, literal, or match encoding/decoding.
- **State:** active · **Status:** ⬜

### TEST-STACK-LZ4-OVERLAP-RLE

- **Proves:** REQ-STACK-LZ4-CODEC
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer decompresses crafted valid raw LZ4 blocks with overlapping back-references at `offset = 1` (single-byte RLE), `offset = 3` (3-byte periodic pattern), and `offset = 7` across match lengths > 300 bytes (requiring extended `0xFF` length bytes), decompresses a 5-byte literals-only block (`0x50, 0x01, 0x02, 0x03, 0x04, 0x05`) recovering the 5 literal bytes, computes worst-case compressed size at the exact maximum block size `0x7E000000` (succeeding with a value greater than `0x7E000000`), compresses a valid block to exact `output_len == input_len`, and compresses 11-byte vs 12-byte inputs (`11` refused without modifying a sentinel-filled output buffer). All overlapping patterns expand identically to byte-by-byte periodic copying and boundary rules hold. Catches broken doubling-copy overlap logic or off-by-one boundary checks.
- **State:** active · **Status:** ⬜

### TEST-STACK-LZ4-HOSTILE

- **Proves:** REQ-STACK-LZ4-CODEC
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** A developer passes crafted hostile LZ4 blocks to decompression: `offset = 0`, offset exceeding current output position, truncated literal length continuation, truncated literals, truncated offset, truncated match length continuation, output buffer 1 byte smaller than uncompressed length, and an `0xFF` length-continuation overflow stream; passes incompressible or repeating payloads into an undersized compression output buffer; compresses a `0x7E000001`-byte input (one byte above the maximum block size); and passes negative and `0x7E000001` sizes to worst-case compressed size computation. Every call returns an expected failure without aborting or writing past the caller buffer. Catches out-of-bounds writes, integer overflows, or decompression bombs.
- **State:** active · **Status:** ⬜

### TEST-STACK-LZ4-CONCURRENT

- **Proves:** REQ-STACK-LZ4-CODEC
- **Class:** concurrency
- **Layer:** unit
- **Content:** Four threads concurrently compress and decompress distinct 16 KiB repetitive and mixed payloads for 200 iterations each without external locking. Every round-trip matches its input byte-for-byte with zero cross-thread corruption. Catches shared mutable hash-table state between threads.
- **State:** active · **Status:** ⬜

### TEST-STACK-PRNG-DETERMINISM

- **Proves:** REQ-STACK-PRNG-SEQUENCE
- **Class:** happy
- **Layer:** unit
- **Content:** Two generators seeded with `42` produce identical 64-bit draws, 32-bit draws (top 32 bits of the 64-bit draw), 16-bit draws (top 16 bits), 8-bit draws (top 8 bits), and per-frame derived seeds for `(0x123456789ABCDEF0, 7)` matching Stafford Mix13 applied to `master ^ frame_id`; a default-initialized generator produces the exact same draws and bulk bytes as seed `0`. Catches non-determinism, wrong bit shifts on narrow draws, or stuck `(0, 0)` default state.
- **State:** active · **Status:** ⬜

### TEST-STACK-PRNG-BULK-BOUNDARY

- **Proves:** REQ-STACK-PRNG-SEQUENCE
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer fills byte buffers of lengths `0`, `1`, `7`, `8`, `31` (matching sequential 64-bit little-endian draws), `32`, `33`, `63`, `64`, and `100` (matching the 4-stream `A, B, C, D` scalar reference byte-for-byte), verifying identical output across scalar and SIMD paths and across consecutive calls. Catches SIMD/scalar divergence, endianness bugs, or uninitialized tail bytes.
- **State:** active · **Status:** ⬜

### TEST-STACK-PRNG-RANGE

- **Proves:** REQ-STACK-PRNG-SEQUENCE
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer draws bounded ranges `[5, 5)` observing `5`, `[10, 3)` observing `10`, `[-10, 10)` observing all outputs in `[-10, 10)`, and full signed 32-bit (`[-2^31, 2^31 - 1)`) and signed 64-bit bounds without arithmetic overflow. Catches overflow on full-domain range subtraction or infinite rejection loops.
- **State:** active · **Status:** ⬜

### TEST-STACK-IDS-FAMILY

- **Proves:** REQ-STACK-STRONG-IDS
- **Class:** happy
- **Layer:** unit
- **Content:** Across all eleven strong identifier spaces in [core-types § Strong identifier spaces](../../docs/reference/core-types.md#strong-identifier-spaces), a developer constructs frame and packet identifiers `0`, `42`, and `5_000_000_000` (above 32-bit max on both 64-bit and 32-bit/WebAssembly targets) directly through the public API, obtains all nine registry and schema identifiers (16-bit field IDs and 32-bit protocol, alias-group, index-group, protocol-table, heuristic-table, post-parser, frame-source, and frame-interface IDs) through core registration APIs while confirming external construction from arbitrary integers is disallowed, verifies equality, total ordering (`0 < 42`), equal hashes for equal values, decimal text `"42"`, and verifies identifier `0` is valid and distinct from an absent optional identifier. Catches 32-bit truncation on frame/packet IDs, forged external registry IDs, broken ordering/hashing, or zero-confused-with-absent bugs.
- **State:** active · **Status:** ⬜

### TEST-STACK-METADATA-IMMUTABLE

- **Proves:** REQ-STACK-METADATA-INFOS
- **Class:** happy
- **Layer:** unit
- **Content:** A developer creates a capture interface descriptor with display name `"eth0"`, link type Ethernet, and a property map containing `"snaplen" -> 65535`, then mutates the caller's map to `"snaplen" -> 0` and adds `"extra" -> 1`. The descriptor still reads `"snaplen" -> 65535` with property count `1`. A field alias group with two heterogeneous member fields preserves their exact registration order. Catches aliasing mutable caller maps or reordering alias members.
- **State:** active · **Status:** ⬜

### TEST-STACK-INTERFACE-BAD-NAME

- **Proves:** REQ-STACK-METADATA-INFOS
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to construct a capture interface descriptor with display names `""`, `"   "`, and `"eth0\n"`. Every attempt is refused with an invalid display-name registration error. Catches untrusted capture interface names containing control characters or blank text bypassing validation.
- **State:** active · **Status:** ⬜

### TEST-STACK-SOURCE-STOP-FLOW

- **Proves:** REQ-STACK-SOURCE-STOP
- **Class:** happy
- **Layer:** unit
- **Content:** A developer creates a frame source descriptor with no source instance and ID `7` observing display name `"7"` and non-stoppable state; registers a stop callback that returns `false` once then `true`, verifies a duplicate registration fails, calls stop once (still stoppable), calls stop a second time (becomes non-stoppable), and verifies clearing a registered callback makes it non-stoppable without invoking it. Catches dropping callbacks on refused stop or allowing silent overwrite of stop callbacks.
- **State:** active · **Status:** ⬜

### TEST-STACK-SOURCE-STOP-RACE

- **Proves:** REQ-STACK-SOURCE-STOP
- **Class:** concurrency
- **Layer:** unit
- **Content:** While a registered stop callback A is executing on thread 1, thread 2 clears the callback and registers a new stop callback B; callback A then returns `true`. The source descriptor remains stoppable and a subsequent stop invokes callback B. Catches unconditional clear clobbering a concurrently installed replacement callback.
- **State:** active · **Status:** ⬜

### TEST-STACK-REG-ERRORS-KINDS

- **Proves:** REQ-STACK-REG-ERRORS
- **Class:** happy
- **Layer:** unit
- **Content:** A developer constructs duplicate-name errors (unspecified holder and each of `Protocol`, `Field`, `FieldAliasGroup`), invalid identifier name error (`"1bad"`), invalid display name error (`"bad\n"`), and not-found error, verifying exact error kinds, holder kinds, stored names, and formatted messages matching [core-types § Registration errors and holder kinds](../../docs/reference/core-types.md#registration-errors-and-holder-kinds). Catches collapsed error kinds or wrong conflicting holder nouns.
- **State:** active · **Status:** ⬜

### TEST-STACK-PARSE-ERRORS-ALL

- **Proves:** REQ-STACK-PARSE-ERRORS
- **Class:** happy
- **Layer:** unit
- **Content:** A developer constructs all seven parse error kinds (including expected/actual byte counts `"Insufficient data: expected 20 bytes, got 8"` and field type mismatch `"Field type mismatch for 'ip.src': expected IPv4Address, got U64"`), verifies an empty message formats as the kind name, and measures zero heap allocations across 100,000 successful parse results. Catches missing error kinds, empty text output, or per-call allocation on the success path.
- **State:** active · **Status:** ⬜

### TEST-STACK-PARSE-ERRORS-THREAD

- **Proves:** REQ-STACK-PARSE-ERRORS
- **Class:** concurrency
- **Layer:** unit
- **Content:** Thread 1 produces a failed parse result with `InvalidData("ip", "bad ihl")` and sends it to thread 2 while thread 1 immediately produces a second different parse error `Custom("tcp", "bad flag")`. Thread 2 still reads `InvalidData("ip", "bad ihl")` intact. Catches thread-local last-error loss or overwriting across threads.
- **State:** active · **Status:** ⬜

### TEST-STACK-BUILD-DIAGNOSTICS

- **Proves:** REQ-STACK-BUILD-DIAGNOSTICS
- **Class:** happy
- **Layer:** unit
- **Content:** A developer constructs a missing-frame callback warning (`Warning`, count `0`), an unresolved field callback warning (`Warning`, count `2`), a refused-setting warning (`Warning`), and a protocol startup error (`Error`), verifying exact severities and formatted messages matching [core-types § Build diagnostics](../../docs/reference/core-types.md#build-diagnostics). Catches wrong severity classification or missing protocol/key details in build diagnostics.
- **State:** active · **Status:** ⬜

### TEST-STACK-MODES-VOCAB

- **Proves:** REQ-STACK-MODES-ERRORS
- **Class:** happy
- **Layer:** unit
- **Content:** A developer verifies all enumerated members of the field-tree mode (defaulting to build), scan mode, error-tolerance mode (defaulting to tolerant), buffer-bind failure, parse failure, frame-read error kinds (8 kinds including source-file-changed), and export error kinds (7 kinds including stack-mismatch), and constructs frame-read and export error reports with both absent and 64-bit offsets (`5_000_000_000`). Catches missing error kinds, wrong defaults, or 32-bit truncation of error indices.
- **State:** active · **Status:** ⬜

### TEST-STACK-EXPORT-NAME-VALID

- **Proves:** REQ-STACK-EXPORT-TARGET
- **Class:** happy
- **Layer:** unit
- **Content:** A developer inspects the main export entry name (main flag true, empty text `""`, display `"(main)"`, equal only to main) and validates `"packets.parquet"`, `"fields/field_12.parquet"`, `"a-b_c.0"`, device-prefix non-device names (`"nulx.parquet"`, `"com10.parquet"`, `"coma.parquet"`, `"lpt.parquet"`), and a 255-character segment via entry-name parsing (verifying equal names have equal hashes while differing from another text and main), then opens two entries simultaneously against an in-memory export target and writes to both without blocking. Catches valid relative entry names rejected, false device-name rejections, or target blocking concurrent open entries.
- **State:** active · **Status:** ⬜

### TEST-STACK-EXPORT-NAME-HOSTILE

- **Proves:** REQ-STACK-EXPORT-TARGET
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** A developer attempts to parse export entry names `""`, `"/a"`, `"a/"`, `"a//b"`, `"."`, `".."`, `"a/../b"`, `".hidden"`, `"a."`, `"a\\b"`, `"C:foo"`, `"Packets.parquet"`, `"a b"`, `"con"`, `"nul.parquet"`, `"com0.txt"`, `"lpt9.bin"`, and a 256-character segment. Every input is refused with a descriptive one-sentence problem naming the broken rule. Catches path traversal, case-insensitive collision, or Windows device-name escapes.
- **State:** active · **Status:** ⬜

### TEST-STACK-SOURCE-RANGE-CANCEL

- **Proves:** REQ-STACK-SOURCE-CONTRACTS
- **Class:** boundary
- **Layer:** unit
- **Content:** Against a minimal random-access frame source holding frames `0..10` and `20..150` using the default batch range read implementation, a developer passes a pre-populated buffer of length `130` starting at ID `0` (verifying slots `10..20` are overwritten with absent markers and found count is `120`), passes an empty buffer (returns `0`), passes an already-cancelled token (aborts before performing any read or overwriting slot `0` of a sentinel-filled buffer), triggers cancellation at item `64` (stopping before item `130` while preserving already-written slots), and requests a range starting at the largest valid frame ID (filling entries past the maximum with absent markers without overflow and never requesting out-of-range IDs). Catches stale buffer slots, overflow on ID addition, or ignoring cancellation in range reads.
- **State:** active · **Status:** ⬜

### TEST-STACK-LISTENER-EXPORTER

- **Proves:** REQ-STACK-LISTENER-EXPORTER
- **Class:** happy
- **Layer:** unit
- **Content:** A developer drives a test frame/packet listener returning false on item 3 and calls finish twice (idempotent), verifies an exporter in tolerant mode skips a bad item, increments skipped and error counts, and emits a skip notification, verifies strict mode aborts without emitting a skip notification, and verifies estimated output bytes increase monotonically in memory. Catches non-idempotent finish, skip notifications firing in strict mode, or non-monotonic byte progress.
- **State:** active · **Status:** ⬜
