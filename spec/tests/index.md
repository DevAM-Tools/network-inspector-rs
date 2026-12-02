<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Test cards — Index

Test content proving [index](../requirements/index.md). All cards are Contained and isolated for parallel execution.

### TEST-INDEX-ROARING-OPS

- **Proves:** REQ-INDEX-ROARING-BITMAP
- **Class:** happy
- **Layer:** unit
- **Content:** A developer constructs roaring bitmaps covering sparse array chunks (`<= 4,096`), dense bitmap chunks (`> 4,096`), run-optimized contiguous ranges, and 64-bit values above `2^32`, exercises insertion (including duplicates and additional insertions adjacent to, between, and inside existing runs after run optimization), membership, cardinality, minimum, maximum, rank, nth-element selection, deep cloning, run optimization, and both immutable and in-place intersection, union, difference, and symmetric difference across all nine container-kind pairs (array, bitmap, run). Every operation produces exact set results, leaves read-only operands unchanged, and preserves membership across run optimization and post-optimization inserts. Catches broken array/bitmap/run transitions, post-run-optimization insert corruption, operand aliasing, or 32-bit value truncation.
- **State:** active · **Status:** ⬜

### TEST-INDEX-ROARING-BOUNDARY

- **Proves:** REQ-INDEX-ROARING-BITMAP
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer tests an empty bitmap (cardinality `0`, absent minimum/maximum, rank at `0` equal to `0`, selection at `0` and `-1` absent, run optimization returning false and keeping cardinality `0`), single-element boundaries (`0`, `65,535`, `65,536`, `2^64 - 1`), the exact array-to-bitmap promotion boundary at `4,096` vs `4,097` distinct elements (and bitmap-to-array demotion after intersection, difference, and symmetric difference), full 65,536-value chunk runs `[0..=65,535]` (verifying no 16-bit wrap-around in run length or set/rank/select operations), and run optimization returning false on an alternating sparse chunk where runs are not smaller and on a second consecutive call to an already-optimized bitmap. Catches off-by-one promotion at 4,096, 16-bit loop overflow, or empty-bitmap aborts.
- **State:** active · **Status:** ⬜

### TEST-INDEX-ROARING-VIEW

- **Proves:** REQ-INDEX-ROARING-VIEW
- **Class:** happy
- **Layer:** unit
- **Content:** A developer obtains a live read-only view of a bitmap holding `{1, 5}`, appends `10` to the original bitmap observing the view immediately reports cardinality `3`, membership for `10`, minimum `1`, maximum `10`, rank `2` at `5`, and `10` at selection position `2`, creates a detached copy verifying further appends to the original do not appear in the copy, queries the empty view (cardinality `0`, absent minimum/maximum/selection), and runs intersection, union, difference, and symmetric difference with both non-empty and empty views. Catches stale views, accidental sharing in detached copies, or wrong empty-identity handling.
- **State:** active · **Status:** ⬜

### TEST-INDEX-ROARING-CONCURRENT

- **Proves:** REQ-INDEX-ROARING-CONCURRENCY
- **Class:** concurrency
- **Layer:** unit
- **Content:** One writer thread appends 150,000 packet IDs spanning multiple 65,536-element chunks (triggering array growth, array-to-bitmap promotion, and chunk run-optimization) while four reader threads continuously execute membership, cardinality, minimum/maximum, rank, selection, and deep cloning through live read-only views. Every reader observes non-decreasing cardinality, valid minimum `<=` maximum, exact selection-of-rank inverse on cloned snapshots, and zero failures or aborts. Catches torn container reads, missing memory barriers, or dangling storage during chunk growth or run optimization.
- **State:** active · **Status:** ⬜

### TEST-INDEX-PACKET-LIFECYCLE

- **Proves:** REQ-INDEX-PACKET-INDEX
- **Class:** happy
- **Layer:** unit
- **Content:** A developer creates a packet index for a stack with protocols `{eth, ipv4, tcp}` and groups `{ip_hdr, tcp_hdr}`, opens packet `0`, records `eth` twice and `ipv4` once and `ip_hdr` twice, commits, opens packet `1`, records `tcp`, rolls back, commits, commits packet `100`, and then opens previously unindexed non-monotonic packet `50` below the highest committed ID (`100`) and commits. Packet `0` appears once in `eth`, `ipv4`, and `ip_hdr` with a complete entry; packet `1` appears in no protocol or group bitmap, has no complete entry, and re-opening packet `1` returns false (replay no-op); packet `50` opens, commits cleanly, and rejects a second open; unindexed packet `5` has no complete entry. Catches duplicate commits, rollback leaking bits, highest-ID fast path blocking unindexed lower IDs, or replay re-indexing rolled-back packets.
- **State:** active · **Status:** ⬜

### TEST-INDEX-PACKET-GUARDS

- **Proves:** REQ-INDEX-PACKET-INDEX
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to record protocol or group presence before opening a packet session and after ending it, ends a session without an active session, opens a nested packet session while one is open, passes an invalid or out-of-range packet ID, protocol ID, or group ID, and rolls back when idle (no-op). Every lifecycle misuse and out-of-range ID is refused cleanly without corrupting index state. Catches writing sentinel `-1` as a packet ID or silently ignoring nested sessions.
- **State:** active · **Status:** ⬜

### TEST-INDEX-PACKET-REPLAY

- **Proves:** REQ-INDEX-PACKET-INDEX
- **Class:** concurrency
- **Layer:** unit
- **Content:** One writer thread indexes 70,000 packets in ascending order (crossing a 65,536-packet chunk boundary to trigger automatic chunk run-optimization) while four concurrent threads try to begin indexing for already-committed packet IDs (even while the writer holds an open session for a higher ID) and query live protocol/group bitmaps. Every concurrent replay attempt returns false without touching writer state, and live queries observe monotonic counts reaching exact totals. Catches concurrent replay clobbering active writer dedup state or tearing across chunk run-optimization.
- **State:** active · **Status:** ⬜

### TEST-INDEX-READER-LOOKUPS

- **Proves:** REQ-INDEX-PACKET-READER
- **Class:** happy
- **Layer:** unit
- **Content:** On a populated packet index, a developer invokes checked and fallible lookups for protocol bitmaps, group bitmaps, field bitmaps, protocol cardinalities, and group cardinalities through the read-only reader contract for a valid protocol, a valid group, a shared-group field (matching its shared group's live bitmap), and a standalone auto-grouped field (matching its auto-assigned group's live bitmap, empty when unrecorded and populated once recorded). Catches broken field-to-group resolution on auto-assigned groups or returning stale non-live views.
- **State:** active · **Status:** ⬜

### TEST-INDEX-READER-RANGE

- **Proves:** REQ-INDEX-PACKET-READER
- **Class:** error
- **Layer:** unit
- **Content:** A developer queries the read-only packet-index contract with invalid or out-of-range protocol, group, and field IDs (including IDs sized for a larger stack). Checked bitmap and cardinality lookups refuse with out-of-range errors, while fallible lookups return absent with empty bitmap or cardinality `0` without failing. Catches unchecked indexing or aborting on fallible lookups.
- **State:** active · **Status:** ⬜

### TEST-INDEX-QUERY-SEMANTICS

- **Proves:** REQ-INDEX-PRESENCE-QUERY
- **Class:** happy
- **Layer:** unit
- **Content:** On an index with known protocol and group presence sets (including two sibling fields sharing one index group where only the second field's group presence is recorded for packet `0`, plus an unrecorded auto-grouped standalone field), a developer verifies an unstarted query (count `0`, false membership, empty bitmaps), a single-op protocol select live view seeing a newly committed packet, positive field selection and negative field difference on the first sibling field both resolving through the shared group (containing packet `0` positively and excluding packet `0` negatively), unstarted intersection, union, and symmetric-difference operations acting as initial selection, unstarted difference yielding empty, a second select resetting prior state, multi-op select/intersect/union/difference/symmetric-difference chains including the standalone auto-grouped field, detached results from mutable and chained read-only bitmap extraction, and out-of-range ID refusal. Catches wrong initial-to-chained phase transitions, asymmetric positive/negative group resolution, aliasing mutable query state into returned bitmaps, or failing on auto-grouped fields.
- **State:** active · **Status:** ⬜
