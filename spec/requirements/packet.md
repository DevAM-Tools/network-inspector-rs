<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Requirements — Packet

**Purpose:** Represent captured frames, their interface registries and optional slab buffers, effect stores for stateful replay, and parsed packets with their parse modes, plans, additional buffers, lazy field containers, observers, sealing, and recycling.
**Consumers:** Library developers capturing, parsing, and querying packets, contract authors writing protocol dissectors and capture sources, data readers inspecting packet summaries and buffers, and operators configuring interface, payload-cache, protocol-depth, and lazy-depth limits.
**Not for:** Protocol-specific dissection logic, concrete capture-file codecs, field-value encoding details (covered by Field), or columnar value caches (covered by ValueCache).

### Frames, interface registry, and frame slabs

- **REQ-PACKET-FRAME** — The system shall create immutable, thread-safe captured frames carrying a 64-bit frame identifier,
    timestamp, zero-copy payload bytes (supporting both uniquely owned byte buffers and zero-copy sub-slices of larger
    shared buffers without copying payload bytes on frame creation or cloning), link type, optional capture interface
    identifier, and owning interface-registry identity; frame creation shall refuse an interface identifier that is present
    but not registered in the given registry with an expected parse error while accepting an absent interface identifier
    without lookup, and frame equality, hashing, and ordering shall compare validity then frame identifier only.
  - **Done when:** A capture-source developer registers interface `0`, creates a frame with interface `0` and payload bytes
    observing identical zero-copy bytes and link type, attempts creation with unregistered interface `99` observing a custom
    parse error naming interface `99`, creates a frame with no interface observing success, and compares two frames with the
    same frame identifier and different payloads observing equality.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-INTERFACE-REGISTRY** — The system shall provide a thread-safe, append-only frame interface registry shared
    across stacks that registers capture sources and capture interfaces with dense 64-bit identifiers starting at `0`,
    refuses invalid interface display names (per `REQ-STACK-NAME-GRAMMAR`) and unregistered source identifiers before
    mutating state, serves wait-free O(1) lookups and consistent point-in-time snapshots of all registered sources and
    interfaces concurrently with ongoing registrations, never mutates or removes published entries, and exposes the live
    `frames.maxCachedPayload` budget (defaulting to the core default until bound by the last stack built on the registry).
  - **Done when:** Four reader threads perform lookups and snapshot iterations while two writer threads register sources and
    interfaces; every issued ID resolves forever to the exact metadata registered, blank names and unknown source IDs are
    refused, and building a stack on the registry binds its live `frames.maxCachedPayload` and `frames.maxInterfaces` holders.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-LIMIT-INTERFACES** — The system shall enforce the capture-interface limit (`frames.maxInterfaces`, default
    `1,048,576`, range `1` to the maximum finite 64-bit limit value or `off`, secure by default against memory exhaustion by
    hostile capture files full of interface blocks; developers, operators, and end users may change it;
    [core-primitives § Core limit catalog](../../docs/reference/core-primitives.md#core-limit-catalog)) on every interface
    registration using one immutable snapshot of the live limit, refusing the registration at or above the ceiling with the
    core limit hit sentence naming `frames.maxInterfaces`, the current count, and the effective ceiling while leaving earlier
    registrations intact.
  - **Done when:** An operator configures `frames.maxInterfaces` to `3`, registers three interfaces (succeeding), attempts a
    fourth registration and observes refusal naming `frames.maxInterfaces`, `3`, and `3`, then sets the limit to `off` (or
    raises it to `4`) and registers the fourth interface successfully.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-FRAME-SLAB** — The system shall provide an opt-in single-threaded sequential frame slab allocator accepting
    slab size `0` (disabled) or `1 KiB` through `16 MiB` (`1,024`–`16,777,216` bytes, refusing out-of-range sizes), handing
    out slices of fixed-size slabs for payloads up to `slab_size / 4`, rolling over to a fresh slab when remaining space is
    insufficient while keeping previously handed-out slices valid until dropped, bypassing the slab with a standalone
    allocation for frames larger than `slab_size / 4`, returning an empty slice for length `0`, and offering a zero-filled
    allocation path so callers that leave padding bytes unwritten observe deterministic zeros.
  - **Done when:** A sequential reader creates an allocator with slab size `4,096` bytes, allocates five 512-byte frames
    (served from one slab), allocates a 1,025-byte frame (bypassing to a standalone buffer without rolling over the active
    slab), allocates a 0-byte frame (empty), and verifies the zero-filled path returns all-zero bytes while out-of-range sizes
    (`512`, `16 MiB + 1`) are refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Effect store

- **REQ-PACKET-EFFECT-STORE** — The system shall provide an append-only sparse effect store keyed by `(packet_id, layer_key)`
    (both 64-bit, default chunk exponent `14` = `16,384` rows per chunk, configurable in `4..=20`) so a stateful protocol
    records its first-parse decision once during single-threaded ingest and replays it on any later parse without inspecting
    other packets or mutating protocol state; recordings shall be accepted in non-decreasing packet-identifier order (a higher
    packet identifier appends one packed row storing the first layer inline; the same packet identifier as the tail appends
    nested layers onto that row without increasing row count), shall refuse decreasing packet identifiers, duplicate
    `(packet_id, layer_key)` pairs on the same packet, invalid packet identifiers, and overlapping record or clear calls,
    shall report packed row count and the tail packet identifier (or absence when empty), and shall clear all recorded effects
    when ingest is idle.
  - **Done when:** A stateful protocol records packet `5` layer `10` (row count `1`, tail `5`), records nested layer `20` on
    packet `5` (row count still `1`), records packet `12` layer `10` (row count `2`, tail `12`), replays all three effects
    observing exact payloads and absence for missing packet or layer keys, attempts recording packet `11` or duplicate
    `(12, 10)` observing refusal, and clears the store observing count `0` and absent tail packet identifier.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-EFFECT-CONCURRENCY** — The system shall exhibit lock-free, zero-heap-allocation concurrent replay lookups on
    the effect store from any number of reader threads while single-threaded first-parse recording appends newer packets or
    nested layers to the tail packet; readers shall never observe partially constructed rows or nested layers, and clearing
    while ingest is idle shall never mix pre-clear and post-clear rows.
  - **Done when:** Four replay threads continuously query inline and nested effects for already-recorded packets while one
    ingest thread records 10,000 packets with occasional nested layers (and an allocation counter over repeated replay lookups
    reads zero); every replay of a recorded `(packet_id, layer_key)` returns the exact recorded payload.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Packet parsing, recycling, lookup, buffers, and lazy concurrency

- **REQ-PACKET-TRY-PARSE** — The system shall parse a captured frame into either a newly allocated packet or an exclusively
    owned recycled packet, validating all preconditions before mutating state (rejecting a missing stack or missing observer
    entry, and returning structured expected parse-failure codes for invalid packet ID, invalid frame, registry mismatch,
    invalid field-tree mode, cache or index stack mismatch, packet-ID gap, missing recycle target, foreign-registry recycle
    stack mismatch, unfinalized recycle, or active materializer while leaving any recycle target untouched); allow rebinding
    a recycled packet to another stack sharing the same frame interface registry; guarantee on every exit path that the packet
    is finalized, observers and value caches are detached, begun observers receive packet-end notifications, begun index
    entries are ended (or rolled back on escaping errors), and first-parse tracking completes; contain dissector, post-parser,
    observer, cache, and populator errors in a saturating thread-safe error counter and `packet.error` (reserving the last
    field slot so even a full tree records the overflow error); and expose packet summary text via unchecked display access
    (containing formatter faults) and checked summary access (reporting formatter-faulted errors).
  - **Done when:** A developer parses frames into new and recycled packets (including rebinding to a second stack on the same
    interface registry and switching Build/Skip modes), verifies every parse-failure code leaves the recycle packet unchanged,
    verifies dissector/observer faults increment the error counter and emit `packet.error` while still finalizing and closing
    observers, index, and cache, and verifies unchecked vs checked packet summary fault containment.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-FIELD-LOOKUP** — The system shall expose field inspection on a packet through root field access, field count
    (with opt-in materialization), depth-first pre-order iteration, flat storage-order iteration, first-occurrence lookup,
    and multi-occurrence continuation lookup with an opaque cursor token; when materialization is requested on a lookup miss,
    it shall expand only pending lazy containers capable of producing the requested field (including undeclared producers;
    nested lazy containers are disallowed by API design per `REQ-FIELD-WRITE-CURSOR`) without materializing
    unrelated containers; and in tree-free (`Skip`) mode
    it shall retain only the synthetic root (field count `1`, tree absent) while still executing index, value-cache, and
    observer hooks and running lazy callbacks inline only when demanded by a consumer.
  - **Done when:** A developer queries repeated fields across tunneled headers using multi-occurrence continuation lookup,
    verifies targeted materializing lookup populates only matching or undeclared pending containers while leaving unrelated
    lazy containers unpopulated, and verifies tree-free mode retains only the synthetic root (count `1`) while still notifying
    index, cache, and observers.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-BUFFERS** — The system shall maintain an ordered per-packet buffer table where index `0` is always the captured
    frame payload and indices `1..=255` hold derived or reassembled buffers bound during parsing (returning table-full past
    `255` buffers and sealed after finalization without mutating state), tracking total bound additional bytes and resetting
    additional buffers and byte count to `0` on recycle, exposing buffer count and indexed buffer access (returning absent for
    out-of-range indices), and deriving deterministic effect-store layer keys by locating a slice within packet buffers from
    index `0` upward (accepting zero-length slices of packet buffers and rejecting unrelated slices).
  - **Done when:** A protocol binds derived buffers during parsing, observes buffer `0` equals the frame payload, buffers
    `1..=n` return exact bound slices, out-of-range buffer lookup returns absent, effect-layer-key derivation locates frame
    and bound slices (preferring buffer `0` if duplicated and rejecting unrelated empty slices), table-full triggers at buffer
    `256`, sealed triggers after finalization, and recycle resets buffer count to `1` and additional bound bytes to `0`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-LAZY-CONCURRENCY** — The system shall allow lock-free concurrent read walks of a finalized packet from any
    number of threads (non-materializing reads never block) while serializing post-seal lazy materialization (full
    materialization, targeted lookups, and materializing reads) through one single writer claim per packet:
    detaching each pending populator slot before running user code so callbacks execute at most once,
    providing each populator with eager child-append access strictly under its claimed container and newly created eager
    descendants (exposing no nested lazy-container insertion, no prepend, no insert-after, and no appends outside the claim)
    alongside **read-only, non-materializing** access to the stack, packet metadata, packet buffers, and already-published
    parent/child/sibling fields (never triggering re-entrant lazy materialization), publishing lazy metadata before slot
    counts and links become visible, declining cross-packet writer waits from inside an active populator to prevent
    inter-packet deadlocks, and draining queued deferred value-cache display texts in occurrence order before and after
    observer packet-end callbacks (containing faulting deferred texts as `packet.error` and skipping them rather than caching
    the fallback marker).
  - **Done when:** Eight threads concurrently walk a finalized packet with multiple pending lazy containers (both
    non-materializing and materializing/full-materialization walks), verifying every populator runs at most once, populators
    successfully read parent/sibling fields, packet buffers, and stack metadata via the read-only non-materializing context,
    no reader observes unindexed lazy containers, post-seal callbacks cannot register nested lazy containers, prepend,
    insert-after, or append outside their claimed container, cross-packet reentrant reads do not deadlock, and deferred cache
    texts drain in occurrence order while skipping faulting formatters.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-LIMIT-PROTO-DEPTH** — The system shall enforce the protocol encapsulation nesting depth limit
    (`packet.maxProtocolDepth`, default `64`, range `4` to `256` or `off`, unit `Count`, secure by default against native
    call-stack exhaustion from deeply nested or recursive protocol encapsulation in hostile captures; developers, operators,
    and end users may change it; [core-primitives § Core limit catalog](../../docs/reference/core-primitives.md#core-limit-catalog))
    on every protocol dispatch through the stack, reading the live limit once depth reaches the catalog minimum (`4`) and
    refusing any dispatch at or above the ceiling with an expected `"stack"` parse error carrying the core limit hit sentence
    naming `packet.maxProtocolDepth`, the requested level (`depth + 1`), and the effective ceiling, while restoring caller
    depth cleanly on return or failure.
  - **Done when:** An operator configures `packet.maxProtocolDepth` to `4`, parses a frame with `4` nested protocol layers
    (succeeding with error count `0`) and a frame with `5` nested protocol layers (observing the 5th dispatch refused with a
    `"stack"` parse error naming `packet.maxProtocolDepth`, level `5`, and ceiling `4`), then sets the limit to `off` and
    parses a `70`-layer encapsulated frame without hitting the limit.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-PACKET-PERF-TARGET** — The system shall meet its recorded packet-parsing throughput target (measured by both
    peak/best run rate and upper-quantile `p25` / median with IQR across `5 × 200–400 ms` timed rounds after `2` warmup
    rounds) and bounded retained memory per kept packet across the structured Core benchmark suite
    ([benchmarks § Core benchmark suite](../../docs/reference/benchmarks.md#core-benchmark-suite)): combinatoric parsing
    (`Build`/`Skip` × `FieldObserver` × `ValueCache` × `PacketIndex` over deterministic pure and mixed corpora),
    multi-threaded parallel re-parse (`1`/`4`/`8` threads) and shared concurrent readers (`4`/`8` threads), and
    memory-retention scenarios (`mem-recycled-mixed` with `0` steady-state allocations/packet, `mem-rolling-10k`, and
    `mem-sparse-keep` without cross-packet slab pinning), with optional allocation-count and profiling modes.
  - **Done when:** A developer runs the Core-8 fast preset and multi-threaded/memory suite on deterministic corpora,
    observing peak/best and `p25`/median throughput meeting the recorded baseline, `0` steady-state allocations/packet on
    `mem-recycled-mixed`, and bounded retained bytes per kept packet without cross-packet slab pinning on `mem-sparse-keep`
    and `mem-rolling-10k`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test
