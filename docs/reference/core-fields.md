<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Core fields reference

Exact discriminants, ordering rules, formatting rules, size hints, storage layouts, cursors, display lines, observers,
and fault strings for core packet fields.

## Field types

Closed 13-value discriminant:

| Value | Name | Payload width / kind | Default / `None` behavior |
|-------|------|----------------------|---------------------------|
| `0` | `None` | Empty (container / grouping field) | `FieldValue::None`, `FieldValueData::None` |
| `1` | `I64` | Signed 64-bit integer | Extracted only as `I64` |
| `2` | `U64` | Unsigned 64-bit integer | Extracted only as `U64` |
| `3` | `F64` | IEEE-754 64-bit binary floating point (raw 64-bit pattern stored) | Extracted only as `F64` |
| `4` | `String` | Direct UTF-8 text or deferred text | Empty string `""` is valid; `Option::None` convenience maps to `FieldValue::None` |
| `5` | `Bytes` | Byte slice `(buffer, offset, length)` | Empty slice is valid; `Option::None` convenience maps to `FieldValue::None` |
| `6` | `MacAddress` | 48-bit MAC address | Inline 64-bit raw value |
| `7` | `IPv4Address` | 32-bit IPv4 address | Inline 32-bit raw value |
| `8` | `IPv6Address` | 128-bit IPv6 address | Inline `(high: u64, low: u64)` |
| `9` | `Eui64` | 64-bit EUI-64 identifier | Inline 64-bit raw value |
| `10` | `Uuid` | 128-bit UUID | Inline `(high: u64, low: u64)` |
| `11` | `Timestamp` | Signed 64-bit nanosecond UTC timestamp | Inline `i64` nanoseconds |
| `12` | `Bool` | Boolean (`false` = `0`, `true` = `1`) | Extracted only as `Bool` |

**Convenience widening rules** (`From` conversions into `FieldValue`): signed integers (`i8`, `i16`, `i32`, `i64`)
widen to `I64`; unsigned integers (`u8`, `u16`, `u32`, `u64`) widen to `U64`; `f64` maps to `F64`; `bool` maps to
`Bool`; `Option::None` for optional string or byte slice maps to `FieldValue::None`.

## Ordering rules

1. **Custom representation isolation:** `FieldValue` equality, hashing, and ordering delegate exclusively to `FieldValueData`
   and ignore `CustomRepresentation`.
2. **Value equality (`Eq`) and hashing (`Hash`):**
   - Different `FieldType` values are **never equal**.
   - `None == None`.
   - `F64`: exact IEEE-754 64-bit bit-pattern equality (`+0.0 != -0.0`; `NaN == NaN` when raw bits match).
   - `String`: ordinal content equality (evaluates deferred strings).
   - `Bytes`: byte-by-byte content equality and content hashing regardless of backing buffer or slice offset.
   - All other scalar/address/UUID/timestamp/bool types: exact bit equality.
3. **Total ordering (`Ord`):**
   - **Same type:** `None` → `Equal`; `I64` and `Timestamp` → signed integer order; `F64` → total floating-point order
     (`NaN` sorts below `-Infinity` and all numbers; `NaN` compares equal with `NaN`; `-0.0` compares equal with `+0.0`); `String`
     → ordinal; `Bytes` → unsigned byte lexicographic; `IPv6Address` / `Uuid` → 128-bit unsigned big-endian order; remaining
     inline types → unsigned integer order.
   - **Cross-type numeric family (`I64`, `U64`, `F64`):**
     - `I64` vs `U64`: every negative `I64 < U64`; non-negative `I64` compares directly as `u64`.
     - `I64` vs `F64`: `NaN` or `< i64::MIN` → `I64 > F64`; `>= 2^63` (`9223372036854775808.0`) → `I64 < F64`; otherwise
       truncate `F64` to `i64`, compare integer parts first, and on tie compare `(truncated as f64)` to `F64`. Preserves full
       64-bit precision above `2^53`.
     - `U64` vs `F64`: `NaN` or `< 0.0` → `U64 > F64`; `>= 2^64` (`18446744073709551616.0`) → `U64 < F64`; otherwise truncate
       `F64` to `u64`, compare integer parts first, and on tie compare `(truncated as f64)` to `F64`.
   - **Cross-type address pairs:**
     - `MacAddress` vs `Eui64`: compared by raw unsigned 64-bit value. Both share order-family rank `6` (`MacAddress`), so
       neither sorts across `IPv4Address` or `IPv6Address`.
     - `IPv4Address` vs `IPv6Address`: `IPv4Address` always sorts before `IPv6Address` (`-1`).
   - **Unrelated families:** ordered by order-family discriminant rank (`0: None`, `1: I64`, `2: U64`, `3: F64`,
     `4: String`, `5: Bytes`, `6: MacAddress / Eui64`, `7: IPv4Address`, `8: IPv6Address`, `10: Uuid`, `11: Timestamp`,
     `12: Bool`). Note that within `{I64, U64, F64}` cross-type comparisons use exact mathematical value rather than rank.

## Formatting and size hints

Format strings and locale providers are ignored; every value has one locale-independent form.

| Type | Canonical text form | Formatted length hint |
|------|---------------------|---------------------------|
| Custom representation present (`FieldValue` only) | Exact text of `CustomRepresentation` (evaluates deferred text) | Exact length (`true`) |
| `None` | `""` (empty) | `0` (`true`) |
| `Bool` | `"True"` or `"False"` | `4` or `5` (`true`) |
| `I64` / `U64` | Invariant base-10 integer | `20` (tight upper bound, `true`) |
| `F64` | Invariant shortest round-trip float | Unknown (`false`, `size = 0`) |
| `String` | Exact string content (evaluates deferred text) | Exact length (`true`) |
| `Bytes` | Uppercase hex byte pairs separated by single spaces (`"0A FF 00"`); empty → `""` | `0` if empty, else `3 * len - 1` (`true`; `false` on integer overflow) |
| `MacAddress` | Uppercase colon-separated (`XX:XX:XX:XX:XX:XX`) | `17` (`true`) |
| `IPv4Address` | Dotted decimal (`a.b.c.d`) | Exact length `7..=15` (`true`) |
| `IPv6Address` | RFC 5952 compressed uppercase (matching `REQ-VALUES-IPV6-TEXT`) | Exact length `2..=39` (`true`) |
| `Eui64` | Uppercase colon-separated 8 bytes | `23` (`true`) |
| `Uuid` | Uppercase hyphenated 8-4-4-4-12 (matching `REQ-VALUES-UUID-TEXT`) | `36` (`true`) |
| `Timestamp` | Fixed UTC ISO-8601 (`YYYY-MM-DDTHH:MM:SS.nnnnnnnnnZ`) | `30` (`true`) |

- **Short-buffer rule:** When the caller's destination buffer is smaller than required, formatting returns `false` with `0`
  units written and leaves the buffer unmodified (no partial writes, including UTF-8 encoding of multi-byte strings).
- **Stack scalar scratch limit (`FACT`):** `64` bytes covers the largest canonical
  scalar text (`IPv6Address` = `39`, `Uuid` = `36`, `Timestamp` = `30`, `F64` ≤ `24`, `I64`/`U64` ≤ `20`, `Bool` ≤ `5`).

## Deferred text and fault containment

See also [concepts § Deferred texts](../concepts.md#deferred-texts).

| Item | Exact value / rule |
|------|--------------------|
| Fallback display text (`FORMAT_FAILED_TEXT`) | `"<text unavailable: formatter failed>"` |
| Earlier-fault error message | `"The formatter of this text failed in an earlier read."` |
| Error codes (`LazyStringErrorCode`) | `None = 0`, `FactoryFaulted = 1` |
| `LazyStringError` fields | `code: LazyStringErrorCode`, `message: String` (`""` when `None`) |
| Absent vs empty | Absent (`is_absent == true`, `is_empty == true`, `len == 0`, `as_str == ""`) vs `LazyString::empty()` (`is_absent == false`, `is_empty == true`, `len == 0`) |
| Empty factory output | Stored as `""`, never treated as absent or fault |
| Equality & comparison | Ordinal on evaluated text; absent equals only absent and sorts before every present value (including `""`) |
| `append` / `prepend` | If either side is absent or a direct empty string, returns the other side unchanged without evaluating a deferred side; otherwise evaluates both and concatenates eagerly |
| Fault persistence | A private failure state distinguishes a faulted formatter from a legitimate string equal to `FORMAT_FAILED_TEXT`; once a deferred text faults, unchecked display access returns `FORMAT_FAILED_TEXT` without panicking and checked reads return `Err(FactoryFaulted)` on every subsequent read |

## Display line

1. **Invalid / absent cursor:** `""` (`0` written).
2. **Non-root cursor on a `FieldTreeMode::Skip` packet** (only root index `0` has a body): field display label (`ui_name`) alone (or `""`
   when field ID is unknown to the stack).
3. **Precedence for a valid cursor with a stored body:**
   - **Rule 1:** If custom text is present, emit custom text alone (even if `""`).
   - **Rule 2:** Else if `value.field_type() == FieldType::None`, emit `label` alone (`""` when unknown).
   - **Rule 3:** Else if `label` is non-empty, emit `<label>: <value>` (separator `": "`, value formatted via
     `FieldValue` — preferring custom representation over raw `FieldValueData`); if `label` is empty (unknown ID), emit `<value>`
     alone without a leading `": "`.
4. **Escaping (`Security:`):** Display lines are **never escaped** by Core. Downstream consumers (terminal UI, CSV/Text
   exporters, HTML) apply target-appropriate escaping.
5. **Short buffer:** Formatting into a caller buffer returns an error (`0` written) when the destination buffer is too small (buffer contents
   are unspecified on failure).

## Field watch and observer contract

| Item | Exact value / rule |
|------|--------------------|
| Inline watch span threshold | `16` (`TUNE` constant): `1` ID → `One` (0 alloc); `2..=16` IDs → linear scan over copied ID array; `> 16` IDs → stack-sized bitset `(stack.field_count() + 63) / 64` × `u64` |
| `FieldWatch` validation | Rejects empty ID slice and any ID `>= stack.field_count()` |
| `FieldWatch::for_extraction` | Accepts strictly the requested field IDs (zero spurious callbacks for unrelated sibling fields of the same protocol); retains requested IDs for `ParsePlan`; precomputes an O(1) lazy-container expansion bitmap once at construction; tracks `wants_error` if `packet.error` was requested |
| `FieldWatch::expands` | Precomputed O(1) bitset test at watch construction (`0` stack lookups, `0` loops, `0` allocs during parse): `All` → `true`; `None` → `false`; `Only` → `true` when container ID watched, container shares a watched field's `IndexGroupId`, or container's declared lazy-produced index groups intersect a watched field's `IndexGroupId`; `ForExtraction` → `true` when container ID watched, container shares a requested field's `IndexGroupId`, container's declared lazy-produced index groups intersect a requested field's `IndexGroupId`, container is `protocol-local` and owned by a requested field's protocol, container is open/undeclared (safe extension fallback), or `wants_error` is set (leaves disjoint declared-group containers—even in the same protocol—and foreign `protocol-local` containers closed). Paired with an O(1) `wants_group(group_id)` bitset on the eager write cursor so dissectors marking eager index-group presence can realize demanded lazy fields immediately inline |
| `FieldWatch` equality | Same shape, single ID, extraction/error flags, and ordered ID list (`(a, b) != (b, a)`) |
| `FieldObserver` order | `begin_packet(id, timestamp)` → `on_field(visit)` (for each watched non-root field) → `end_packet(id, complete)` (exactly once per `begin_packet`) |
| Observer fault containment | Fault in `begin_packet` or `on_field` is contained, recorded as `packet.error` / `error_count`, mutes further `begin_packet`/`on_field` for that packet, and still calls `end_packet(id, false)`; fault in `end_packet` is recorded and does not suppress remaining observers |
| `FieldVisit` fields | `packet_id`, `field_id`, `value` (`&FieldValue`), `custom_text` (`&LazyString` — do not evaluate inside `on_field`, defer to `end_packet`), `field: Option<Field<'_>>` (`Some` in Build mode, `None` in Skip mode) |

## Field storage constants

| Item | Value | Classification | Meaning |
|------|-------|----------------|---------|
| Reserved slot sentinels (`NULL_INDEX` / `SKIP_STORAGE_INDEX`) | `0xFFFF` / `0xFFFE` | `FACT` | Reserved 16-bit sentinel indices leaving `65,534` addressable field slots (`0..=65,533`) |
| First chunk size | `16` slots | `TUNE` | Holds root + materialized frame (7-field budget) + classic CAN packet without follow-up chunk |
| Follow-up chunk size | `16` slots | `TUNE` | Follow-up chunk granularity; chunks never move once published |
| Retained slots across recycle | `64` slots (`4` chunks) | `TUNE` | Maximum follow-up slots retained per packet across recycle (initial descriptor list capacity `4`) |
| Lazy populator registry cap | `32,767` (`0x7FFF`) | `FACT` | Combined short (`1..0x7FFF`) + explicit (`0x8001..0xFFFF`) lazy registrations per packet (initial capacity `4`, `TUNE`) |

## Cursors, iterators, and dispatch reference

### Read cursor (`Field`) and iterators

| Capability | Behavior |
|------------|----------|
| Handle size & identity | Compact lifetime-bound cursor (`16` bytes: packet borrow + storage index + `FieldId`); equality/hash compare packet identity and storage index |
| Stale handle policy | Rust lifetime `&'a Packet` makes stale handles compile-time impossible across packet recycle |
| Skip-mode cursor | `has_field_tree() == false`; only root (`storage_index == 0`) has readable value/custom text; non-root reads return `None`/`Err`, navigation and iterators yield empty |
| `children(materialize)` | Direct children in sibling order (`first_child` → `next_sibling`); O(1) per step, 0 alloc |
| `descendants(materialize)` | All descendants in DFS pre-order (root excluded); stackless parent/next-sibling climb, 0 alloc at any depth |
| `dfs(materialize)` | Whole packet in DFS pre-order (root included); stackless climb, 0 alloc at any depth |
| `flat(materialize)` | Whole packet in linear storage index order `0..field_count` (root included); dynamic `field_count` check visits lazily appended children when index reaches them |

### Write cursor (`MutField`) and dispatch rules

| Capability | Behavior |
|------------|----------|
| Tree insertion | `append` (last child), `prepend` (first child), `insert_after` (next sibling; returns error on root). Each supports custom text and lazy container registration (container value as input or explicit `input` + `shared`) |
| Custom-text gating | `wants_custom_text(field_id)` is `true` iff a field tree is built, an attached value cache records display text for `field_id`, or an observer requested display text (`ParseObserver::display_text`). Lazy-formatter overloads skip capture and formatting when `false` |
| Mutable iterators | `MutField::children(materialize)` reads `next_sibling` live on each step (sees newly inserted siblings); `MutField::descendants(materialize)` uses an inline 16-entry stack (spilling to heap above depth 16) capturing `next_sibling` at pop time |
| Packet summary | `set_packet_info`, `append_packet_info`, `prepend_packet_info`, `packet_info`; final at seal (post-seal writes refused) |
| Buffer binding & effect keys | `bind_buffer` attaches owned derived bytes (max 255 buffers/packet; `BufferBindFailure::TableFull` or `BufferBindFailure::Sealed`); `bound_bytes` reports total bound bytes; `effect_layer_key` packs `(buffer_index << 24) | offset` |
| Table dispatch (`call_next_protocol*`) | Five key types (`U64`, `String`, `Bytes`, `Bool`, `Any`) plus cached `u64` dispatch, direct protocol call, and heuristic table call. Config faults (invalid/unregistered table or wrong key type → `ProtocolTableMissing`) return `ParseError`. Key/heuristic miss returns `ParseOutcome::NotDispatched` without allocating or copying context |
| Multi-match `packet.choice` | `>= 2` protocols on one key create a `packet.choice` container (custom text `"Choice: <table_name>: <key>"` when `wants_custom_text` is `true`, key `"*"` for `Any`), dispatch all alternatives with the same `data` and `DispatchContext`, ignore individual alternative errors, and return `Consumed(max_consumed)` (`Consumed(0)` if none consumed) |
