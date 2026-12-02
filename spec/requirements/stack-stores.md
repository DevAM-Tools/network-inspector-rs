<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Requirements — Stack (chunked stores, 2Q cache, and slab allocator)

**Purpose:** Provide lock-free grow-only and append-only chunked storage building blocks, a weight-bounded scan-resistant two-queue cache, and a reusable bump-allocating slab allocator for capture caches, columnar value series, frame slabs, and protocol state.
**Consumers:** Library developers storing dense or append-only sequences read concurrently across threads, caching weighted entries without scan pollution, and carving contiguous regions from shared slabs without per-item heap allocation, and contract authors implementing capture sources and stateful components.
**Not for:** Protocol-specific effect replay (covered by Packet), roaring presence bitmaps (covered by Index), per-packet field storage (covered by Field), or columnar value-cache queries (covered by ValueCache).

### Chunked outer table and lock-free chunked stores

- **REQ-STACK-CHUNKED-OUTER** — The system shall provide a chunked outer table configured by a chunk exponent in `4..=20`
    (`16` to `1,048,576` slots per inner chunk, refusing exponents outside `4..=20`), exposing the chunk exponent, chunk size
    (`2^shift`), slot mask (`chunk_size - 1`), and index decomposition into `(chunk_index, slot_index)`; lock-free chunk
    reads shall return absent for negative or unallocated indices, on-demand chunk allocation shall invoke the caller's chunk
    factory at most once per absent chunk while refusing out-of-range chunk indices and overlapping allocation or clear calls,
    and clear shall drop all installed chunks.
  - **Done when:** A developer creates an outer table with shift `4` (chunk size `16`, mask `15`), decomposes index `35` into
    `(2, 3)`, reads chunk `2` as absent, allocates chunk `2` once (second call returns the same chunk without calling the
    factory), observes refusal for shift `3`, shift `21`, or negative chunk index, and observes chunk `2` absent after clear.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-CHUNKED-STORE** — The system shall provide single-writer, multi-reader dense grow-only and packed append-only
    chunked stores parameterized by chunk exponent (`4..=20`) and an optional unset sentinel (defaulting to the element type's
    default value); both stores shall append single entries and atomic multi-entry ranges (empty range is a no-op; readers see
    all or none of an appended range) without moving previously stored chunks and shall clear all entries into a fresh
    generation; the dense store shall support indexed reads (returning absence or the unset sentinel for invalid, unpublished,
    or unallocated indices), contiguous range reads into a caller buffer (padding leading negative indices with absence and
    stopping cleanly without overflow), and published-chunk slice reads clipped to the lesser of a caller committed count and
    the store count; the packed store shall support in-place borrowing of published entries without copying,
    generation-consistent copy reads that return absent if cleared concurrently, and allocation-free binary search over
    entries appended in strictly ascending 64-bit sort-key order (returning absent if not found or cleared concurrently).
  - **Done when:** A developer appends single items and a multi-chunk range to both stores, reads published chunks clipped to
    a lower committed count, performs a range read starting at `-2` observing two leading absent slots followed by elements
    `0..`, binary-searches ascending sort keys observing exact indices and absent for missing keys, and clears both stores
    observing count `0` and previously valid indices returning absent.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-CHUNKED-CONCURRENCY** — The system shall exhibit lock-free concurrent reads of published slots on chunked
    stores while a single writer appends entries, with release-acquire publication through the published count ensuring no
    reader observes a partially written slot and with generation isolation ensuring a concurrent clear never pairs a count
    from one generation with chunk contents of another; overlapping writes on the same store shall fail loudly or be prevented
    statically by exclusive writer ownership.
  - **Done when:** Four reader threads continuously read indexed slots, published chunks, and binary-search results while one
    writer thread appends 20,000 ordered entries (and in a second run clears concurrently); every observed slot equals its
    written value, no reader observes a partial range or cross-generation mismatch, and overlapping concurrent appends fail or
    cannot compile.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Scan-resistant two-queue cache

- **REQ-STACK-TWO-QUEUE-CACHE** — The system shall provide a weight-bounded scan-resistant two-queue (2Q) cache with four
    modes ([core-collections § Two-queue cache modes](../../docs/reference/core-collections.md#two-queue-cache-modes)):
    unbounded (no eviction; weigher still tracks total weight), simple bounded (FIFO-first eviction from the first-access
    queue with optional ghost budget defaulting to the total budget), standard 2Q (`25 %` first-access queue and `50 %` ghost
    budget by integer division), and custom 2Q (explicit total, first-access, and ghost budgets, refusing negative budgets or
    a first-access budget exceeding the total budget); the cache shall clamp every weigher result below `1` to `1` (defaulting
    to weight `1` per entry), record each entry's weight at insert or update without re-weighing later, track 64-bit entry
    count, 64-bit total weight without wrap, and 64-bit ghost-dropped count, preserve FIFO order on first-access hits and
    in-place updates while promoting frequent-queue hits and in-place updates to most-recent, record only first-access
    evictions (never frequent-queue evictions or explicit removals) in the ghost set, promote returning keys found in the
    ghost set into the frequent queue on re-insertion, enforce budgets after every insertion or update (storing nothing and
    skipping the weigher when total budget is `0` while get-or-add still invokes the factory), reset all queues and counters
    on clear, and require caller mutual exclusion for shared access (including lookups).
  - **Done when:** A developer populates a 2Q cache with hot keys (re-inserted after first-access eviction so they promote to
    the frequent queue), floods it with a one-time scan exceeding the cache budget, and observes the hot keys retained while
    scan keys pass through the first-access queue, total weight staying at or below the budget, an entry heavier than the
    ghost budget incrementing the ghost-dropped count, in-place updates preserving FIFO order in the first-access queue while
    promoting to most-recent in the frequent queue, neither frequent-queue eviction nor explicit removal triggering ghost
    promotion, and negative or inconsistent budgets refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Reusable bump slab allocator

- **REQ-STACK-SLAB-ALLOCATOR** — The system shall provide a reusable single-threaded bump-allocating slab allocator
    that pre-allocates a fixed-capacity contiguous backing block (supporting both zero-initialized and
    caller-initialized write-before-read policies, refusing negative capacities) and carves non-overlapping contiguous regions
    without per-allocation heap calls; each handed-out region shall keep its backing block alive independently after the
    allocator moves on to a new slab or is dropped, requesting zero slots shall succeed without consuming space, and
    requesting more slots than remain (including overflow-sized counts) shall return absence cleanly without failing or
    mutating the bump offset.
  - **Done when:** A developer allocates a 100-slot slab, carves non-overlapping regions of sizes `10`, `20`, and `30` (plus a
    `0`-slot region), observes a `64`-slot request and a huge overflow-sized request return absence without changing the
    offset, drops the allocator while keeping one region alive, and reads the region's stored values intact.
  - **State:** active · **Met:** ⬜
  - **Proof:** test
