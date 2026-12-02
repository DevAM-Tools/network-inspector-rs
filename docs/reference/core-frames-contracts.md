<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Frames, interface registry, and contracts — reference

Exact rules, grammar, constants, and contract semantics for frames, the interface registry, and public source/exporter
contracts. Requirements: [packet](../../spec/requirements/packet.md), [stack](../../spec/requirements/stack.md).

## Export entry name grammar

| Rule | Specification |
|------|---------------|
| `Main` entry | Represents the single output of a single-file format (`is_main = true`, `text = ""`, `Display = "(main)"`); cannot be created from `""` |
| Named entry separator | Forward slash `/`; empty segments (leading `/`, trailing `/`, `//`) refused (`"Entry name '{text}' has an empty segment."`) |
| Empty string | Refused (`"An entry name must not be empty."`) |
| Segment length | `1` to `255` characters (`MaxSegmentLength = 255`, NTFS/ext4/APFS component limit) |
| Allowed characters | Strictly lower-case ASCII `a`–`z`, `0`–`9`, `_`, `-`, `.` (no uppercase, spaces, `\`, `:`, or control characters) |
| Leading / trailing dot | Refused (`"."`, `".."`, `".hidden"`, `"a."`) |
| Reserved device stems | Part of any segment before its first `.` must not be `con`, `prn`, `aux`, `nul`, `com0`–`com9`, or `lpt0`–`lpt9` (enforced on all OSes) |
| Equality | Ordinal comparison on text; `Main` equals only `Main` |

## Frame slab allocator parameters

| Constant | Value | Meaning |
|----------|-------|---------|
| Off sentinel | `0` | Disables slab allocation (standalone per-frame allocations) |
| `MinSlabSize` | `1,024` bytes (`1 KiB`) | Smallest accepted non-zero slab size |
| `MaxSlabSize` | `16,777,216` bytes (`16 MiB`) | Largest accepted slab size (bounds worst-case slab pinning by one held frame) |
| `BypassDivisor` | `4` | Frames with `length > slab_size / 4` bypass the slab and get a standalone allocation |

## Frame interface registry admission and limit hit

| Event | Behavior |
|-------|----------|
| Blank or control-character `uiName` | Refused before touching registry state |
| Invalid or unregistered `sourceId` | Refused (`"Frame source ID {id} is not registered."`) — no orphan interfaces |
| `frames.maxInterfaces` hit (`count >= effective.ceiling()`) | Refused with `frames.maxInterfaces` hit sentence (`"Maximum frame interface count exceeded: the registry already holds {count} interfaces"`) using one immutable snapshot of the live limit |
| Unregistered interface on `Frame::create` | Refused with `ParseError::custom("frame", "Interface ID {interface_id} is not registered in the FrameInterfaceRegistry")`; absent interface ID succeeds without registry lookup |
| Shared registry limit ownership | Standalone registry uses default core limits; the last successfully built stack on a shared registry binds its live `frames.maxInterfaces` and `frames.maxCachedPayload` holders |

## Source, listener, and exporter contract summary

| Contract | Threading | Key lifecycle / behavior rules |
|----------|-----------|--------------------------------|
| `ExportTarget` | Sequential calls, no thread affinity | Opens write-only non-seekable streams; expected failures return `Err` + 1-sentence reason; never blocks waiting for another entry to close |
| `FrameSource` | `start`/`next_frame` single-threaded; `is_running` thread-safe | `start` once (refuses restart/closed); `next_frame` returns `None` at EOF/stop and releases reading resources; `estimated_frame_count` optional 64-bit |
| `RandomAccessFrameSource` | Thread-safe (`frame_by_id`, `frames_by_id`) | `frames_by_id` writes every slot in caller slice (no stale entries), checks cancellation before first ID and at least every 64 IDs, returns found count |
| `FrameSourceStatistics` | Thread-safe reads, monotonic | 64-bit `read_frame_count`, saturating `skipped_frame_count`, saturating `error_count`, `has_errors = error_count > 0` |
| `ErrorTolerantFrameSource` | `error_tolerance` mutable anytime; `frame_skipped` synchronous | Default `Tolerant`; in `Strict`, returns all frames before first recoverable error in file order, notifies `frame_skipped` once, stops sequential reading while preserving random access |
| `FileSourceOptions` | Immutable options | `scan_mode`, `preload_budget: Option<u64>` (`None` = never preload), `error_tolerance` (default `Tolerant`) |
| `FrameListener` / `PacketListener` | Single-threaded sequential | `on_frame`/`on_packet` returns `false` to unsubscribe; `on_finish` called once after last item, idempotent if called again |
| `ParseDemandSource` | Stable for consumer lifetime | Default demand when unimplemented: `FieldTree` for packet listener, `FramesOnly` for frame listener |
| `ExporterStatistics` / `ExportByteProgress` | Single-threaded | 64-bit `written_count`, saturating `skipped_count`/`error_count`, `has_errors`, `is_finished`; `estimated_output_bytes` monotonic in-memory counter (no filesystem probe) |
| `ErrorTolerantExporter` | Single-threaded | Default `Tolerant` (skips recoverable item, counts, notifies `item_skipped`); `Strict` aborts on first recoverable error (returns error/false, no `item_skipped`); fatal I/O aborts in both modes |
