<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Tests — Field

Cards for [`spec/requirements/field.md`](../requirements/field.md). Every card is Contained
and isolated for parallel execution.

### TEST-FIELD-VALUE-ALL-TYPES

- **Proves:** REQ-FIELD-VALUE-TYPES
- **Class:** happy
- **Layer:** unit
- **Content:** A developer constructs field values for all thirteen types (`None`, `I64`, `U64`, `F64`, `String`, `Bytes`, `MacAddress`, `IPv4Address`, `IPv6Address`, `Eui64`, `Uuid`, `Timestamp`, `Bool`), attaches and clears a custom display representation, checks raw text creation with absent text produces empty `String` while absent optional string or byte-array convenience inputs produce `None`, and extracts each value by exact type while confirming mismatched extractions (such as `U64(42)` as `I64` or `F64`, or `None` as `Bool`) return absent. Catches discriminant misclassification, silent numeric coercion on extraction, or mutating data when setting custom display text.
- **State:** active · **Status:** ⬜

### TEST-FIELD-VALUE-BYTES-GUARDS

- **Proves:** REQ-FIELD-VALUE-TYPES
- **Class:** error
- **Layer:** unit
- **Content:** A developer constructs a `Bytes` field value from a sub-slice (offset `3`, length `4`) of an array (verifying exact bytes extracted without losing offset/length), from a non-array-backed byte buffer (verifying safe copy and content extraction), and passes an absent byte array to the required-bytes factory (refused). Catches offset/length packing bugs, uncopied non-array memory aliasing, or silent acceptance of absent arrays.
- **State:** active · **Status:** ⬜

### TEST-FIELD-VALUE-EQ-HASH

- **Proves:** REQ-FIELD-VALUE-ORDER
- **Class:** happy
- **Layer:** unit
- **Content:** A developer checks equality and hash consistency across all thirteen field types: equal values produce identical hashes, two values with equal data and different custom representations are equal and hash equally, cross-type numeric values (`I64(5)`, `U64(5)`, `F64(5.0)`) are unequal, `F64(+0.0)` does not equal `F64(-0.0)` while identical-bit `NaN` values are equal, `Bytes` slices from distinct arrays or distinct offsets with identical bytes are equal and hash equally, and deferred vs direct `String` values with identical text are equal and hash equally. Catches custom representation leaking into equality/hashing, cross-type equality conflation, or byte-slice identity comparison breaking hash consistency.
- **State:** active · **Status:** ⬜

### TEST-FIELD-VALUE-COMPARE

- **Proves:** REQ-FIELD-VALUE-ORDER
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer orders field values across type boundaries: `I64(-1) < U64(0)`, `I64(5)` compares `0` with `U64(5)` and `F64(5.0)`, `I64(9_007_199_254_740_993) > F64(9_007_199_254_740_992.0)` and `U64(2^64 - 1) > F64(18446744073709551615.0)` while `< F64(2^64)`, `F64(NaN)` sorts below `-infinity` and all integers, `MacAddress` and `Eui64` compare by unsigned numeric value in the same family rank relative to `Bytes` and `IPv4Address`, `IPv4Address` sorts before `IPv6Address`, and custom representations do not alter sort order. Catches `2^53` float-rounding transitivity bugs, `Eui64` sorting after `IPv6Address`, or `NaN` misordering.
- **State:** active · **Status:** ⬜

### TEST-FIELD-VALUE-TEXT

- **Proves:** REQ-FIELD-VALUE-FORMAT
- **Class:** happy
- **Layer:** unit
- **Content:** A developer formats all thirteen field types (including deferred `String` field values into character and UTF-8 caller buffers, verifying short-buffer refusal returning false with `0` written and exact built-length size hint) and a value with a custom representation into UTF-8 and character caller buffers and reads: `""` (`None`), `"True"`/`"False"` (`Bool`), `"-9223372036854775808"` (`I64`), `"18446744073709551615"` (`U64`), invariant `F64` (dot decimal separator), `"hello"` (`String`), `"0A FF 00"` (`Bytes`), canonical forms for all six value types, and the custom representation on the field value while the underlying raw value still formats the underlying data; and verifies size hints return `0` (`None`), `4`/`5` (`Bool`), `20` (`I64`/`U64`), unknown (`F64`), `0` (empty `Bytes`), `8` (3-byte `Bytes`), and exact length for `String` and custom representation. Catches locale-dependent number formatting, missing deferred-string formatting dispatch, trailing spaces on hex bytes, or custom representation overriding raw data formatting.
- **State:** active · **Status:** ⬜

### TEST-FIELD-VALUE-SMALL-BUF

- **Proves:** REQ-FIELD-VALUE-FORMAT
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer formats scalar values, multi-byte UTF-8 strings (`"é€"`), `Bytes` (`0A FF`), and custom-represented values into caller buffers one unit shorter than required (pre-filled with sentinel `0xAA`), verifies every call returns false with `0` written and leaves the buffer unmodified, and formats scalar values in a tight loop into one reused buffer verifying zero heap allocations. Catches partial writes on short buffers, UTF-8 truncation, or unexpected heap allocation on scalar formatting.
- **State:** active · **Status:** ⬜

### TEST-FIELD-TEXT-LAZY-CACHE

- **Proves:** REQ-FIELD-DEFERRED-TEXT
- **Class:** happy
- **Layer:** unit
- **Content:** A developer creates a deferred text with an invocation-counting formatter and verifies: deferred status is true and counter is `0` before first read; first read invokes the formatter once and shares the memoized text across copies; an absent formatter return normalizes to `""`; an absent factory is refused; absent text is distinct from empty text `""` and sorts before empty text; ordinal equality and comparison evaluate deferred texts; and appending or prepending an absent or empty side returns the other deferred side without invoking its formatter. Catches eager evaluation on construction, re-running formatters per copy, or conflating absent with empty.
- **State:** active · **Status:** ⬜

### TEST-FIELD-TEXT-CONCURRENT

- **Proves:** REQ-FIELD-DEFERRED-TEXT
- **Class:** concurrency
- **Layer:** unit
- **Content:** Eight threads concurrently read the same deferred text (both directly and stored inside a string field value) after a barrier. Every thread receives the exact same string value with no data race, and subsequent reads after the barrier never invoke the formatter again. Catches torn publication, lost memoization across copies, or race-induced corruption.
- **State:** active · **Status:** ⬜

### TEST-FIELD-TEXT-FAULT-FALLBACK

- **Proves:** REQ-FIELD-TEXT-FAULT
- **Class:** error
- **Layer:** unit
- **Content:** A developer creates a deferred text whose formatter fails with message `"boom"`, reads it first through unchecked display access (receiving `<text unavailable: formatter failed>` without aborting and confirming the formatter invocation count stays `1` on repeated reads), then calls checked reads on both the deferred text and a string field value wrapping a failing deferred text (receiving failure, `<text unavailable: formatter failed>`, and a formatter-faulted code with `"boom"` on first evaluation and the earlier-fault message on later reads), and confirms a legitimate text equal to `"<text unavailable: formatter failed>"` succeeds with no error on checked reads. Catches faults escaping display reads, infinite retry loops on failing formatters, lost failure status after display containment, or false fault detection on literal fallback text.
- **State:** active · **Status:** ⬜

### TEST-FIELD-LINE-PRECEDENCE

- **Proves:** REQ-FIELD-DISPLAY-LINE
- **Class:** happy
- **Layer:** unit
- **Content:** A developer renders field display lines for: a field with non-empty custom text (wins over label and value), a field with empty `""` custom text (renders `""`), a valueless container (`None`, renders label alone), a typed field without custom text (renders `<label>: <value>`), a typed field with custom representation (renders `<label>: <customRep>`), an unknown field ID (omits label and `": "` separator; empty for `None`), an invalid cursor (renders `""`), a tree-free non-root cursor (renders label alone), a field containing raw control/ANSI characters (preserved unescaped), and a faulting deferred custom text (renders `<text unavailable: formatter failed>`). Catches wrong precedence order, stray `": "` prefixes on unknown labels, or unintended escaping.
- **State:** active · **Status:** ⬜

### TEST-FIELD-LINE-BUFFER

- **Proves:** REQ-FIELD-DISPLAY-LINE
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer formats a field display line into reused UTF-8 and character caller buffers verifying zero heap allocations, and tests buffers shortened by 1 unit across the label, the `": "` separator, and the value portion (each returning false with `0` written). Catches hidden allocations or wrong written counts on insufficient buffers.
- **State:** active · **Status:** ⬜

### TEST-FIELD-WATCH-SHAPES

- **Proves:** REQ-FIELD-WATCH
- **Class:** happy
- **Layer:** unit
- **Content:** Against a stack with > 20 fields across multiple protocols and index groups (including explicit shared groups, auto-assigned single-field groups, a declared-group lazy container, a sibling declared-group lazy container in the same protocol, a protocol-local lazy container, and an open/undeclared extension lazy container), a developer builds none, all, single-ID subset, small-list subset (`2..=16` scan shape), large subset (`17` bitset shape), and extraction watches, verifies membership returns exact requested IDs with zero heap allocation (extraction rejecting unrelated sibling fields of the same protocol) and false for invalid or out-of-range IDs, verifies precomputed O(1) lazy-container expansion allocates zero heap bytes and opens only matching ID / shared-group / declared-group containers on subset watches while on extraction watches it opens matching shared-group, matching declared-group, owning-protocol local, open/undeclared extension, and all containers for `packet.error` while keeping disjoint declared-group containers (even within the same protocol) and disjoint foreign protocol-local containers closed, and verifies equality and hashing reflect shape, extraction flags, and ID order. Catches bitset indexing bugs, spurious sibling callbacks on extraction watches, over-expanding disjoint declared-group containers, missing container expansion on auto-grouped or extension fields, or out-of-range aborts on foreign field IDs.
- **State:** active · **Status:** ⬜

### TEST-FIELD-WATCH-GUARDS

- **Proves:** REQ-FIELD-WATCH
- **Class:** error
- **Layer:** unit
- **Content:** A developer builds subset and extraction watches with a missing stack, an empty field-ID list, an invalid field ID, and an unassigned field ID at or above the stack's registered field count. Every invalid call is refused with an error. Catches silent empty watches or out-of-bounds bitset allocations from untrusted IDs.
- **State:** active · **Status:** ⬜

### TEST-FIELD-OBSERVER-LIFECYCLE

- **Proves:** REQ-FIELD-OBSERVER
- **Class:** happy
- **Layer:** integration
- **Content:** A developer attaches a field observer paired with a watch and parses frames in Build mode (first parse and replay, including with an attached value cache) and Skip mode: verifies packet-start (ID and timestamp) precedes all field visits, each visited field is already committed in the packet field count and recorded in the value cache when field-visit fires, the synthetic packet root is not emitted to field visits, only watched fields are visited, a navigable field cursor is present in Build mode and absent in Skip mode, deferred custom text arrives still deferred during field visit and evaluating a kept copy in packet-end shares memoization with the finalized field tree (no second formatter run), watching an outer lazy container and a nested leaf across an unwatched inner group transitively expands the inner group in both Build and Skip modes, materializing a lazy container during field visits re-enters observers for newly produced watched children, a truncated frame triggering a dissector error emits `packet.error` and still ends observers with completion true, and packet-end with completion true runs once per packet-start on both initial parse and replay. Catches skipped replay notifications, wrong commit/cache/observer order, lost shared memoization, root leakage into field visits, or mismatched packet-start and packet-end pairing.
- **State:** active · **Status:** ⬜

### TEST-FIELD-OBSERVER-TEXT

- **Proves:** REQ-FIELD-OBSERVER, REQ-STACK-PARSE-PLAN, REQ-FIELD-WRITE-CURSOR
- **Class:** happy
- **Layer:** integration
- **Content:** On a stack with a protocol emitting fields with custom text and gated custom representations, a developer parses the same frame in Build mode and in tree-free (`Skip`) mode with an observer watching field A under three display-text watches: matching field A (observer receives the exact custom text and custom representation produced in Build mode without a tree cursor), `None` (observer receives absent custom text and absent gated custom representation), and matching only sibling field B (observer receives absent custom text for field A). Catches eager display-text formatting when unrequested or missing display text when explicitly watched in tree-free mode.
- **State:** active · **Status:** ⬜

### TEST-FIELD-OBSERVER-STACK

- **Proves:** REQ-FIELD-OBSERVER, REQ-STACK-REGISTRY-EXEC
- **Class:** happy
- **Layer:** integration
- **Content:** A developer registers a persistent field observer watching field A on a built stack, parses two frames without passing per-parse observers (verifying the stack observer receives packet-start, field A visits, and packet-end on both parses), registers a second failing stack observer (verifying its failure is isolated while the first stack observer and any per-parse observer still complete), removes both observers via their registration handles (verifying subsequent parses invoke neither observer and incur zero observer allocation), and confirms removing an already-removed handle is a safe no-op. Catches leaked stack observers after removal, cross-observer failure propagation, or per-parse allocation when no stack observers are registered.
- **State:** active · **Status:** ⬜

### TEST-FIELD-OBSERVER-FAULT

- **Proves:** REQ-FIELD-OBSERVER
- **Class:** error
- **Layer:** integration
- **Content:** A developer registers observers where a failing observer faults in packet-start (with three observers A, B, C where B fails in packet-start, A and B receive packet-end with completion false while C receives neither start nor end), in field-visit, or in packet-end (including a tree-free parse with an attached value cache watching `packet.error` confirming the packet-end failure records into the cache's `packet.error` series), plus a case where an observer expands a lazy container inside packet-end. In each case the parse finishes without crashing, the fault is recorded as a packet error and counted in the packet error counter, further packet-start and field-visit calls are muted for that packet after a start/visit fault, packet-end with completion false still runs after muting, observers are detached before packet-end so lazy expansion inside packet-end never re-enters field notification, and a packet-end failure in the first observer does not prevent the second observer from receiving packet-end with the snapshotted completion flag. Catches observer failures aborting parses, ending observers that never began, re-entrant field notifications during packet-end, or a failing observer flipping completion for siblings.
- **State:** active · **Status:** ⬜

### TEST-FIELD-STORAGE-RECYCLE

- **Proves:** REQ-FIELD-STORAGE-REUSE
- **Class:** boundary
- **Layer:** unit
- **Content:** A developer parses a small packet (`<= 16` fields) verifying zero follow-up chunk allocation, recycles a packet across repeated medium packets (`<= 80` fields) verifying zero field-storage heap allocations after warmup, parses a large packet (`500` fields) and recycles verifying surplus storage beyond the retention cap is released and no values, custom texts, or pending lazy callbacks survive into the next parse, and verifies existing slot addresses remain valid across follow-up chunk growth. Catches memory retention leaks after large frames, stale data crossing recycles, or invalidated slot addresses on growth.
- **State:** active · **Status:** ⬜

### TEST-FIELD-STORAGE-LAZY-CAP

- **Proves:** REQ-FIELD-STORAGE-REUSE
- **Class:** boundary
- **Layer:** integration
- **Content:** A protocol registers `32,767` lazy containers on one packet (verifying all `32,767` populate on full materialization with error count `0`) and then registers `32,770` lazy containers on a second packet (exceeding the `32,767` lazy-registration ceiling). Exactly `32,767` lazy registrations are accepted, excess registrations are refused cleanly without mutating field count or aborting the parse, and calling full materialization populates all accepted containers and clears the pending-lazy state to false. Catches silent lazy-index wrap-around or refused containers leaving the packet permanently pending.
- **Out:** 500-field storage retention and recycle release (TEST-FIELD-STORAGE-RECYCLE)
- **State:** active · **Status:** ⬜

### TEST-FIELD-READ-NAV

- **Proves:** REQ-FIELD-READ-CURSOR
- **Class:** happy
- **Layer:** integration
- **Content:** On a dissected Build-mode packet containing nested fields and a lazy container, a developer inspects the root (marked root, parent absent), navigates first child, last child, next sibling, previous sibling, and parent, checks field identity, stack metadata, value, custom text, and cursor equality/hashing, confirms non-materializing child existence and child count report false and `0` before materialization, and confirms materializing child existence, child count, and first-child navigation populate and expose the lazy children. Catches broken doubly-linked sibling pointers, accidental eager materialization on non-materializing reads, or broken handle equality.
- **State:** active · **Status:** ⬜

### TEST-FIELD-READ-STALE-SKIP

- **Proves:** REQ-FIELD-READ-CURSOR
- **Class:** error
- **Layer:** integration
- **Content:** A developer inspects an invalid cursor (not valid, not root, tree absent, metadata absent, checked value/text/navigation return absent, display line empty), a Skip-mode packet's root (readable value and custom text, navigation absent) vs non-root cursor (checked value and custom text return absent, unchecked value and custom text refused), and confirms a cursor from an earlier parse cannot read slots after packet recycle (refused as stale at runtime or rejected at compile time by borrow lifetime). Catches reading freed/recycled slots or dereferencing missing Skip-mode field storage.
- **State:** active · **Status:** ⬜

### TEST-FIELD-ITER-MODES

- **Proves:** REQ-FIELD-ITERATION
- **Class:** happy
- **Layer:** integration
- **Content:** On a Build-mode packet with a lazy container (including a pre-seal populator that inserts a new independent lazy sibling via insert-after) and a nested subtree of depth `40`, a developer runs direct-children, descendant (excluding subtree root), whole-packet depth-first (including root), and whole-packet flat (storage order including root) walks in both non-materializing mode (unmaterialized children absent) and materializing mode (newly materialized children and newly inserted independent siblings and their children visited in pre-order by descendant/depth-first walks and in appended tail order by flat walks), verifies zero heap allocations on read-only traversals including depth `40`, and verifies all four iterators yield empty sequences on a Skip-mode packet and on a recycled/stale view. Catches stack overflow or heap allocation in deep depth-first traversal, skipping newly inserted siblings, yielding the subtree root in descendant iteration, or missing dynamically appended slots in flat iteration.
- **State:** active · **Status:** ⬜

### TEST-FIELD-WRITE-TREE

- **Proves:** REQ-FIELD-WRITE-CURSOR
- **Class:** happy
- **Layer:** integration
- **Content:** Inside a dissector parse, a protocol author calls append, prepend, insert-after, custom-text append gated by display-text demand (confirming text construction is skipped in Skip mode with no display-text consumer), O(1) index-group demand query (`wants_group` returning true when an active observer or value cache watches a field in that group so eager group marking triggers immediate realization, and false when unwatched), lazy append/prepend/insert-after (both container-value and explicit-input+shared forms), selective in-parse materialization, packet summary set/append/prepend, and derived-buffer binding (verifying bound byte count increments and effect-layer-key derivation packs buffer index + offset), and walks mutable children and descendants (including a subtree deeper than `16` levels exercising stack spill), then verifies the finalized packet exposes no write capability. Catches broken prepend/insert-after links, missing eager index-group demand triggers, eager custom-text allocation in Skip mode, or mutable escape past finalization.
- **State:** active · **Status:** ⬜

### TEST-FIELD-WRITE-GUARDS

- **Proves:** REQ-FIELD-WRITE-CURSOR
- **Class:** error
- **Layer:** integration
- **Content:** A dissector attempts insert-after on the packet root (refused), lazy append with a missing populator (refused), binding a derived buffer past `255` buffers (table-full failure) and after seal (sealed failure), updating packet summary after seal (refused), reading the value on a non-root Skip-mode write cursor (refused, while appending under that cursor succeeds), and abandoning an attached value cache mid-parse (or inside a lazy populator) before an append, prepend, or insert-after (refused before allocating or linking a slot so zero unlinked tombstone slots appear in flat iteration and earlier siblings remain reachable in depth-first traversal, detaching the cache, recording `packet.error`, and finalizing the packet). Catches corrupted root sibling links, orphaned tombstone slots on cache abandonment, silent buffer table overflow, or post-seal mutation.
- **State:** active · **Status:** ⬜

### TEST-FIELD-DISPATCH-TABLES

- **Proves:** REQ-FIELD-DISPATCH
- **Class:** happy
- **Layer:** integration
- **Content:** A protocol dissector dispatches payloads via all five keyed table types (`U64`, `String`, `Bytes`, `Bool`, `Any`), cached unique `U64` dispatch, direct protocol call, and heuristic table dispatch: verifies key/heuristic misses return not-dispatched with zero allocation, a single match invokes the callee directly with dispatch provenance populated and no wrapper field, a heuristic match invokes only the first matching protocol with no dispatch provenance, and a key with two matching protocols (one returning `12` consumed bytes, one failing with a parse error; plus a second case where both fail) creates a `packet.choice` container with `"Choice: <tableName>: <key>"`, invokes both alternatives over the same bytes, and returns `12` consumed bytes (and `0` when both fail). Catches missing dispatch provenance, failing choice alternatives aborting siblings, or wrapper fields emitted on unique matches.
- **State:** active · **Status:** ⬜

### TEST-FIELD-DISPATCH-FAULTS

- **Proves:** REQ-FIELD-DISPATCH
- **Class:** error
- **Layer:** integration
- **Content:** A dissector calls dispatch operations with a parse context lacking a stack (`InternalError`), an invalid table ID (`ProtocolTableMissing`), an unregistered table ID (`ProtocolTableMissing`), and a `String` lookup against a `U64`-keyed table (`ProtocolTableMissing` naming the table and both key types). Every fault returns a structured parse error rather than not-dispatched or aborting. Catches key-type mismatches silently degrading into not-dispatched.
- **State:** active · **Status:** ⬜
