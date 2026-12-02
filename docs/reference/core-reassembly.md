<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Core reassembly reference

Exact presets, enums, validation rules, admission order, and stream/PDU rules for core datagram and stream reassembly.

## Fragment reassembly presets and enums

### Presets

| Option | `IPv4` preset | `IPv6` preset | Validation rule (`TryValidate`) |
|--------|---------------|---------------|---------------------------------|
| `MaxPending` | `1,024` (`reassembly.maxPendingDatagrams`) | `1,024` | `> 0` |
| `MaxBufferedBytes` | `67,108,864` (`64 MiB`, `reassembly.maxFragmentStorage`) | `67,108,864` (`64 MiB`) | `> 0` (`u64::MAX` = unbounded) |
| `MaxDatagramLength` | `65,535` (IP 16-bit length, `FACT`) | `65,535` | `>= 1` (64-bit unsigned) |
| `MaxFragments` | `8,192` (`reassembly.maxFragmentsPerDatagram`) | `8,192` | `> 0` (`Unbounded` = max value) |
| `NonLastAlignment` | `1` (no alignment restriction) | `1` | `>= 1` |
| `OverlapPolicy` | `KeepLargestDuplicate` | `DiscardDatagram` | Defined `FragmentOverlapPolicy` |
| `EvictionPolicy` | `OldestCreated` | `OldestCreated` | Defined `FragmentEvictionPolicy` |
| `RestartOnZeroOffset` | `false` | `false` | Boolean |
| `GapPolicy` | `WaitForCompletion` | `WaitForCompletion` | Defined `FragmentGapPolicy` |

### Enumerations

| Enum | Values |
|------|--------|
| `FragmentOverlapPolicy` | `KeepLargestDuplicate` (0), `DiscardDatagram` (1), `KeepFirst` (2) |
| `FragmentEvictionPolicy` | `OldestCreated` (0), `LeastRecentlyUsed` (1) |
| `FragmentGapPolicy` | `WaitForCompletion` (0), `PrefixOnLastThenComplete` (1) |
| `FragmentOutcomeKind` | `NotRecorded` (0, default), `Pending` (1), `Complete` (2), `PartialPrefix` (3), `Discarded` (4) |
| `FragmentDiscardReason` | `None` (0), `ExtentLimit` (1), `Alignment` (2), `BufferLimit` (3), `FragmentLimit` (4), `Overlap` (5), `ConflictingEnd` (6), `BeyondEnd` (7) |
| `FragmentOutcomeFlags` (bitflags) | `None` (0), `Restarted` (1), `OverlapConflict` (2), `EvictedForCount` (4), `EvictedForBudget` (8) |

## Fragment admission and policy rules

| Step | Check / Rule | Behavior on hit |
|------|--------------|-----------------|
| 1. Extent | `offset < 0 \|\| offset >= MaxDatagramLength \|\| offset + data.Length > MaxDatagramLength` (checked in 64-bit arithmetic) | Releases any open datagram of `key`; returns `Discarded(ExtentLimit)` |
| 2. Alignment | `NonLastAlignment > 1 && moreFragments && (data.Length == 0 \|\| data.Length % NonLastAlignment != 0)` | Leaves open datagrams intact; returns `Discarded(Alignment)` |
| 3. Lookup / create | Look up `key`; create if absent and link at eviction tail; if present and `LeastRecentlyUsed`, move to tail | — |
| 4. Restart | `RestartOnZeroOffset && offset == 0 && buffer.HasStart` | Releases existing fragments, resets eviction position to tail, sets `Restarted` flag |
| 5. Validation & overlap | `KeepLargestDuplicate`: larger same-offset replaces, smaller/equal ignored, different-offset overlaps stored; `DiscardDatagram` (RFC 5722): different-offset overlap or same-offset growth intersecting next fragment poisons buffer (`Overlap`); `KeepFirst`: stores only uncovered disjoint pieces, compares covered bytes setting `OverlapConflict` if different, empty last fragment stored as 0-byte marker. Second last fragment with different total length, or under `KeepFirst` a first last fragment ending before already-stored bytes → `ConflictingEnd` (poisons). Non-last fragment past known end under `KeepFirst` → `BeyondEnd` (keeps open datagram) | Poisons & releases datagram on `Overlap`, `ConflictingEnd`, `FragmentLimit`, `BufferLimit`; keeps existing non-empty open datagram on `BeyondEnd` |
| 6. Net-growth admission | Checked only after semantic validation: if `growth > MaxBufferedBytes - buffer.StoredBytes` → `BufferLimit` (unrelated datagrams untouched); else evict other open datagrams (excluding active buffer) for `MaxPending` (`EvictedForCount`) and `MaxBufferedBytes` (`EvictedForBudget`), recording `FirstEvictedKey` | Evicted datagrams zeroed and released; `EvictedCount` incremented |
| 7. Empty cleanup | If stored fragment count is `0` after admission (e.g., empty non-last fragment under `KeepFirst`) | Removes empty buffer so floods cannot occupy slots; returns `Pending` |
| 8. Completion | `TotalLength >= 0`, `StoredBytes >= TotalLength`, contiguous coverage `[0, TotalLength)` | Assembles contiguous payload & deduplicated offset-ordered contributors; removes buffer; if `TotalLength <= 0` or fragment extends past total → `Discarded(BeyondEnd)`; else increments `ReassembledCount`, returns `Complete` |
| 9. Gap policy | `PrefixOnLastThenComplete && TotalLength >= 0 && HasStart && !PartialReported` | Marks `PartialReported = true`; builds concatenated covered runs (`PrefixLength`, `Gaps`, `CoveredAfterGap`); keeps datagram open; returns `PartialPrefix` |
| 10. Pending | Otherwise | Returns `Pending` with zero array allocations |

### `FragmentOutcome::describe_limit_hit` sentences

- `EvictedForCount`: `reassembly.maxPendingDatagrams` hit sentence (`"Open datagram capacity reached while admitting a fragment"`, `LimitValue::of(options.max_pending)`)
- `EvictedForBudget` or `BufferLimit`: `reassembly.maxFragmentStorage` hit sentence (`"Fragment payload exceeded storage capacity; {evicted_count} earlier datagrams evicted; outcome {kind}"`, `LimitValue::of(options.max_buffered_bytes)`)
- `FragmentLimit`: `reassembly.maxFragmentsPerDatagram` hit sentence (`"The datagram needed another fragment entry"`, `LimitValue::of(options.max_fragments)`)
- Joined by `" "` when multiple limits hit; appends `" First evicted datagram: {victim}."` when `first_evicted_key` is present; returns `None` when no configurable limit was hit.

## PDU boundary detection and resynchronization

| Component | Exact rules & validation |
|-----------|--------------------------|
| `PduBoundaryResult` | `Complete(len)` (`is_complete`), `Incomplete` (`is_incomplete`, `minimum_length == 0`), `AwaitingLength(min_len)` (`min_len < 2` normalizes to `Incomplete`, else `is_incomplete` & `minimum_length == min_len`), `Invalid` (`is_invalid`) |
| `StreamDetectionContext` | `stream_id: u64`, `protocol_id`, `handshake_observed: bool`, `is_forward: bool`, `stream_closed: bool` |
| `StreamPduBoundaryDetector` | Context-aware `detect(slice, &context)` + idempotent `reset_stream(stream_id)` (no-op for unknown stream ID; called on resync, protocol upgrade, or teardown) |
| `DelimiterDetector` | Defensively copies non-empty `delimiter` (refuses empty); returns `Complete(idx + delimiter.len())` including delimiter or `Incomplete` |
| `LengthPrefixDetector` | `length_size in {1, 2, 4}`, `max_pdu_size > 0` if set; `effective_header_size = if header_size > 0 { header_size } else { length_offset + length_size }`; refuses `!length_includes_header && header_size > 0 && header_size < length_offset + length_size`; `min_pdu_length = max(effective_header_size, length_offset + length_size)`. Returns `Incomplete` if `data.len() < length_offset + length_size`, `Invalid` on overflow / `< min_pdu_length` / `> max_pdu_size`, `Complete(total)` if `data.len() >= total`, else `AwaitingLength(total)` |
| `ResyncResult` | `Skip(bytes)` (`is_success`), `Failure` (`!is_success`) |
| `ResyncHeuristic` | `with_maximum_pdu(max)` (default keeps `self`; called once at stream direction open) + `resync(slice)` |
| `PatternResyncHeuristic` | Defensively copies non-empty `pattern` (refuses empty); searches `data[1..]` (skipping offset `0` so it never returns `Skip(0)`); returns `Failure` when `data.len() <= 1` or pattern absent, else `Skip(idx + 1)` |

## Stream limit resolution

| Property | Unassigned fallback | Validation | Resolution in `WithLimits(CoreLimitSet)` |
|----------|---------------------|------------|------------------------------------------|
| `MaxPduSize` | `ProtocolPduLimit` → `WirePduMaximum` → `64 KiB` (`reassembly.maxStreamPduSize`) | `> 0` | Tightest of: local/`WirePduMaximum`, sampled `ProtocolPduLimit`, explicit global `reassembly.maxStreamPduSize` override (even when equal to default), and resolved `MaxBufferSize`; `PduLimitedByWireFormat = WirePduMaximum <= pdu && WirePduMaximum <= buffer`; `PduLimitDefinition` preserves tightest source |
| `MaxBufferSize` | `ProtocolBufferLimit` → `ProtocolPduLimit + BufferHeadroomAboveProtocolPdu` → `1 MiB` (`reassembly.maxStreamBufferSize`) | `> 0` | Tightest of: local/derived buffer, sampled `ProtocolBufferLimit`, explicit global `reassembly.maxStreamBufferSize` override; `BufferLimitDefinition` preserves tightest source |
| `MaxRebases` | `64` (`reassembly.maxStreamRebases`) | `> 0` | Tightest of: local `MaxRebases` and explicit global `reassembly.maxStreamRebases` override |
| `BufferHeadroomAboveProtocolPdu` | `0` | `>= 0` | Retained in resolved config only when derived buffer won from `ProtocolPduLimit` |
| `WirePduMaximum` | none | `> 0` if set | Upper wire-format ceiling on `MaxPduSize` |
| `CopySegments` | `false` | Boolean | `true` copies held out-of-order segments; `false` retains caller memory zero-copy (in-order prefix always copied) |
| `StreamAppendRefusal` | `None` (0), `BufferSize` (1), `RebaseLimit` (2) | Closed enum | Reported on `TryAppend == false` |
| `SequenceStreamBuffer` absent packet | `Option::None` | Absent | Untracked append omitted by `contributing_packet_ids` |
| `SequenceStreamBuffer::clear` | Resets prefix, held segments, contributors, origin/cursor, initialized and ever-consumed flags | — | Clears buffered state while keeping configured limits |
