<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Core index reference

Exact constants, container thresholds, sizing formulas, and indexing rules for the roaring-bitmap packet index.

## Roaring container rules

| Parameter | Value / Formula | Class | Notes |
|-----------|-----------------|-------|-------|
| Chunk width (low bits) | `16` bits (`65,536` values per chunk, `0..=65,535`) | `FACT` | Standard Roaring bitmap chunk partition |
| High chunk key width | `48` bits (`64`-bit identifier `value >> 16`) | `FACT` | Supports full 64-bit `PacketId` space without truncation while keeping identical 16-bit low containers |
| Array container max capacity | `4,096` distinct `u16` values | `FACT` | Crossover where sorted `u16` array (`2 * 4,096 = 8,192` B) equals fixed bitmap size (`8,192` B); 4,097th distinct value promotes to bitmap, set results `<= 4,096` demote to array |
| Bitmap container size | `1,024` × `u64` words (`8,192` bytes = `65,536` bits) | `FACT` | Fixed 16-bit dense bitset |
| `RunContainer` entry layout | Sorted, non-overlapping, non-touching `(start: u16, length_minus_one: u16)` covering `[start, start + length_minus_one]` | `FACT` | Storing `length - 1` fits a full `65,536`-value run (`(0, 65535)`) in `u16` |
| `run_optimize` sizing formulas | Array: `2 + 2 * cardinality` B · Bitmap: `8,192` B · Run: `2 + 4 * run_count` B | `FACT` | Converts only when `run_bytes < current_bytes` (strictly smaller); never converts a `RunContainer` back |
| Array SIMD linear-scan threshold | `32` elements | `TUNE` | Below `<= 32` elements, linear SIMD scan beats binary search; above `32`, binary search is used |
| Initial container/chunk capacities | `4` entries (`ArrayContainer`, `RunContainer`, `RoaringBitmap`) | `TUNE` | Small initial backing array; doubles on growth (capped at `4,097` for `ArrayContainer`) |
| Empty `Min` / `Max` | Absent (`Option::None`) | `FACT` | Empty bitmap has no defined minimum or maximum |
| `Select(position)` out of range | Absent (`None`) for `position >= cardinality` | `FACT` | 0-based ascending position |

## Packet index rules

| Rule | Exact behavior |
|------|----------------|
| Per-packet dedup vector | `ceil(count / 64)` × `u64` words for groups and protocols; fast inline clear for `<= 2` words (`<= 128` IDs) |
| Chunk run-optimization cadence | When `end_packet` commits a packet in chunk `C = packet_id >> 16 > next_chunk_to_optimize`, all chunks in `[next_chunk_to_optimize, C)` are run-optimized across every group, protocol, and indexed-packet bitmap |
| Replay fast path | If `packet_id <= max_indexed_packet_id && indexed_packets.contains(packet_id)` → `try_begin_packet` returns `false` on any thread without touching writer state |
| Rollback semantics | `rollback_current_packet()` marks `packet_id` in the rolled-back bitmap and clears dedup vectors; `end_packet()` still adds `packet_id` to the indexed-packets bitmap so replays stay no-op while `has_complete_entry(packet_id)` returns `false` |
| Valid field lookup | Every registered field belongs to a valid `IndexGroupId` (explicitly shared group or auto-assigned field-named group), so `field_bitmap(field_id)` always resolves to that group's live bitmap; out-of-range IDs return `None` / refusal |
| Retention | Capture/session lifetime (`RETENTION`); evicting presence bits would silently drop packets from filters |

## Presence query phases and initial-state rules

| Operation | Phase 0 (unstarted) | Phase 1 (1 op, live index view) | Phase 2 (2+ ops, private mutable clone) |
|-----------|---------------------|---------------------------------|-----------------------------------------|
| `Select*(x)` | → Phase 1 (`view(x)`) | Replaces Phase 1 (`view(x)`) | Discards clone → Phase 1 (`view(x)`) |
| `And*(x)` | → Phase 1 (`view(x)`) | Clones Phase 1 → Phase 2, `AndWith(x)` | Mutates clone in place, `AndWith(x)` |
| `Or*(x)` | → Phase 1 (`view(x)`) | Clones Phase 1 → Phase 2, `OrWith(x)` | Mutates clone in place, `OrWith(x)` |
| `AndNot*(x)` | → Phase 1 (`Empty`) | Clones Phase 1 → Phase 2, `AndNotWith(x)` | Mutates clone in place, `AndNotWith(x)` |
| `Xor*(x)` | → Phase 1 (`view(x)`) | Clones Phase 1 → Phase 2, `XorWith(x)` | Mutates clone in place, `XorWith(x)` |
| `Count()` / `Contains(p)` | `0` / `false` | Reads live view (0 alloc) | Reads private snapshot (0 alloc) |
| `ToBitmap()` | New empty bitmap | Detached copy of live view | Detached copy of private clone (move in Rust `into_bitmap`) |
| `ToReadOnlyBitmap()` | `Empty` | Zero-alloc live view | Detached copy (view over clone) |
