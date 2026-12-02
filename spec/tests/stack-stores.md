<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Test cards — Stack (chunked stores and 2Q cache)

Test content proving [stack-stores](../requirements/stack-stores.md). All cards are Contained and isolated for parallel execution.

### TEST-STACK-OUTER-ALLOC

- **Proves:** REQ-STACK-CHUNKED-OUTER
- **Class:** happy
- **Layer:** unit
- **Content:** A developer creates a chunked outer table with shift `4` (chunk size `16`, mask `15`), decomposes index `35` into `(2, 3)`, reads chunk `2` as absent, calls allocate on chunk `2` twice observing the factory runs once and returns the identical chunk both times, and clears the table observing chunk `2` absent again. Catches wrong shift/mask math, duplicate factory invocation, or stale chunks surviving clear.
- **State:** active · **Status:** ⬜

### TEST-STACK-OUTER-GUARDS

- **Proves:** REQ-STACK-CHUNKED-OUTER
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to construct chunked outer tables with shifts `3` and `21` (refused as out of range), requests chunk allocation at index `-1` or past the maximum outer-chunk count (refused), invokes a chunk factory that fails (installing no chunk and releasing the allocation gate so a subsequent allocation at the same index succeeds), and invokes re-entrant allocation or clear from inside the chunk factory (refused as overlapping single-allocator misuse). Catches accepting invalid chunk shifts, unbounded chunk indices, stuck allocation gates after factory failure, or silent chunk loss on concurrent allocation.
- **State:** active · **Status:** ⬜

### TEST-STACK-OUTER-CONCURRENT

- **Proves:** REQ-STACK-CHUNKED-OUTER
- **Class:** concurrency
- **Layer:** unit
- **Content:** On a chunked outer table with shift `4`, one allocator thread installs chunks `0..256` in order (growing the outer table across multiple doublings) while publishing the installed count and four reader threads concurrently look up every published chunk index, plus a second table performing sequential chunk allocations on two distinct threads (`0` then `17`). Every reader observes the exact installed chunk with zero misses across outer-table resizes, and both sequential allocations remain present. Catches torn outer-table growth or lost chunks across threads.
- **State:** active · **Status:** ⬜

### TEST-STACK-STORE-DENSE-PACKED

- **Proves:** REQ-STACK-CHUNKED-STORE
- **Class:** happy
- **Layer:** unit
- **Content:** A developer creates dense and packed chunked stores with shift `4` and custom unset sentinel `-1`, appends single entries and a 25-element range spanning chunk boundaries (plus an empty range as a no-op), reads published chunk `0` and chunk `1` clipped to committed count `20` (lengths `16` and `4`), reads a contiguous range starting at `-2` into a 5-slot buffer observing `[absent, absent, elem0, elem1, elem2]`, borrows published entries in place, binary-searches ascending keys observing exact indices and absent for missing keys, and clears both stores observing count `0` and sentinel/absent on earlier indices. Catches broken chunk-boundary range copies, unclipped spans, negative-start offset bugs, or stale entries after clear.
- **State:** active · **Status:** ⬜

### TEST-STACK-STORE-BOUNDARY

- **Proves:** REQ-STACK-CHUNKED-STORE
- **Class:** boundary
- **Layer:** unit
- **Content:** On an empty store and a store with one element at index `0`, a developer queries index `-1`, index `0`, index `1`, published-chunk index `-1`, committed count `0`, in-place borrow on a packed store at `-1` and at count (refused as out of range), contiguous range reads starting at the minimum signed integer index (filling absence without wrapping), starting near the maximum index (stopping at the maximum without wrapping to `0`), and starting past the maximum (writing `0` slots and leaving the buffer untouched), and binary search on 0, 1, and 2 ascending entries including keys below min, between entries, and above max. Every out-of-range query returns absent or the configured sentinel cleanly without overflow or aborting. Catches off-by-one bounds checks in indexed reads, range-read overflow, chunk clipping, or binary search.
- **State:** active · **Status:** ⬜

### TEST-STACK-STORE-CONCURRENT

- **Proves:** REQ-STACK-CHUNKED-CONCURRENCY
- **Class:** concurrency
- **Layer:** unit
- **Content:** One writer thread appends 20,000 multi-field ordered entries (both singly and via multi-element ranges) into dense and packed chunked stores while four reader threads continuously read slots below the published count, scan published chunks, and binary-search keys; in a second phase a concurrent clear swaps generations while readers query; overlapping single-item or range appends from two writers on the same store are refused (or prevented statically by exclusive writer ownership). Every observed entry matches its exact written fields with zero partial-range visibility and zero cross-generation tearing. Catches missing release-acquire ordering, overlapping-writer races, or torn count-vs-chunk reads across clear.
- **State:** active · **Status:** ⬜

### TEST-STACK-CACHE-2Q-SCAN

- **Proves:** REQ-STACK-TWO-QUEUE-CACHE
- **Class:** happy
- **Layer:** unit
- **Content:** A developer creates a standard 2Q cache with max weight `100` (first-access `25`, ghost `50`), inserts hot keys `1..=10` (unit weight), evicts them from the first-access queue into the ghost set by inserting `11..=40`, re-inserts `1..=10` so they promote to the frequent queue, and then scans 200 one-time keys `1000..=1199`. After the scan, hot keys `1..=10` remain cached in the frequent queue, total weight is `<= 100`, frequent-queue hits and in-place updates promote to most-recent while first-access hits and in-place updates preserve FIFO order, and evicting a frequent-queue key does not insert it into the ghost set. Catches broken ghost promotion, scan pollution evicting frequent keys, first-access updates promoting erroneously, or frequent evictions polluting the ghost set.
- **State:** active · **Status:** ⬜

### TEST-STACK-CACHE-FACTORY

- **Proves:** REQ-STACK-TWO-QUEUE-CACHE
- **Class:** happy
- **Layer:** unit
- **Content:** On a bounded two-queue cache with budget `10`, a developer calls get-or-add for missing key `42` observing the factory executes once and stores `"value-42"` (count `1`), calls get-or-add again for key `42` with a failing factory observing `"value-42"` returned without invoking the factory, and calls get-or-add for missing key `99` with a factory that returns an error observing the error propagated while count remains `1` and key `99` stays absent. Catches get-or-add running factories on hits or caching entries after a factory failure.
- **State:** active · **Status:** ⬜

### TEST-STACK-CACHE-MODES-EDGE

- **Proves:** REQ-STACK-TWO-QUEUE-CACHE
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer exercises unbounded mode (no eviction, total weight tracked across 64-bit sums above `2^31 - 1`), custom 2Q mode with explicit limits `(total = 10, first-access = 3, ghost = 5)` keeping total weight and count `<= 10` across 20 insertions, simple bounded mode (FIFO-first eviction, constructing with huge weight budget `2^31 - 1` without pre-allocating entry capacity proportional to weight, and inserting two `1,500,000,000`-weight entries confirming the first evicts so count is `1` and total weight is `1,500,000,000` without 32-bit wrap-around), zero-budget mode (total budget `0` stores nothing, skips weigher, get-or-add still calls factory), a weigher returning `0` or `-5` (clamped to `1` and remembered across later updates), an entry heavier than the ghost budget (incrementing ghost-dropped count), an entry heavier than the first-access/total budget (evicting itself after insertion), explicit removal (not recorded in ghost set), and clear (emptying queues, ghost set, and resetting ghost-dropped count to `0`). Catches missing weight clamping, re-weighing drift, oversized budget pre-allocation, ghost-tracking explicit removes, or 32-bit total-weight overflow.
- **State:** active · **Status:** ⬜

### TEST-STACK-CACHE-BAD-BUDGET

- **Proves:** REQ-STACK-TWO-QUEUE-CACHE
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to construct caches with a negative total budget, a negative first-access budget, a negative ghost budget, or a first-access budget exceeding the total budget (`101` with total `100`). Every invalid budget combination is refused before returning a cache. Catches silent negative budgets or inverted first-access/total budgets.
- **State:** active · **Status:** ⬜

### TEST-STACK-SLAB-ALLOC

- **Proves:** REQ-STACK-SLAB-ALLOCATOR
- **Class:** happy
- **Layer:** unit
- **Content:** A developer creates a 100-slot slab allocator (verifying negative capacity is refused), carves contiguous non-overlapping regions of sizes `0`, `10`, `20`, and `30` at exact offsets `0`, `0`, `10`, and `30` (both zero-initialized and write-before-read policies), verifies a `64`-slot request and a `2^63`-slot overflow request return absence without advancing the bump offset, drops the allocator while retaining the second region, and reads its written elements intact across threads. Catches bump-offset overflow, overlapping slices, or premature backing-block deallocation.
- **State:** active · **Status:** ⬜
