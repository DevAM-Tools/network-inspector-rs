<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Core ValueCache reference

Exact configuration defaults, capture modes, series column rules, snapshot search/iteration contracts, type mappings, and
recording limits for the columnar value cache.

## Configuration and series types

### `ValueCaptureMode`

| Value | Name | Semantics |
|-------|------|-----------|
| `0` | `FirstOccurrence` | Default; stores only the first occurrence per consecutive packet ID (skips row if `packetId == lastPacketId`) |
| `1` | `AllOccurrences` | Stores every occurrence in a packet as its own adjacent row sharing the same packet ID and timestamp |

- **Note on ordering:** Parse-time recording sees append/prepend/insert call order, whereas `ValueCache::record_packet`
  walks flat field-storage order (`Packet::iter_fields_flat`, matching sequential field lookup order); after
  `prepend` or deferred lazy expansion, the first occurrence can differ between the two paths.
- **`ValueCacheFieldConfig`:** `(field_id, capture_mode = FirstOccurrence, record_value = true, record_custom_text = false, record_custom_representation = false)`. At least one of the three `record_*` flags must be `true`.
- **`ValueCacheGroupConfig`:** `(group_id, capture_mode = FirstOccurrence, record_value = true, record_custom_text = false, record_custom_representation = false)`. Expanded once at cache construction against the immutable stack; explicit field configs take precedence per individual series (value, custom text, custom representation independently); empty groups create no series.
- **`ValueCacheBuildOptions`:**
  - `record_all_fields` (`bool`, default `false`): lazily creates payload series only for fields that appear during recording; never pre-creates empty series and never auto-creates custom-text or custom-representation series.
  - `default_capture_mode` (`ValueCaptureMode`, default `FirstOccurrence`).
  - `record_container_presence` (`bool`, default `false`): when `true`, `record_all_fields` also creates presence series for `FieldType::None` containers.
  - `chunk_shift` (`u8`, default `12` = `4,096` rows/chunk; inclusive range `4` (`16`) to `20` (`1,048,576`); `0` rejected).
- **`ValueCacheSeriesRange`:** Half-open `[start, end)` (`0 <= start <= end`, `len = end - start`, `is_empty = (start == end)`; default is `[0, 0)`), using 64-bit unsigned indices.

## Series publication, monotonic flags, and snapshot handles

- **Three-column atomic publication:** Each series owns three `ChunkedGrowOnlyStore` columns (`PacketIds`, `Timestamps`,
  `Values`). Under the series write gate:
  1. `PrepareNextSlot()` runs on all three columns before any mutation (so row-cap/OOM leaves all three aligned).
  2. Keys (`PacketId`, `TimestampNanos`) append; if `Count != 0` and the new key is strictly less than the previous row's key,
     the corresponding monotonic flag (`PacketIdsMonotonic` / `TimestampsMonotonic`) is cleared permanently to `false` **before**
     publishing the row.
  3. Value appends.
  4. `Count` is release-stored last — the sole visibility boundary for readers.
- **Snapshot handle (`ValueCacheSeriesHandle` / `ValueCacheSeriesHandle<T>`):**
  - Loads `Count` (acquire) **first**, then `PacketIdsMonotonic` and `TimestampsMonotonic` — guarantees a snapshot can be
    at worst pessimistic (claiming unsorted on a sorted prefix), never optimistic (claiming sorted on an unsorted prefix).
  - `TryFindPacketId` / `TryFindPacketIds` / `TryFindTimestamp` / `TryFindTimestamps`: binary search (`lower_bound` /
    `upper_bound`) over `[0, Count)` when monotonic; returns `true` with empty range on miss or `min > max`; returns
    `false` with empty range when non-monotonic.
  - `iter_from(watermark)` / `iter_chunks_from(watermark)`: accepts `0 <= watermark <= count` (`watermark == count`
    yields 0 items; outside `0..=count` is refused with an error). Chunk iteration slices the first chunk from `watermark & chunk_mask` and clips the
    last chunk to `count`; slices are contiguous within each chunk (not guaranteed 32-byte aligned — use unaligned SIMD loads).
  - Chunk getters (`chunk(chunk_index, observed_count)`) clamp `observed_count` to `[0, published_count]`.
  - Read-only byte access (`bytes(field_id, row) -> Option<&[u8]>`): zero-copy immutable byte slice avoiding mutable aliasing.

## Payload type mapping, probe shapes, and row limits

See also [concepts § Value cache hooks](../concepts.md#value-cache-hooks).

### `FieldType` → columnar stored payload type

| `FieldType` | Stored `T` | Encoding note |
|-------------|------------|---------------|
| `None` | `u8` | Presence marker (`0`) |
| `Bool` | `u8` | `0` (`false`) or `1` (`true`) |
| `I64` | `i64` | Exact signed 64-bit integer |
| `U64` | `u64` | Exact unsigned 64-bit integer |
| `F64` | `f64` | Exact IEEE-754 binary64 |
| `String` | `Text` / `Box<str>` | Immutable UTF-8 text |
| `Bytes` | `Box<[u8]>` | Copied away from packet buffer; read via `&[u8]` |
| `MacAddress` | `u64` | `MacAddress::to_u64` |
| `IPv4Address` | `u32` | `Ipv4Address::to_u32` |
| `IPv6Address` | `Ipv6Address` | 16-byte value |
| `Eui64` | `u64` | `Eui64::to_u64` |
| `Uuid` | `Uuid` | 16-byte value |
| `Timestamp` | `i64` | `Timestamp::as_nanos` |

- Custom-text and custom-representation series always store `Text` / `Box<str>` with `FieldType::String`.
- **Probe shapes (zero dictionary on parse hot path):**
  - Compact linear scan (up to `16` total configured series when `!record_all_fields`, unrolled for `1` and `2` IDs).
  - Dense stack-indexed slot array + 1-bit-per-field bitset when explicit subset exceeds 16.
  - Dense stack-indexed slot array without bitset when `record_all_fields` or every stack field is recorded.
- **Row budget (`valuecache.maxRows`):**
  - Default `100,000,000` rows across all series of one cache; hard range `1..=2^40` (`1,099,511,627,776`) or `off`.
  - Hit diagnostic text: `valuecache.maxRows` hit sentence (`"Value cache stopped recording after <rows> rows"`).
  - First refusal latches `is_recording_incomplete = true` and `recording_limit_message` permanently; raising the limit allows later rows to record without clearing the diagnostic.
- **Parse-time hook order (`docs/concepts.md` § Value cache hooks):**
  1. Field linked into packet tree and any lazy callback registered.
  2. Cache notified, then observers notified (if cache fails, field stays in tree, cache is detached, error recorded).
  3. Deferred custom texts and representations queued until dissectors finish; drained in occurrence order before `end_packet`, then drained again for any entries produced by observers before detaching cache and sealing; faulting deferred texts record `packet.error` and are skipped.
