<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Limits register

Every bound at a trust boundary of the product, classified into configurable limits (`INPUT`, `RESOURCE`, `TIME`,
`RETENTION`, and `UNBOUNDED` without a recorded reason) or fixed constants with a recorded reason (`FACT`, `TUNE`,
`PRESENT`). Columns: area or component · bound · class · decision; a row that becomes a limit adds key · default ·
range · unit.

## Values

No bound of the value library is a limit: every fixed number is a fact of a format or of the value's width, and the
inputs without a bound need none, because parsing works in time linear in the text (REQ-VALUES-PARSE-LINEAR).

| Location | Bound | Class | Decision |
|----------|-------|-------|----------|
| `MacAddress`, `Eui64`, `Uuid`, `Timestamp` text parsing | text length 17, 23, 36; timestamp reads 20 to 35 characters, 19 with the short-form option | `FACT` | Text form of the type ([values § Text forms](values.md#text-forms), [§ Timestamp text](values.md#timestamp-text)), after the whitespace around it is removed |
| Every value text parser (REQ-VALUES-PARSE-SPACE) | whitespace around the text: any amount of space, tab, CR, LF | `UNBOUNDED` | No limit: one pass over the caller's text, no allocation, no amplification (REQ-VALUES-PARSE-LINEAR) |
| `Ipv4Address` text parsing | octet ≤ 255, four octets, no leading zero | `FACT` | Dotted-decimal grammar |
| `Ipv4Address` text parsing | text length: none | `UNBOUNDED` | No limit: a text is refused by its 16th character after the trim; no allocation (REQ-VALUES-PARSE-LINEAR) |
| Refusal input quote length | 32 characters of refused input quoted in a failure message | `PRESENT` | Constant: keeps a message short for any input; the input stays with the caller (REQ-VALUES-PARSE-QUOTE) |
| `Ipv6Address` text parsing | group ≤ 4 digits, at most 8 groups, one `::` | `FACT` | IPv6 text grammar (RFC 4291 § 2.2) |
| `Ipv6Address` text parsing | text length: none; the `::` search reads the whole text | `UNBOUNDED` | No limit: one pass, no allocation, no amplification (REQ-VALUES-PARSE-LINEAR) |
| `from_bytes` binary readers | at least 6, 8, 4, 16, 16 bytes; further bytes ignored | `FACT` | Binary form ([values § Binary forms](values.md#binary-forms)) |
| `Timestamp` factories and arithmetic | signed 64-bit nanoseconds | `FACT` | Width of the value ([values § Time range](values.md#time-range)) |
| `MAX_TEXT_LEN`, `text_len` | 15, 17, 23, 30, 36, 39 characters | `FACT` | Longest text of the type |

## Limits

The limits library bounds only its own messages and its own declarations; none of its bounds is a limit.

| Location | Bound | Class | Decision |
|----------|-------|-------|----------|
| `TableUnit` and `LimitDefinition` text parsing | value text length: none | `UNBOUNDED` | No limit: one forward pass, no allocation on success; a refusal quotes at most 32 characters and suggests from at most 18 fraction digits (REQ-LIMIT-PARSE-COST) |
| `TableUnit` refusal quote cap | 32 characters of input quoted in a refusal | `PRESENT` | Constant: keeps a refusal short for any input; the input stays with the caller (REQ-LIMIT-QUOTE-SAFE) |
| `TableUnit` fraction suggestion cap | 18 fraction digits for a suggestion | `TUNE` | Constant: beyond it the refusal comes without a suggestion; the result (refused) is the same |
| `LimitDefinition` title length cap | 60 characters of a title | `PRESENT` | Constant: one table cell and one help heading; declared by code, not by a user |
| `TableUnit` name and word length caps | 32 characters of a unit name, 16 of a word | `FACT` | Grammar of a declaration, written by code |
| `LimitValue`, `TableUnit` arithmetic | signed 64-bit counts | `FACT` | Width of a value (REQ-PLATFORM-WIDE-COUNTS); overflow refused (REQ-LIMIT-OVERFLOW) |

## Settings

Loader bounds at trust boundaries are declared in the settings limit catalog; fixed format, display, and parser bounds are recorded alongside them.

| Location | Bound | Class | Decision |
|----------|-------|-------|----------|
| `settings.maxFileSize` | `LimitDefinition` (`settings.maxFileSize`) | `INPUT` | Limit (REQ-SETTING-LIMIT-FILE-SIZE): key `settings.maxFileSize` · default `64 MiB` (64× ordinary settings file, 8-core / 16 GB reference machine) · range `1 KiB` – `1 TiB` or `off` · unit `Bytes` |
| `settings.maxJsonDepth` | `LimitDefinition` (`settings.maxJsonDepth`) | `INPUT` | Limit (REQ-SETTING-LIMIT-JSON-DEPTH): key `settings.maxJsonDepth` · default `64` (far above settings nesting) · range `4` – `1,024` or `off` · unit `Count` |
| `settings.folderLockTimeout` | `LimitDefinition` (`settings.folderLockTimeout`) | `TIME` | Limit (REQ-SETTING-LIMIT-LOCK-WAIT): key `settings.folderLockTimeout` · default `2 s` (`2,000 ms`, 20× ordinary save hold) · range `100 ms` – `1 h` (`3,600,000 ms`) or `off` · unit `Duration` |
| `settings.maxGroupFiles` | `LimitDefinition` (`settings.maxGroupFiles`) | `RESOURCE` | Limit (REQ-SETTING-LIMIT-GROUP-FILES): key `settings.maxGroupFiles` · default `1,024` (>10× ordinary group count) · range `1` – `1,000,000` or `off` · unit `Count` |
| `settings.maxTextLength` | `LimitDefinition` (`settings.maxTextLength`) | `INPUT` | Limit (REQ-SETTING-LIMIT-TEXT-LENGTH): key `settings.maxTextLength` · default `1,048,576` (16× longest path-list text) · range `1` – `1,073,741,824` (`2^30`) or `off` · unit `Count` |
| Storage and profile name length cap | 256 UTF-16 code units (ASCII characters for profile names) | `FACT` | Portable file/folder name length cap shared across profiles and storage entries (REQ-SETTING-STORAGE-NAMES, REQ-SETTING-PROFILE-NAMES) |
| Direct storage and layout name cap | 120 characters for direct storage names and layout file/folder names | `FACT` | Leaves portable path headroom for suffixes (`.json`, `.name`, `.<32-hex>.tmp`) (REQ-SETTING-LAYOUT, REQ-SETTING-STORAGE-NAMES) |
| Mapped storage-name prefix length | 100 characters kept before `~<16-hex>` | `FACT` | On-disk mapped storage-name format (REQ-SETTING-STORAGE-NAMES) |
| Name sidecar size cap | 1,024 UTF-8 bytes read from `<storage>.name` (reads at most 1,025 bytes) | `FACT` | 256 UTF-16 code units encode to at most 768 UTF-8 bytes; 1,024 bytes is a format cap with margin that prevents unbounded reads (REQ-SETTING-STORAGE-NAMES) |
| Setting/group/UI/description name validators | input length: none | `UNBOUNDED` | No limit needed on the predicate itself: single linear pass, zero heap allocation (no formal length cap on descriptions); untrusted files and texts are bounded before reaching it by `settings.maxFileSize` and `settings.maxTextLength` (REQ-SETTING-NAME-GRAMMAR) |
| `SettingValue` float label stack buffer | 32-byte stack buffer for default `F64` display label | `FACT` | Longest shortest-round-trip 64-bit float text is 24 characters (REQ-SETTING-VALUE-LABEL) |
| `SettingValue` format stack threshold | 256-byte stack threshold before heap buffer | `TUNE` | Internal stack-use cap per call; does not change formatted output (REQ-SETTING-VALUE-LABEL) |
| Setting refusal quote length | 32 scalar values echoed in setting refusals | `PRESENT` | Constant: matches `Values` and `Limits` quote cap so hostile inputs never flood logs or terminals (REQ-SETTING-QUOTE-SAFE) |
| Setting parser error quote length | 200 scalar values echoed from JSON/serializer parser errors | `PRESENT` | Constant: keeps parser failure explanations readable while bounding echoed untrusted tokens (REQ-SETTING-QUOTE-SAFE) |
| Array text form JSON depth | depth 64 in JSON-array text form (`[1,2]`) | `FACT` | Scalar array text legitimately needs depth 1; constant 64 stops hostile bracket recursion while `settings.maxTextLength` bounds length (REQ-SETTING-TEXT-CODEC) |
| Setting JSON node decoder | node element/string size: none inside node decoder | `UNBOUNDED` | Bounded at every entry boundary (`SettingsManager::load` and external JSON config loaders enforce `settings.maxFileSize` and `settings.maxJsonDepth` before building the node) (REQ-SETTING-JSON-CODEC, REQ-SETTING-LIMIT-FILE-SIZE) |
| Sequential file read buffer sizing | `4 KiB` to `4 MiB` sequential read buffer sized to file length | `TUNE` | Avoids allocating 4 MiB buffers for small settings files while reading large files in few syscalls; `settings.maxFileSize` bounds bytes read |
| Temp file ID length | `32` lower-case hex digits in `<target>.<32-hex>.tmp` | `FACT` | On-disk temporary file format recognized during cleanup so foreign `.tmp` files survive (REQ-SETTING-SAVE) |
| Bounded stream reader | delivers at most `max_bytes + 1` bytes | `TUNE` | Detects stream growth past `settings.maxFileSize` by reading at most 1 extra byte instead of buffering unbounded input (REQ-SETTING-LIMIT-FILE-SIZE) |
| JSON depth probe chunk buffer | `4,096`-byte chunk buffer | `TUNE` | Constant-memory linear bracket/string scan on the cold parse-error path to diagnose `settings.maxJsonDepth` hits (REQ-SETTING-LIMIT-JSON-DEPTH) |
| `SettingsManager` unbounded JSON depth | `1,000,000` JSON parser depth when `settings.maxJsonDepth` is `off` | `TUNE` | Iterative parser cap protecting against pathological nesting when depth limiting is switched off (REQ-SETTING-MANAGER, REQ-SETTING-LIMIT-JSON-DEPTH) |
| Folder lock retry backoff | `1 ms` doubling up to `64 ms` between lock attempts | `TUNE` | Backoff cadence inside `settings.folderLockTimeout`; does not change timeout ceiling or outcome (REQ-SETTING-LIMIT-LOCK-WAIT) |
| Similar setting name search | edit distance `<= max(2, query.len() / 4)`, result count `max >= 1` | `PRESENT` | Typo-suggestion tolerance and caller-requested suggestion count for "did you mean" hints (REQ-SETTING-SUGGEST-NAMES) |
| Orphan value JSON depth | `effective_json_max_depth - 1` | `FACT` | Reserves 1 nesting level for the enclosing group JSON object so the saved group file stays within `settings.maxJsonDepth` (REQ-SETTING-ORPHAN-EDIT) |
| Profile base lock wait | `settings.folderLockTimeout` default (`2 s`) | `TIME` | Reuses the `2 s` default of `settings.folderLockTimeout` on `.profiles.lock` before any manager is open (REQ-SETTING-LIMIT-LOCK-WAIT, REQ-SETTING-PROFILES) |
| Profile directory copy | file count and file size: none | `UNBOUNDED` | Recorded reason: copies the user's own existing profile directory locally (skipping the layout lock file), not untrusted external input (REQ-SETTING-PROFILES) |

## Core

Trust-boundary limits declared by the core library plus representation, tuning, and unbounded-with-reason boundaries. Full help texts for all ten core limits live in [core-primitives § Core limit catalog](core-primitives.md#core-limit-catalog).

| Location | Bound | Class | Decision |
|----------|-------|-------|----------|
| `reassembly.maxStreamBufferSize` | `LimitDefinition` (`reassembly.maxStreamBufferSize`) | `RESOURCE` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-REASSEMBLY-LIMIT-STREAM-BUF): key `reassembly.maxStreamBufferSize` · default `1 MiB` (16× 64 KiB generic message, 8-core / 16 GB reference machine) · range `4 KiB` – `1 GiB` or `off` · unit `Bytes` |
| `reassembly.maxStreamPduSize` | `LimitDefinition` (`reassembly.maxStreamPduSize`) | `INPUT` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-REASSEMBLY-LIMIT-STREAM-PDU): key `reassembly.maxStreamPduSize` · default `64 KiB` (covers ordinary framed messages) · range `1 KiB` – `1 GiB` or `off` · unit `Bytes` |
| `reassembly.maxStreamRebases` | `LimitDefinition` (`reassembly.maxStreamRebases`) | `RESOURCE` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-REASSEMBLY-LIMIT-REBASES): key `reassembly.maxStreamRebases` · default `64` (>10× ordinary 0–3 rebuilds) · range `1` – `65,536` or `off` · unit `Count` |
| `reassembly.maxPendingDatagrams` | `LimitDefinition` (`reassembly.maxPendingDatagrams`) | `RESOURCE` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-REASSEMBLY-LIMIT-PENDING): key `reassembly.maxPendingDatagrams` · default `1,024` (>10× busy-link in-flight datagrams) · range `1` – `1,048,576` or `off` · unit `Count` |
| `reassembly.maxFragmentStorage` | `LimitDefinition` (`reassembly.maxFragmentStorage`) | `RESOURCE` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-REASSEMBLY-LIMIT-STORAGE): key `reassembly.maxFragmentStorage` · default `64 MiB` (1,024 × 64 KiB IP datagrams) · range `1 MiB` – `1 TiB` or `off` · unit `Bytes` |
| `reassembly.maxFragmentsPerDatagram` | `LimitDefinition` (`reassembly.maxFragmentsPerDatagram`) | `INPUT` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-REASSEMBLY-LIMIT-FRAGS): key `reassembly.maxFragmentsPerDatagram` · default `8,192` (max 8-byte IP fragments in 65,536 B) · range `1` – `1,000,000` or `off` · unit `Count` |
| `packet.maxProtocolDepth` | `LimitDefinition` (`packet.maxProtocolDepth`) | `INPUT` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-PACKET-LIMIT-PROTO-DEPTH): key `packet.maxProtocolDepth` · default `64` (allows encapsulation while bounding native stack) · range `4` – `256` or `off` · unit `Count` |
| `valuecache.maxRows` | `LimitDefinition` (`valuecache.maxRows`) | `RESOURCE` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-VCACHE-LIMIT-ROWS): key `valuecache.maxRows` · default `100,000,000` (~4 GB at 40 B fixed-width row) · range `1` – `1,099,511,627,776` (`2^40`) or `off` · unit `Count` |
| `frames.maxCachedPayload` | `LimitDefinition` (`frames.maxCachedPayload`) | `RESOURCE` | Limit (REQ-STACK-LIMIT-CATALOG; enforcement in `PACKET` / Sources): key `frames.maxCachedPayload` · default `4 GiB` · range `1 B` – `1 PiB` (`2^50`) or `off` · unit `Bytes` |
| `frames.maxInterfaces` | `LimitDefinition` (`frames.maxInterfaces`) | `RESOURCE` | Limit (REQ-STACK-LIMIT-CATALOG, REQ-PACKET-LIMIT-INTERFACES): key `frames.maxInterfaces` · default `1,048,576` (16 × 65,536 pcapng interfaces) · range `1` – `9,223,372,036,854,775,806` (max finite 64-bit limit value) or `off` · unit `Count` |
| Core name validators | input length: none | `UNBOUNDED` | No limit needed: single linear pass, zero heap allocation, no backtracking (REQ-STACK-NAME-GRAMMAR) |
| LZ4 block codec bounds | `0x7E000000` (2,113,929,216 B), min match `4`, `MFLIMIT = 12`, `LASTLITERALS = 5`, 16-bit offset `1..65535` | `FACT` | Raw LZ4 block specification limits; output size bounded by caller-supplied buffer (REQ-STACK-LZ4-CODEC) |
| LZ4 hash table sizing | log `16` (65,536-entry / 256 KiB per-thread hash table), miss acceleration step `1..16` | `TUNE` | Compression speed/ratio tuning; does not affect decompression compatibility (REQ-STACK-LZ4-CODEC) |
| `Xoroshiro128PlusPlus` bulk threshold | `32` bytes (4 lanes × 8 B), rotations `17`, `49`, `28`, shift `21` | `FACT` | Fixed generator specification and bulk-fill cutover determining reproducible output bytes (REQ-STACK-PRNG-SEQUENCE) |
| Statistics saturation counters | unsigned 64-bit (`2^64 - 1`) | `FACT` | Public error/skip statistics saturate at 64-bit unsigned maximum (REQ-STACK-SOURCE-CONTRACTS, REQ-STACK-LISTENER-EXPORTER, REQ-PACKET-TRY-PARSE) |
| Export entry segment length | `255` characters per path segment | `FACT` | Maximum filename component length on NTFS, ext4, and APFS (REQ-STACK-EXPORT-TARGET) |
| Frame slab allocator bounds | `1 KiB` – `16 MiB` (or `0` = off); bypass `> slab_size / 4` | `TUNE` | Opt-in developer configuration bounding per-slab memory pinning; not read from untrusted input (REQ-PACKET-FRAME-SLAB) |
| `FrameInterfaceRegistry` table growth | initial `4`, doubling on growth | `TUNE` | Amortized O(1) append growth; does not bound registration count (`frames.maxInterfaces` bounds untrusted capture interfaces) (REQ-PACKET-LIMIT-INTERFACES) |
| `RandomAccessFrameSource::frames_by_id` | cancellation checked before first ID and at least once per `64` IDs | `TUNE` | Responsiveness cadence during batch range reads (REQ-STACK-SOURCE-CONTRACTS) |
| `FileSourceOptions::preload_budget` | optional byte budget (`None` = never preload) | `RESOURCE` | Enforced per capture source; core contract preserves distinct `None` ("never preload") vs finite budget (REQ-STACK-SOURCE-CONTRACTS) |
| Chunked outer table shift range | `4..=20` (`16` to `1,048,576` slots per inner chunk) | `TUNE` | Developer-selected chunk exponent; fixed validation bounds of the chunked container (REQ-STACK-CHUNKED-OUTER) |
| `ChunkedGrowOnlyStore`, `ChunkedAppendOnlyStore` | row count unbounded inside store | `UNBOUNDED` | Recorded reason: low-level storage building block; each owner enforces its own trust-boundary limit (`valuecache.maxRows`, `frames.maxCachedPayload`, or capture lifetime) (REQ-STACK-CHUNKED-STORE) |
| `EffectStore` default chunk shift | `14` (`16,384` packed rows per chunk) | `TUNE` | Internal chunk size tuning; configurable in `4..=20` (REQ-PACKET-EFFECT-STORE) |
| `EffectStore` row retention | capture/session lifetime (no eviction cap) | `RETENTION` | Recorded reason: evicting an older packet's effect silently alters replay results; cleared as a whole when the capture or session resets (REQ-PACKET-EFFECT-STORE) |
| `TwoQueueCache` initial map capacity | `16` entries initial map capacity | `TUNE` | Avoids over-allocating hash maps when weight budgets are measured in bytes (REQ-STACK-TWO-QUEUE-CACHE) |
| `TwoQueueCache` budgets (`max_weight`, `a1_in_max_weight`, `ghost_max_weight`) | caller-configured non-negative 64-bit budgets (standard 2Q: `25 %` A1in, `50 %` ghost — `FACT` from Johnson & Shasha 2Q) | `RESOURCE` | Generic weighted-cache mechanism provided by Core; concrete capture-cache budgets enforced via `frames.maxCachedPayload` (REQ-STACK-TWO-QUEUE-CACHE) |
| Roaring container format bounds | `4,096` sorted `u16` values, `1,024` × `u64` words (`8,192` B), 16-bit low chunk (`65,536` values) | `FACT` | Standard Roaring bitmap format constants (`2 * 4,096 == 8,192` crossover) (REQ-INDEX-ROARING-BITMAP) |
| Roaring array SIMD linear-scan threshold | `32` elements | `TUNE` | Internal crossover between linear SIMD scan and binary search; does not change results (REQ-INDEX-ROARING-BITMAP) |
| `RoaringBitmap` value width | 64-bit unsigned | `FACT` | Supports full 64-bit `PacketId` space (REQ-INDEX-ROARING-BITMAP, REQ-PLATFORM-WIDE-COUNTS) |
| `PacketIndex` presence bitmaps | capture/session lifetime (no eviction cap; per-65,536-packet chunk run-optimization) | `RETENTION` | Recorded reason: evicting presence bits silently drops matching packets from filters; lifetime follows the capture/session (REQ-INDEX-PACKET-INDEX) |
| IPv4 / IPv6 reassembly max datagram length | `65,535` bytes (16-bit IP length) | `FACT` | IP wire-format maximum datagram length; custom protocols set their own 64-bit `max_datagram_length` (REQ-REASSEMBLY-FRAG-KEYS) |
| Fragment non-last alignment | `>= 1` (`1` for IP presets; `16` for SOME/IP-TP) | `FACT` | Protocol wire-format fragment offset granularity, not a user limit (REQ-REASSEMBLY-FRAG-KEYS) |
| Length-prefix width & wire PDU maximum | length width `1`, `2`, or `4` bytes; wire PDU max `> 0` | `FACT` | Wire framing format facts; stream PDU size bounded by `reassembly.maxStreamPduSize` (REQ-REASSEMBLY-PDU-DETECT, REQ-REASSEMBLY-LIMIT-STREAM-PDU) |
| `SequenceStreamBuffer` serial-number window & contributor compaction | 32-bit RFC 1982 serial-number arithmetic (`< 2^31` span) — `FACT`; contributor compaction when consumed prefix exceeds `32` and half the list — `TUNE` | `FACT` / `TUNE` | TCP/32-bit sequence wire semantics; contributor list size bounded by `reassembly.maxStreamBufferSize` (REQ-REASSEMBLY-STREAM-BUF) |
| Field scalar format scratch & hex length | `64` bytes stack format buffer (`FACT`); 64-bit hex length overflow check | `FACT` | Largest canonical scalar text is 39 chars (IPv6); not an external-input limit (REQ-FIELD-VALUE-FORMAT) |
| `FieldBody` slot index capacity & lazy populator cap | `65,534` fields (`u16` minus 2 sentinels), `32,767` lazy registrations (`0x7FFF`) | `INPUT` (fixed internal cap) | Bounds per-packet tree size (`u16` slot indices) and lazy callback count; enforced on append (REQ-FIELD-STORAGE-REUSE, REQ-PACKET-TRY-PARSE) |
| `FieldStorage` & chunk sizing | first chunk `16`, follow-up chunk `16`, retained slots `64`, initial lazy registry capacity `4` | `TUNE` | Internal memory reuse and cache tuning; does not alter consumer results (REQ-FIELD-STORAGE-REUSE) |
| `FieldWatch` inline span limit | `16` field IDs | `TUNE` | Internal linear-scan vs stack-sized bitset crossover; does not alter acceptance results (REQ-FIELD-WATCH) |
| Mutable descendant iterator inline stack | `16` stack entries (`32` B) before heap spill | `TUNE` | Mutable descendant iterator stack threshold; spills automatically for deeper trees (REQ-FIELD-ITERATION) |
| Derived buffer table cap | `255` derived buffers per packet (`BufferBindFailure::TableFull`) | `FACT` | Packed 8-bit buffer index in effect-layer key (`bits 31..24`; REQ-FIELD-WRITE-CURSOR, REQ-PACKET-BUFFERS) |
| Lazy-writer spin threshold | `256` spin iterations before yielding | `TUNE` | Post-seal lazy-writer contention spin backoff (REQ-PACKET-LAZY-CONCURRENCY) |
| Per-packet field slot cap | `65,534` (`0xFFFE`) total slots; `65,533` regular fields (last slot reserved for `packet.error`) | `FACT` | 16-bit slot index format reserving `0xFFFF` and `0xFFFE`; overflow records `packet.error` and increments `error_count` (REQ-PACKET-TRY-PARSE, REQ-FIELD-STORAGE-REUSE) |
| Dense `u64` dispatch cache domain cap | `65,536` (`1..=65,536` dense array length) | `FACT` | Maximum key range of a 16-bit protocol field (`EtherType`, port); wider keys use sparse caches (REQ-STACK-PROTOCOL-TABLES) |
| `ValueCache` chunk shift bounds | `4..=20` (`16` to `1,048,576` rows/chunk; default `12` = `4,096`) | `TUNE` | Developer-selected chunk exponent matching chunked outer table; bounds inner chunk allocation size without altering query results (REQ-VCACHE-CONFIG) |
| `ValueCache` probe threshold & series growth | `16` series linear-probe threshold; initial series buffer `4` doubling | `TUNE` | Internal lookup-probe shape and list-growth tuning; does not alter recorded values (REQ-VCACHE-ENGINE) |
| `ValueCache` variable-width payload byte weight (`String`, `Bytes`) | bounded by row count (`valuecache.maxRows`), no separate byte-weight cap inside `ValueCache` | `UNBOUNDED` | Recorded reason: `valuecache.maxRows` bounds total accepted rows across all series; individual `String`/`Bytes` field sizes are bounded upstream by capture frame, stream PDU, and datagram reassembly limits (REQ-VCACHE-LIMIT-ROWS) |

## Filter

Trust-boundary limits declared by the filter library. Full seven-part limit texts live in [filter reference § Filter limit catalog](filter.md#filter-limit-catalog).

| Location | Bound | Class | Decision |
|----------|-------|-------|----------|
| `filter.maxExpressionLength` | `LimitDefinition` (`filter.maxExpressionLength`) | `INPUT` | Limit (REQ-FILTER-LIMIT-EXPRESSION-LEN): key `filter.maxExpressionLength` · default `65,536` UTF-8 bytes · range `1` – `2,147,483,647` or `off` · unit `Count` |
| `filter.nesting` | `LimitDefinition` (`filter.nesting`) | `INPUT` | Limit (REQ-FILTER-LIMIT-NESTING): key `filter.nesting` · default `64` (bounds recursive parse and eval depth) · range `1` – `2,147,483,647` or `off` · unit `Count` |
| `filter.terms` | `LimitDefinition` (`filter.terms`) | `INPUT` | Limit (REQ-FILTER-LIMIT-TERMS): key `filter.terms` · default `1,024` (bounds predicate/boolean tree growth) · range `1` – `2,147,483,647` or `off` · unit `Count` |
| `MatchCache` verdict bitmaps (`evaluated`, `matched`) | capture/filter lifetime (no separate eviction cap) | `RETENTION` | Recorded reason: stateless forward-only callers disable the cache via `enable_match_cache = false`; stateful filters (`flank`) require verdict history until `reset_state` or drop so re-queries never replay the state machine |
| `FilterEvalContext` per-packet scratch traversal (BFS queue init `32`, scope hits init `8`) | bounded by packet field count (`<= 65,534` slots); initial capacities `32` / `8` doubling on demand (`TUNE`) | `RESOURCE` / `TUNE` | Recorded reason: packet traversal is bounded upstream by packet field storage; scratch buffers clear packet references after each evaluation and retain high-water breadth |
| Fixed-width value slice scratch | `16` bytes stack buffer | `FACT` | Maximum fixed-width wire size across all field types (`IPv6Address` and `Uuid` = 16 B) (REQ-FILTER-ACCESSORS) |
| Flank window time/packet range | `< 2^63 - 1` ns (~292 years); 64-bit unsigned packet count | `FACT` | Representable signed 64-bit nanosecond duration and 64-bit packet-ID space (REQ-FILTER-LITERALS, REQ-PLATFORM-WIDE-COUNTS) |
| Slice bounds and scope occurrence | 64-bit unsigned (`u64`) | `FACT` | Byte offset and occurrence index width (REQ-FILTER-GRAMMAR, REQ-FILTER-SCOPE-SYNTAX) |
| `in { ... }` set item count | unbounded by `filter.terms` (whole set counts as 1 term) | `UNBOUNDED` | Recorded reason: total source size is already bounded up front by `filter.maxExpressionLength`; treating a set as one term lets users write large value lists instead of deep `or` chains (REQ-FILTER-LIMIT-EXPRESSION-LEN, REQ-FILTER-LIMIT-TERMS) |
| Token buffer initial capacity | `16` tokens | `TUNE` | Initial token-list sizing before normal growth; total token count is bounded upstream by `filter.maxExpressionLength` (REQ-FILTER-LEXER-TOKENS, REQ-FILTER-LIMIT-EXPRESSION-LEN) |
| `FilterNameCatalog::suggest` edit-distance threshold & stack scratch | edit distance `1` (≤4), `2` (≤10), `3` (>10) — `PRESENT`; 384-int stack row threshold (`<= 127` chars) before heap — `TUNE` | `PRESENT` / `TUNE` | Typo-suggestion tolerance and stack-frame sizing on the cold compile-error path; no user limit needed (REQ-FILTER-NAME-CATALOG) |
| Linear-time regex compile size cap (`regex::RegexBuilder`) | `10 MiB` compiled regex size / `2 MiB` DFA cache (default `regex` crate bounds) | `TUNE` / `RESOURCE` | Compile-time memory protection against hostile repetition patterns (`a{1000000}`); returns `InvalidValue` at compile time without runtime timeouts (REQ-FILTER-GRAMMAR) |
