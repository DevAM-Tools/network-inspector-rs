<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Requirements — Stack

**Purpose:** Provide the core protocol stack infrastructure: name validation, settings layout, core trust-boundary limit catalog, link-type registry, binary/compression/PRNG primitives, strong identifiers, metadata descriptors, source/exporter/protocol contracts, dispatch tables, stack assembly, and declarative protocol authoring.
**Consumers:** Library developers assembling and querying stacks, contract authors implementing protocols, capture sources, and exporters, data readers interpreting link types and metadata, and operators configuring core limits and settings.
**Not for:** Concrete protocol dissectors, concrete capture-file readers, concrete export writers, display-filter evaluation, or user-interface presentation.

### Core primitives, layout, limits catalog, and link types

- **REQ-STACK-STANDALONE** — The system shall build and run the core stack library with no third-party runtime package
    dependencies beyond the values, limits, and settings libraries, and shall expose one uniform public API across native
    64-bit, 32-bit, and WebAssembly targets without omitting public types or signatures by target unless an approved
    decision card waives a capability.
  - **Done when:** A library developer builds the core library for native 64-bit, 32-bit, and WebAssembly targets using only
    the values, limits, and settings dependencies and compiles the same public API usage across all targets.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-NAME-GRAMMAR** — The system shall validate identifier names, display names, interface display names, and
    descriptions according to the exact rules in
    [core-primitives § Name grammars](../../docs/reference/core-primitives.md#name-grammars) (descriptions
    permit arbitrary tooltip-safe prose including line breaks, `%`, `&`, punctuation, and Unicode with no formal length limit
    while refusing all other Unicode control characters), completing in linear time without heap allocation.
  - **Done when:** A contract author validates `ip.src` (accepted), `1ip` and `ip..src` (refused as identifier names),
    `"   "` (accepted as a display name, refused as an interface display name), `"eth0"` (accepted as an interface display
    name), `"eth0\n"` (refused as both display and interface display name), and `"100% & flags\nLine 2"` (accepted as a
    description) versus `"bad\0desc"` and `"bad\x1Bdesc"` (refused as descriptions).
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-SETTINGS-LAYOUT** — The system shall provide the fixed application settings storage layout and the three
    setting scopes (`Application`, `Profile`, `Session`) specified in
    [core-primitives § Application settings storage layout and scopes](../../docs/reference/core-primitives.md#application-settings-storage-layout-and-scopes)
    so every front end reads and writes the same disk layout and names the same scopes.
  - **Done when:** A library developer inspects the core storage layout and observes application folder `NetworkInspector`,
    the seven reserved folders (`logs`, `plugins`, `plugins-data`, `plugin-scan-cache`, `host`, `app`, `presets`), lock file
    `.ni-settings.lock`, ownership manifest `.ni-settings-owned`, and setting scopes `Application` (0), `Profile` (1), and
    `Session` (2).
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-LIMIT-POLICY** — The system shall format the application limit change hint and limit hit sentence for any
    limit declaration using the exact templates in
    [core-primitives § Core limit policy](../../docs/reference/core-primitives.md#core-limit-policy), refusing an empty or
    whitespace-only event description.
  - **Done when:** An operator triggers a limit hit for key `valuecache.maxRows` with event `"Recorded 1,000,001 rows"` and
    effective limit `1,000,000` and reads `"Recorded 1,000,001 rows. Limit: 1,000,000 (setting valuecache.maxRows). Change it
    with ni settings set valuecache.maxRows <value> or --set valuecache.maxRows=<value>."`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-LIMIT-CATALOG** — The system shall publish the catalog of all ten core trust-boundary limit declarations
    with the exact keys, units, defaults, hard ranges (all finite by default, all allowing `off`, with `frames.maxInterfaces`
    allowing up to the maximum finite 64-bit limit value), and seven help texts in
    [core-primitives § Core limit catalog](../../docs/reference/core-primitives.md#core-limit-catalog), and shall provide a
    thread-safe live limit set whose holders follow a stack's settings when registered and fall back to immutable fixed
    defaults when absent or standalone.
  - **Done when:** A library developer verifies the catalog passes duplicate-key validation with 10 declarations, creates a
    standalone live limit set observing each default ceiling, and builds a stack with `valuecache.maxRows` set to `5000` and
    observes the stack's live holder immediately reporting ceiling `5000` while the standalone defaults remain `100,000,000`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-LINK-TYPES** — The system shall represent link-layer header types as open numeric identifiers matching the
    tcpdump `LINKTYPE_*` registry, providing the 165 named constants and exact display names in
    [core-primitives § Link types](../../docs/reference/core-primitives.md#link-types), preserving unknown numeric values
    without loss, and returning their invariant decimal number as the display name without failing.
  - **Done when:** A capture-reader developer inspects link type `1` and reads `"Ethernet (IEEE 802.3)"`, inspects link type
    `276` and reads `"Linux Cooked Capture v2"`, and constructs unknown link type `999` and reads `"999"` while preserving
    the numeric value `999`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-ENDIAN-READ** — The system shall read 16-, 32-, and 64-bit signed and unsigned integers in configured
    big-endian or little-endian byte order from byte slices and conditionally byte-swap already-loaded 16-, 32-, and 64-bit
    integers without heap allocation, refusing slices shorter than the requested integer width rather than reading out of
    bounds.
  - **Done when:** A capture-reader developer reads `[0x01, 0x02, 0x03, 0x04]` with a big-endian reader as `0x01020304`, with
    a little-endian reader as `0x04030201`, swaps `0x1234` when byte-swapped to `0x3412` and leaves it `0x1234` when native,
    and receives an expected short-buffer failure on a 3-byte slice for a 32-bit read.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-LZ4-CODEC** — The system shall compress and decompress raw headerless LZ4 blocks according to
    [core-formats § LZ4 raw block format](../../docs/domain/core-formats.md#lz4-raw-block-format) and
    [core-primitives § LZ4 block codec parameters](../../docs/reference/core-primitives.md#lz4-block-codec-parameters) into
    caller-supplied buffers: reporting the worst-case compressed size bound (`n + n / 255 + 16`, refusing inputs above
    `0x7E000000` bytes), returning `0` on empty input, refusing compression when input is shorter than 12 bytes, exceeds
    `0x7E000000`, does not fit in the output buffer, or produces output strictly larger than input, expanding overlapping
    back-references (`offset < match_length`) accurately on decompression, refusing any truncated, out-of-bounds,
    zero-offset, backward-out-of-range, or length-overflowing compressed block without writing past the caller buffer, and
    supporting lock-free concurrent compression and decompression across threads.
  - **Done when:** A library developer compresses a 1,024-byte repetitive block and decompresses it back byte-for-byte into a
    1,024-byte buffer, observes refusal on an 11-byte input and on incompressible data, expands an overlapping `offset = 1`
    run-length match accurately, and observes refusal without out-of-bounds writes on a crafted block with `offset = 0`,
    truncated continuation bytes, and an `0xFF` length-overflow flood.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-PRNG-SEQUENCE** — The system shall provide a deterministic non-cryptographic `xoroshiro128++` generator per
    [core-formats § xoroshiro128++, SplitMix64, and Lemire bounded range](../../docs/domain/core-formats.md#xoroshiro128-splitmix64-and-lemire-bounded-range)
    and [core-primitives § Deterministic generator parameters](../../docs/reference/core-primitives.md#deterministic-generator-parameters),
    producing identical 64/32/16/8-bit draws, unbiased `[min, max)` bounded draws (returning `min` when `min >= max`),
    per-frame derived seeds, and bit-for-bit identical bulk byte fills (auto-seeding an uninitialized zero state as seed `0`)
    across all CPU architectures, vector instruction sets, and WebAssembly targets for the same seed.
  - **Done when:** A synthetic-source developer seeds two generators with `42`, draws 64-, 32-, 16-, and 8-bit values,
    draws bounded range `[5, 5)` observing `5` and `[10, 3)` observing `10`, fills 15-byte and 100-byte buffers observing
    identical bytes across runs and scalar vs vector paths, and observes a default-initialized generator producing the exact
    same sequence as seed `0`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Identifiers, metadata descriptors, errors, and modes

- **REQ-STACK-STRONG-IDS** — The system shall provide eleven distinct, strongly typed, dense zero-based identifier spaces
    sharing one uniform value-type interface (value equality, total ordering, hashing, invariant decimal formatting, raw
    numeric inspection, and an explicit absence representation distinct from identifier `0`;
    [core-types § Strong identifier spaces](../../docs/reference/core-types.md#strong-identifier-spaces)): frame and packet
    identifiers shall always be 64 bits wide on every target (including 32-bit and WebAssembly, `REQ-PLATFORM-WIDE-COUNTS`)
    and shall be publicly constructible by external callers so consumers can address arbitrary frame or packet numbers; the
    remaining nine registry and schema identifiers (16-bit field identifiers and 32-bit protocol, field alias group, index
    group, protocol table, heuristic protocol table, post-parser, frame source, and frame interface identifiers, with
    per-packet field slot indices fixed at 16 bits for up to `65,534` fields per packet) shall be
    constructible only inside the core library so external callers cannot forge arbitrary integers into registry handles.
  - **Done when:** A developer constructs frame and packet identifiers above `2^31` (e.g., `5_000_000_000`) directly from
    outside the core library, obtains all nine registry and schema identifiers through core registration APIs while confirming
    external construction from raw integers is disallowed, verifies distinct spaces cannot be implicitly mixed, verifies
    identifier `0` is valid and distinct from absence, and observes consistent equality, ordering, hashing, and decimal text
    `"42"` for identifier `42`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-METADATA-INFOS** — The system shall expose immutable, thread-safe metadata descriptors for protocols, fields,
    field alias groups (preserving member field registration order and allowing heterogeneous member field types), index
    groups, protocol tables, heuristic protocol tables, post-parsers (ordered by ascending priority with registration ID as
    tie-breaker), and capture interfaces (validating the interface display name and any present optional description against
    `REQ-STACK-NAME-GRAMMAR` and storing a frozen defensive copy of caller-supplied metadata properties), per
    [core-types § Metadata descriptors](../../docs/reference/core-types.md#metadata-descriptors).
  - **Done when:** A developer constructs a capture interface descriptor with name `"eth0"` and a mutable property map, then
    mutates the original map and observes the descriptor's properties unchanged; passing a blank name `"   "` is refused as
    an invalid display name; inspecting a field alias group returns its member field IDs in registration order.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-SOURCE-STOP** — The system shall represent registered frame source metadata with a display name falling back
    to the decimal source identifier when no source name exists, and a thread-safe single-slot stop callback that refuses
    duplicate registration, supports clearing without invocation, treats stopping an unregistrable source as a no-op, invokes
    the callback without holding internal locks, retains the callback for retry when it returns false, and clears the slot
    when it returns true only if no newer registration replaced it.
  - **Done when:** A developer registers a stop callback on a source descriptor, observes a second registration refused,
    invokes stop while the callback returns false and observes the source remains stoppable, invokes stop again returning
    true and observes the source becomes non-stoppable, and verifies a concurrent re-registration during an in-flight stop is
    not cleared by the finishing first callback.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-REG-ERRORS** — The system shall report stack registration failures as structured errors distinguishing
    duplicate names (reporting the conflicting holder kind — protocol, field, field alias group, or unspecified — across the
    shared protocol/field/alias namespace), invalid identifier names, invalid display names, and missing referenced entities,
    per [core-types § Registration errors and holder kinds](../../docs/reference/core-types.md#registration-errors-and-holder-kinds).
  - **Done when:** A developer triggers a duplicate name collision where a field collides with an existing protocol `"ip"`
    and observes the duplicate-name error naming `"ip"` and holder kind `Protocol`, and triggers invalid identifier, invalid
    display name, and not-found errors observing each distinct error kind and detail text.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-PARSE-ERRORS** — The system shall report protocol dissection failures as structured error values
    covering all seven error kinds (`InsufficientData`, `InvalidData`, `Custom`, `InternalError`, `FieldAppendFailed`,
    `FieldTypeMismatch`, `ProtocolTableMissing`), optional protocol name, and detail message (falling back to the kind name
    when empty) per [core-types § Parse error kinds and standard messages](../../docs/reference/core-types.md#parse-error-kinds-and-standard-messages),
    with zero heap allocation on successful parses and safe value propagation across threads without thread-local error
    corruption.
  - **Done when:** A protocol author constructs each of the seven parse error kinds (including expected/actual byte counts
    and expected/actual field types), transfers a failed result to another thread and reads identical kind, protocol name,
    and text, observes an empty detail message formatting as the kind name, and measures zero heap allocations across
    1,000,000 successful parse results.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-BUILD-DIAGNOSTICS** — The system shall represent non-fatal stack-build diagnostics with severity (`Warning`
    or `Error`) covering unresolved deferred callbacks (for protocols, fields, protocol tables, and missing required `frame`
    protocol with callback count `0`), refused stored settings falling back to effective defaults, and isolated per-protocol
    startup errors, formatted per [core-types § Build diagnostics](../../docs/reference/core-types.md#build-diagnostics).
  - **Done when:** A developer inspects a missing-frame callback warning (severity `Warning`, count `0`, text naming
    `"frame"`), an unresolved field callback warning (severity `Warning`, count `2`), a refused-setting warning (severity
    `Warning`), and a protocol startup error (severity `Error`, text naming the protocol and failure reason).
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-MODES-ERRORS** — The system shall provide the closed mode, failure, and recoverable-error vocabularies shared
    by capture sources, exporters, and packet parsing (field-tree mode, scan mode, error-tolerance mode, buffer-bind failure,
    parse failure, frame-read error kinds with optional 64-bit frame index and file offset, and export error kinds including
    stack mismatch with optional 64-bit item index) per
    [core-types § Modes, buffer-bind, parse-precondition, and source/export error vocabularies](../../docs/reference/core-types.md#modes-buffer-bind-parse-precondition-and-sourceexport-error-vocabularies).
  - **Done when:** A developer inspects all values of each mode and failure vocabulary, constructs frame-read and export
    error reports with both absent and 64-bit offsets/indices, and verifies error tolerance defaults to tolerant and
    field-tree mode defaults to building the tree.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Source, listener, and export contracts

- **REQ-STACK-EXPORT-TARGET** — The system shall validate export entry names (`Main` or `/`-separated lower-case ASCII
    segments of 1–255 characters `[a-z0-9_.-]` with no empty segment, no leading or trailing dot, and no Windows device stem
    `con`/`prn`/`aux`/`nul`/`com0`–`com9`/`lpt0`–`lpt9` on any OS;
    [core-frames-contracts § Export entry name grammar](../../docs/reference/core-frames-contracts.md#export-entry-name-grammar))
    and define a host export-target contract that opens write-only, non-seekable streams by entry name without thread
    affinity, reports expected open failures with a one-sentence reason instead of aborting, and never blocks waiting for
    previously opened entries to close.
  - **Done when:** An exporter author constructs `Main` (text `""`, display `"(main)"`) and `"fields/field_12.parquet"`
    (accepted), observes refusal with a clear reason on `""`, `"../a"`, `"a//b"`, `"A.csv"`, `"a."`, `"nul.parquet"`, and a
    256-character segment, and opens two concurrent write-only streams on an in-memory export target without deadlock.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-SOURCE-CONTRACTS** — The system shall define the pull-based frame-source contract family (single-threaded
    start-once and next-frame pull, thread-safe running state and monotonic 64-bit statistics with saturating skip/error
    counts, optional thread-safe single-frame and batch random access writing every caller slot and polling cancellation
    before the first ID and at least once per 64 IDs, configurable error tolerance stopping after frames preceding the first
    recoverable error in strict mode while preserving random access, and file-source options preserving distinct absent
    preload budget for never-preload vs finite byte budget) per
    [core-frames-contracts § Source, listener, and exporter contract summary](../../docs/reference/core-frames-contracts.md#source-listener-and-exporter-contract-summary).
  - **Done when:** A capture-source author implements a random-access error-tolerant frame source, calls batch random access
    across 130 IDs with a pre-filled caller buffer observing stale entries overwritten with absent markers and cancellation
    honored within 64 IDs, and verifies strict mode yields all frames before the first corrupt record before returning
    exhausted while single-frame random access still returns earlier frames.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-LISTENER-EXPORTER** — The system shall define the single-threaded push listener, parse-demand, and exporter
    contract family: frame and packet listeners returning false to unsubscribe with idempotent finish notifications,
    parse-demand sources declaring a stable demand (defaulting to full field tree for packet listeners and frames-only for
    frame listeners), exporter 64-bit statistics with saturating skip/error counts, monotonic in-memory estimated output byte
    counts without filesystem probing, and configurable exporter error tolerance (tolerant skips and notifies item-skipped;
    strict aborts without item-skipped; fatal I/O aborts in both modes) per
    [core-frames-contracts § Source, listener, and exporter contract summary](../../docs/reference/core-frames-contracts.md#source-listener-and-exporter-contract-summary).
  - **Done when:** A developer implements a packet listener returning false on the third packet, observes the finish callback
    called once (and tolerated on a second call), verifies estimated output bytes increase monotonically in memory without
    disk access, and verifies strict mode aborts on the first recoverable export error without emitting a skip notification.
  - **State:** active · **Met:** ⬜
  - **Proof:** test
