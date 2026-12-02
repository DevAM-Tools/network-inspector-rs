<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Requirements — Index

**Purpose:** Provide compressed roaring bitmaps, live read-only bitmap views, cross-packet protocol/group/field presence indexing, and fluent presence queries so filters and user interfaces jump directly to matching packets.
**Consumers:** Library developers building filter engines and packet navigators, contract authors registering index groups for fields, and data readers querying which packets contain protocols, groups, or fields.
**Not for:** Storing field values (covered by ValueCache), dissecting packets (covered by Packet and Stack), or display-filter expression parsing (covered by Filter).

### Roaring bitmaps and read-only views

- **REQ-INDEX-ROARING-BITMAP** — The system shall provide a compressed roaring bitmap over 64-bit unsigned identifiers
    partitioned into 16-bit low chunks ([core-index § Roaring container rules](../../docs/reference/core-index.md#roaring-container-rules))
    that supports idempotent insertion, membership testing, O(1) cached 64-bit cardinality and empty check, minimum and maximum
    queries (reporting absence on an empty bitmap), inclusive rank (count of stored identifiers at or below a value), 0-based
    ascending nth-element selection (returning absence when the position is negative or at or above cardinality), independent
    deep cloning, non-mutating binary set operations (intersection, union, difference, symmetric difference producing detached
    results that share no mutable storage with either operand), in-place binary set operations updating the receiver without
    mutating the other operand, and run-length optimization converting chunks whose run form is strictly smaller without
    changing stored membership and reporting whether any chunk converted.
  - **Done when:** A developer populates two bitmaps across sparse (array), dense (`> 4,096` values, bitmap), sequential
    (run-optimized), and `> 2^32` 64-bit chunks, verifies membership, cardinality, minimum, maximum, rank, selection,
    immutable and in-place intersection, union, difference, and symmetric difference across all container-kind combinations
    (array, bitmap, run) leave operands unchanged and match exact mathematical set semantics, and verifies run optimization
    preserves every stored value and cardinality while returning true when a dense sequential chunk compresses and false when
    already optimal.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-INDEX-ROARING-VIEW** — The system shall provide a zero-allocation read-only live view over a roaring bitmap plus a
    zero-allocation empty view exposing membership, cardinality, empty check, minimum and maximum, rank, nth-element
    selection, detached mutable copy, and non-mutating binary set operations (intersection, union, difference, symmetric
    difference); appends to the underlying bitmap shall become visible through existing views without re-creating the view,
    views shall expose no mutating operations, intersecting with an empty view shall return empty without allocation, and
    union, symmetric difference, or difference with an empty identity operand shall preserve exact set results without
    mutating either operand.
  - **Done when:** A developer obtains a read-only view of a bitmap containing `{1, 5}`, adds `10` to the underlying bitmap
    observing the view now reports cardinality `3` and contains `10`, clones a detached mutable copy observing later appends
    do not affect the copy, queries the empty view observing cardinality `0` and absent minimum, maximum, and selection, and
    combines views with intersection, union, difference, and symmetric difference including empty operands.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-INDEX-ROARING-CONCURRENCY** — The system shall exhibit thread-safe single-writer, multi-reader concurrency on roaring
    bitmaps and their live read-only views so any number of concurrent reader threads may execute membership, cardinality,
    minimum/maximum, rank, selection, and deep cloning while one writer appends identifiers or runs run-length optimization,
    observing consistent point-in-time results with no torn reads, corrupted counts, or crashes; binary set operations require
    stable operands not concurrently mutated.
  - **Done when:** One writer thread appends 150,000 packet identifiers across array, bitmap, and run-optimized chunks while
    four reader threads continuously execute membership, cardinality, minimum/maximum, rank, selection, and deep cloning
    through both the bitmap and its live read-only view; every read returns a valid consistent monotonic prefix with zero
    failures, zero aborts, and exact final cardinality `150,000`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Packet presence index and presence queries

- **REQ-INDEX-PACKET-INDEX** — The system shall provide a single-writer, multi-reader packet presence index bound to one
    stack that tracks packet presence per protocol and per index group across 64-bit packet identifiers (preserving the
    soundness invariant that an index group may produce false positives when sibling fields share a group, but shall never
    produce a false negative for any field present in a committed packet): opening a packet
    session shall reject invalid packet identifiers and nested open sessions while treating an already-indexed packet
    identifier as a lock-free replay no-op safe from any thread even while another packet is open; recording protocol or group
    presence shall refuse out-of-range identifiers or calls outside an active session and deduplicate repeated recordings
    within the packet in a per-packet bit vector without mutating persistent bitmaps until commit; rolling back the active
    packet shall discard its recorded presence while still marking the packet identifier as indexed (and rolled back) on
    commit so later replays do not re-index it; committing shall append deduplicated bits to persistent bitmaps before marking
    the packet indexed and automatically run-optimize completed 65,536-packet chunks; and querying whether a packet has a
    complete entry shall return true only for committed packets that were not rolled back.
  - **Done when:** A developer indexes packet `0` (recording Ethernet twice and IPv4 once, then committing), indexes packet
    `1` (recording TCP, calling rollback, then committing), replays packet `0` from another thread while packet `2` is open
    (observing a no-op returning false), verifies complete-entry queries return true for packet `0` and false for packets `1`
    and `99`, verifies protocol/group bitmaps contain `0` and omit `1`, and verifies recording outside a session or with an
    out-of-range ID is refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-INDEX-PACKET-READER** — The system shall expose a read-only packet-index query contract bound to a stack reporting
    protocol count, index-group count, O(1) protocol and group cardinalities, live read-only bitmaps by protocol, index group,
    or field (resolving every valid field to its whole index group — either an explicitly shared group where sibling fields
    also set bits, or its auto-assigned field-named group), and a presence query builder;
    checked lookups shall refuse out-of-range identifiers, and fallible try-lookups shall report absence without failing for
    out-of-range identifiers.
  - **Done when:** A filter developer queries a populated packet index through the read-only contract for a valid protocol, a
    valid group, a shared-group field (returning the shared group's live bitmap), a standalone auto-grouped field (returning
    its auto-assigned group's live bitmap), and out-of-range protocol, group, and field identifiers (checked lookup refuses;
    try-lookup returns absent and cardinality `0`).
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-INDEX-PRESENCE-QUERY** — The system shall provide a fluent presence query builder over a packet index supporting
    select, intersection, union, difference, and symmetric difference by protocol, index group, or field plus terminal count,
    membership, detached mutable bitmap, and read-only bitmap results ([core-index § Presence query phases and initial-state rules](../../docs/reference/core-index.md#presence-query-phases-and-initial-state-rules)):
    an unstarted query yields count `0`, false membership, and empty bitmaps; a first select, intersection, union, or
    symmetric difference selects the target's live view without copying (a difference on an unstarted query yields an empty
    result), a subsequent select discards any prior result, and a second chained set operation clones once into a private
    mutable bitmap mutated in place by further operations; out-of-range identifiers are refused while every valid field
    resolves to its index group's live bitmap, and extracted mutable or chained read-only bitmaps are detached from later
    query mutations.
  - **Done when:** A filter developer runs an empty query (count `0`), a single-op protocol select query (zero-copy live view
    seeing subsequent commits), an unstarted protocol-and-group intersection chain (matching a select-then-intersect chain),
    an unstarted protocol difference query (empty), a reset selecting one protocol then selecting another (matching the second
    protocol only), and a multi-op chain combining protocol intersection, union, and difference across shared-group and
    auto-grouped fields observing exact set results and detached output bitmaps.
  - **State:** active · **Met:** ⬜
  - **Proof:** test
