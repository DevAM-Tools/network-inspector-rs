<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Core packet reference

Exact parse validation precedence, recycle rules, buffer table rules, error recording, lazy materialization rules, and
deferred value-cache hook ordering for core packets.

## Parse validation precedence

1. **Expected `ParseFailure` checks (in exact order; recycle target untouched on any failure):**
   - *(Recycle API only)* `recycle.stack()` differs from `stack` and does not share the same `FrameInterfaceRegistry` identity → `ParseFailure::StackMismatch`.
   - Invalid `Frame` or mismatched `FrameInterfaceRegistry` identity → `ParseFailure::InvalidFrame` / `ParseFailure::RegistryMismatch`.
   - `options.cache` belongs to a different stack → `ParseFailure::CacheStackMismatch`.
   - `options.index` belongs to a different stack → `ParseFailure::IndexStackMismatch`.
   - `stack.would_jump(id)` → `ParseFailure::ParseIdGap`.
   - *(Recycle API only)* unfinalized packet or writer held by the same thread → `ParseFailure::NotFinalized`; writer held by another thread on a finalized packet → `ParseFailure::MaterializerActive`.

## Parse lifecycle and hook ordering

See also [concepts § Lifecycle](../concepts.md#lifecycle), [§ Lazy fields](../concepts.md#lazy-fields), and
[§ Value cache hooks](../concepts.md#value-cache-hooks).

1. `Stack::observe_parse(id)` classifies first parse (`replay = false`) vs replay (`replay = true`).
2. `PacketIndex::try_begin_packet(id)` runs only when `!replay` and an index is supplied.
3. `ValueCache` attaches only when supplied and `(!replay || record_on_replay)`; if attached, notes the packet and (when
   configured to record root presence) records root field presence before any children.
4. `begin_packet(id, timestamp)` runs in observer order for every observer whose watch is not `FieldWatch::None`, stopping on first fault.
5. If no observer faulted in `begin_packet`, the packet protocol executes over the frame payload.
6. Field-commit notification order for every appended/inserted field:
   - Link slot (and lazy registration, if lazy) into tree.
   - Notify attached `ValueCache` (if cache is abandoned on regular insert, fail before slot mutation; if cache fails after
     commit, retain field, detach cache, record `packet.error`; deferred custom texts/representations are queued in
     occurrence order).
   - Notify observers whose `watch.accepts(field_id)` is true (a fault mutes further `begin_packet`/`on_field` for this packet).
   - For lazy containers: expand immediately if nested expansion is forced or any observer watch `expands(field_id)`.
7. If cache is still attached after dissectors finish: materialize watched lazy containers for the cache, then drain queued deferred cache texts
   (faults record `packet.error` and skip recording the fallback marker).
8. Guaranteed cleanup (drop guard):
   - Detach observers, then call `end_packet(id, complete)` on every observer whose `begin_packet` was
     attempted (`complete = false` if an observer faulted or an error/fault aborted dissection).
   - If dissectors completed and cache is still attached, drain any additional deferred cache texts produced during `end_packet`.
   - Detach cache, call `index.end_packet()` (after `rollback_current_packet()` on fatal abort), and mark first parse complete on `Stack` if `!replay`.
   - Clear parse-only state and seal the packet (publishes sealed field count, release-stores finalized flag, releases writer claim).

## Field limits, buffers, and lazy materialization

| Rule | Exact value / behavior |
|------|------------------------|
| Field capacity | `65,534` (`0xFFFE`) max slots; `65,533` regular fields — slot `65,533` reserved for diagnostic `packet.error` |
| `error_count` | Thread-safe saturating counter incremented once per dissector/observer/cache/populator error even in Skip mode or when diagnostic slot is full |
| Caught error text | Error message, optionally with backtrace when `Stack` backtrace capture is enabled (lazy populators never include backtraces) |
| Buffer table | Index `0` = frame payload; indices `1..=255` = `bind_buffer` derived buffers (`BufferBindFailure::TableFull` past `255`, `BufferBindFailure::Sealed` after seal); `buffer_count = 1 + additional`; `additional_buffer_bytes` = sum of additional buffer lengths; reset to `1` / `0` on recycle |
| Effect layer key | Scans buffers `0..buffer_count` from `0` upward; first matching backing store wins; packs 64-bit `(buffer_index, offset)` key; zero-length packet slice valid, detached empty slice misses |
| Nested lazy containers | Disallowed at compile time by API design: `LazyFieldWriter<'a>` omits `append_lazy` and `LazyContext<'a>` exposes only non-materializing read-only packet/tree access |
| Post-seal lazy claim | Only eager `append` / `append_with_text` allowed under the claimed container or newly created eager descendants (`LazyFieldWriter<'a>` omits `append_lazy`, `prepend`, `insert_after`, and outside-claim writes at compile time; `LazyContext<'a>` grants read-only non-materializing access to `&Stack`, packet metadata, buffers, and already-published parent/child/sibling fields) |
| Cross-packet wait policy | When already inside a lazy populator on the current thread and another packet's writer claim is busy on another thread, acquiring the other packet's writer fails immediately instead of spinning (prevents inter-packet deadlock) |
| Spin threshold | `256` iterations before yielding (`TUNE`) |
