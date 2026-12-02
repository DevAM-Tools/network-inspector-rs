<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Test cards — ValueCache

Cards for [`spec/requirements/vcache.md`](../requirements/vcache.md). Every card is Contained
and isolated for parallel execution.

### TEST-VCACHE-CONFIG-OPTS

- **Proves:** REQ-VCACHE-CONFIG
- **Class:** happy
- **Layer:** unit
- **Content:** A developer checks default cache build options (chunk exponent `12`, default capture mode first-occurrence, record-all-fields false, record-container-presence false), constructs valid chunk exponents `4` and `20`, verifies per-field and per-group default flags (first-occurrence, payload recording enabled, text flags disabled), and verifies series ranges accept `0 <= start <= end` (empty when `start == end`, count equal to `end - start`). Catches wrong default chunk shift or broken config defaults.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-CONFIG-GUARDS

- **Proves:** REQ-VCACHE-CONFIG
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts chunk exponents `0` (including uninitialized default options), `3`, and `21`, and constructs series ranges with negative start (`-1`) and end below start. Every invalid value is refused as out of range. Catches zero chunk exponent creating 1-slot chunks or inverted range underflow.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-SERIES-CONCURRENT

- **Proves:** REQ-VCACHE-SERIES-SOA
- **Class:** concurrency
- **Layer:** unit
- **Content:** A writer appends 20,000 rows across multiple chunks (chunk exponent `4` = 16 rows/chunk) in both first-occurrence (verifying consecutive same-packet rows are skipped while non-consecutive reappearances record) and all-occurrences (verifying duplicate packet rows stay adjacent) while four reader threads concurrently read indexed rows, clipped chunks (observed counts `-1`, `0`, current count, and maximum integer never exposing unpublished slots), and zero-copy read-only byte slices. Every published row has matching packet ID, timestamp, and value across all three columns, out-of-range row indices are refused, and recording a decreasing packet ID or timestamp permanently clears its monotonic flag before the offending row becomes visible. Catches misaligned three-column appends, unpublished slot leaks, or optimistic monotonic flags.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-HANDLE-SEARCH

- **Proves:** REQ-VCACHE-SNAPSHOT-HANDLE
- **Class:** happy
- **Layer:** unit
- **Content:** On a series with chunk exponent `4` and 100 rows including repeated packet IDs and timestamps (all-occurrences), a reader captures a frozen snapshot handle at row `50`, verifies row count remains `50` after the writer appends 50 more rows, verifies exact and closed-interval packet-ID and timestamp binary searches return exact half-open ranges (empty on miss or inverted `[min, max]`, and false after a decreasing row clears monotonicity), and verifies scalar iteration from watermark `20` and SoA chunk iteration from `20` or over a range yield identical rows with the first chunk sliced at slot `4` (`20 & 15`) and matching column lengths. Catches snapshot count drift, binary-search off-by-one on duplicates, or re-reading pre-watermark chunk rows.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-HANDLE-GUARDS

- **Proves:** REQ-VCACHE-SNAPSHOT-HANDLE
- **Class:** error
- **Layer:** unit
- **Content:** On a frozen snapshot handle of `20` rows, a reader passes index `-1` and `20` to packet-ID, timestamp, value, and indexed row reads, passes start index `-1` and `21` to watermarked row and chunk iteration (verifying start index `20` succeeds with 0 rows), and passes an out-of-bounds range `[10, 21)` to ranged row and chunk iteration. Every out-of-bounds call is refused as out of range. Catches silent reads past the frozen snapshot boundary into concurrently appended rows.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ENGINE-RECORD

- **Proves:** REQ-VCACHE-ENGINE
- **Class:** happy
- **Layer:** integration
- **Content:** A developer creates value caches covering all 13 field-type mappings (verifying exact stored types, `Bytes` owned copy surviving packet recycle via zero-copy read-only byte access, custom text and custom representation string series, explicit field config overriding group expansion, and record-all-fields lazily publishing newly seen fields while skipping valueless containers unless container-presence recording is enabled), exercises both parse-time (`Build` and `Skip`, with replay recording false vs true) and pull recording, verifies strictly-increasing packet-ID and timestamp flags stay true across multiple fields of one packet and clear permanently on decreasing packet ID or equal/decreasing timestamp of a distinct packet, verifies typed and ordinal-name lookups return absent on a mismatched payload type, resets an exclusively owned cache observing row counts return to `0`, sticky monotonic and limit-incomplete flags clear, and refilling the same row count reuses retained chunks without allocating new chunks, and verifies writer abandonment refuses further writes while preserving all published reads. Catches broken field-type mapping, aliased packet byte buffers corrupting after recycle, stale flags after batch reset, or abandonment breaking concurrent readers.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ENGINE-GUARDS

- **Proves:** REQ-VCACHE-ENGINE
- **Class:** error
- **Layer:** integration
- **Content:** A developer attempts invalid value-cache construction (missing stack, empty field and group configs without record-all-fields, unknown field ID, unknown group ID, all three recording flags false, invalid capture mode, duplicate explicit payload/text/representation config for one field, and zero chunk exponent) and invalid pull-recording calls (missing packet, foreign-stack packet, unfinalized packet, tree-free `Skip` packet, and after abandonment). Every invalid call is refused with an error. Catches silent empty caches, cross-stack field-ID corruption, or reading unbuilt Skip trees.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ENGINE-LAZY

- **Proves:** REQ-VCACHE-ENGINE
- **Class:** happy
- **Layer:** integration
- **Content:** On a stack with a protocol-local lazy container A (protocol P1), an unrelated protocol-local lazy container B (protocol P2), and an undeclared lazy container C, a cache configured solely for a P1 payload field expands A and C while leaving B unpopulated and never evaluates custom-text or custom-representation formatters; selecting only custom text leaves sibling custom-representation formatters unevaluated; selecting `packet.error` expands all containers; while one thread holds a lazy container claim via materialization, a concurrent pull recording on another thread waits for the populator to finish and records its emitted fields with incomplete materialization false; and a re-entrant pull invoked from inside an active lazy populator permanently latches incomplete materialization without deadlocking. Catches over-materializing unrelated protocol-local containers, wasted display formatting on payload-only caches, skipping claimed containers instead of waiting, or re-entrant deadlock.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ENGINE-CONCURRENT

- **Proves:** REQ-VCACHE-ENGINE
- **Class:** concurrency
- **Layer:** integration
- **Content:** On a value cache configured with record-all-fields over a stack registering fields across `U64`, `I64`, `F64`, `IPv6Address`, `Uuid`, `String`, and `Bytes`, a writer records 32 packets while four concurrent reader threads continuously inspect the live series count, iterate the published series listing, and perform both matching-type and mismatched-type (`Bool` / `Byte`) series lookups across 200 fresh caches. Readers observe non-decreasing series counts and valid row counts without tearing, matching lookups find newly published columns, and mismatched-type lookups return absent on every call (`0` wrong-type hits). Catches unsynchronized series-list publication or a payload-type race returning a series under the wrong element type.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ROWS-AT

- **Proves:** REQ-VCACHE-LIMIT-ROWS
- **Class:** boundary
- **Layer:** integration
- **Content:** With `valuecache.maxRows` configured to `5`, a developer records `5` accepted rows across two series plus one repeated first-occurrence duplicate on the same packet and one type-mismatched value for a typed series (such as a string for a `U64` series), neither of which consumes row quota. All `5` accepted rows are stored, recording-incomplete is false, and the limit diagnostic is absent. Catches off-by-one refusal at the exact limit or charging quota for skipped duplicates or type mismatches.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ROWS-ABOVE

- **Proves:** REQ-VCACHE-LIMIT-ROWS
- **Class:** error
- **Layer:** integration
- **Content:** With `valuecache.maxRows` configured to `5` and `5` rows already recorded, a developer records a `6`th accepted row. The `6`th row is not appended (count remains `5` and earlier rows stay intact), recording-incomplete latches true, and the limit diagnostic holds the core limit hit sentence naming `valuecache.maxRows`, `5`, and `5`; raising `valuecache.maxRows` to `10` allows a subsequent `6`th row to record while keeping recording-incomplete true and preserving the first refusal message; and with `valuecache.maxRows` set to `1` and both record-all-fields and record-container-presence enabled, both Build and Skip parses record only the synthetic root presence row (count `1`), skip protocol fields, and latch recording-incomplete true. Catches silent row drops, losing earlier rows, ignoring the row limit on root-plus-protocol bursts, or clearing the incomplete flag on live raise.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ROWS-RANGE

- **Proves:** REQ-VCACHE-LIMIT-ROWS
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to configure `valuecache.maxRows` to `0` (below minimum `1`) and `1,099,511,627,777` (`2^40 + 1`, above maximum `2^40`). Both values are refused naming the allowed range `1` to `1,099,511,627,776`. Catches accepting row limits outside the declared hard range.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ROWS-OFF

- **Proves:** REQ-VCACHE-LIMIT-ROWS
- **Class:** boundary
- **Layer:** integration
- **Content:** With `valuecache.maxRows` set to `off` (after previously sitting at `5`), a developer records `10` rows across series. All `10` rows are stored cleanly and recording-incomplete stays false when starting with `off`. Catches treating `off` as zero or retaining a cached finite ceiling.
- **State:** active · **Status:** ⬜

### TEST-VCACHE-ROWS-DEFAULT

- **Proves:** REQ-VCACHE-LIMIT-ROWS
- **Class:** happy
- **Layer:** unit
- **Content:** A stack built with default settings resolves `valuecache.maxRows` to `100,000,000`. Catches mismatched default value-cache row ceiling.
- **State:** active · **Status:** ⬜
