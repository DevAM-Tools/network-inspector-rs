<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Test cards — Reassembly

Test content proving [reassembly](../requirements/reassembly.md). All cards are Contained and isolated for parallel execution.

### TEST-REASSEMBLY-KEYS-PRESETS

- **Proves:** REQ-REASSEMBLY-FRAG-KEYS
- **Class:** happy
- **Layer:** unit
- **Content:** A developer constructs IPv4 4-tuple keys and IPv6 3-tuple keys verifying equality and hashing on identical and differing fields, inspects `IPv4` and `IPv6` option presets verifying default core limits (`1,024` pending, `64 MiB` storage, `8,192` fragments, `65,535` max datagram length, keep-largest-duplicate vs discard-datagram overlap policy), and overlays a custom live limit set observing updated ceilings with format policies preserved. Catches mismatched preset defaults, broken key equality, or limit overlays clobbering format policies.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-OPTS-INVALID

- **Proves:** REQ-REASSEMBLY-FRAG-KEYS
- **Class:** error
- **Layer:** unit
- **Content:** A developer validates fragment reassembly options with zero open-datagram ceiling, zero buffered-bytes ceiling, zero datagram-length ceiling, zero fragments-per-datagram ceiling, zero non-last alignment, and undefined overlap, eviction, and gap policy values. Each invalid configuration fails validation with a message naming the offending option and is refused when constructing a reassembler. Catches silently accepting zero budgets or undefined policies.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-FRAG-OVERLAP

- **Proves:** REQ-REASSEMBLY-FRAG-ENGINE
- **Class:** happy
- **Layer:** unit
- **Content:** A developer reassembles out-of-order and overlapping fragments under all three overlap policies: keep-largest-duplicate (larger same-offset duplicate replaces smaller; different-offset later overlap overwrites), discard-datagram (RFC 5722: different-offset overlap discards and releases datagram for overlap; same-offset duplicate growing into next fragment also discards), and keep-first (first received bytes win, uncovered pieces split and stored disjointly, differing overlap bytes set the overlap-conflict flag, contributors deduplicated in offset order), and verifies a pending outcome carries absent payload, contributors, gaps, and covered-after-gap (no payload delivered) while a default not-recorded outcome reports no payload delivered. Catches wrong overlap semantics, missing RFC 5722 discard, eager pending-outcome allocations, or duplicate contributor IDs.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-FRAG-PARTIAL

- **Proves:** REQ-REASSEMBLY-FRAG-ENGINE
- **Class:** boundary
- **Layer:** unit
- **Content:** Under the prefix-on-last-then-complete gap policy, a developer delivers offset `0..8`, skips `8..16`, and delivers last fragment `16..24` (more-fragments false): the call yields a partial-prefix outcome once with prefix length `8`, datagram length `24`, gap `[(8, 8)]`, covered-after-gap `[(16, 8)]`, and payload bytes `[0..8, 16..24]`, keeping the datagram open; a subsequent duplicate does not re-emit partial-prefix, and delivering the missing `8..16` yields complete with the full 24-byte payload; delivering a last fragment (`1024..1536`, more-fragments false) before offset `0` stays pending until late offset `0..256` arrives and emits partial-prefix (`256` bytes, gap `[(256, 768)]`, covered-after-gap `[(1024, 512)]`, datagram length `1536`); with restart-on-zero-offset enabled, a second offset `0` fragment clears earlier fragments and sets the restarted flag, whereas a late offset `0` arriving after offset `8` does not restart. Catches re-emitting partial prefixes, emitting zero-length prefixes before offset `0`, closing the datagram prematurely, or falsely restarting out-of-order transfers.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-FRAG-DISCARDS

- **Proves:** REQ-REASSEMBLY-FRAG-ENGINE
- **Class:** error
- **Layer:** unit
- **Content:** A developer sends fragments triggering every discard reason: negative offset, offset plus length exceeding the datagram-length ceiling, or an empty fragment at exact offset equal to the datagram-length ceiling (extent-limit discard releasing any open datagram for the key); empty or misaligned non-last fragment when non-last alignment is `16` (alignment discard leaving open datagrams intact) and an empty non-last fragment when alignment is `1` (returns pending leaving pending count `0`); second last fragment disagreeing with known total length (conflicting-end discard releasing the datagram); non-last fragment starting at or past known end (beyond-end discard refusing only that fragment while keeping the open datagram) and an IPv4 last fragment (`0..8`) ending before an earlier stored fragment (`8..16`, discarding for beyond-end and releasing the open datagram); and clearing the reassembler resetting pending count, buffered bytes, reassembled count, and evicted count to `0`. Catches leaking open datagrams on poison discards, empty-fragment slot leaks, or accidentally discarding an open datagram on misaligned/beyond-end stray packets.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-PEND-AT

- **Proves:** REQ-REASSEMBLY-LIMIT-PENDING
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxPendingDatagrams` configured to `2`, a developer admits first fragments for two distinct datagram keys. Both stay pending (pending count `2`, evicted count `0`, no eviction flag). Catches off-by-one eviction at the exact pending limit.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-PEND-ABOVE

- **Proves:** REQ-REASSEMBLY-LIMIT-PENDING
- **Class:** error
- **Layer:** unit
- **Content:** With `reassembly.maxPendingDatagrams` set to `2` and two datagrams pending (keys A then B; under LRU touching A makes B the victim), admitting a third key C evicts one other datagram (A under oldest-created, B under least-recently-used), sets count eviction, records the first evicted key, increments the evicted count, and the limit-hit description contains `reassembly.maxPendingDatagrams` and the victim key. Catches evicting the incoming datagram or missing limit hit diagnostics.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-PEND-RANGE

- **Proves:** REQ-REASSEMBLY-LIMIT-PENDING
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to parse/set `reassembly.maxPendingDatagrams` to `0` (below minimum `1`) and `1,048,577` (above maximum `1,048,576`). Both out-of-range values are refused naming the allowed range. Catches accepting values outside the declared hard range.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-PEND-OFF

- **Proves:** REQ-REASSEMBLY-LIMIT-PENDING
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxPendingDatagrams` set to `off` overlaid from live limits, a developer opens more pending datagrams than the default `1,024` (for example `1,030` small datagrams). All remain open with `0` evictions. Catches ignoring the `off` state.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-PEND-DEFAULT

- **Proves:** REQ-REASSEMBLY-LIMIT-PENDING
- **Class:** happy
- **Layer:** unit
- **Content:** A default `IPv4` or `IPv6` reassembler with no custom setting enforces `1,024` open datagrams, keeping `1,024` open datagrams without eviction and evicting one on the `1,025`th distinct key. Catches missing default pending ceiling.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-STOR-AT

- **Proves:** REQ-REASSEMBLY-LIMIT-STORAGE
- **Class:** boundary
- **Layer:** unit
- **Content:** With fragment storage budget set to `1 MiB` (the minimum of `reassembly.maxFragmentStorage`), a developer admits fragments across open datagrams totalling exactly `1,048,576` bytes, then admits a same-size duplicate under keep-largest-duplicate and an overlapping fragment under keep-first whose uncovered bytes fit within remaining capacity. All stay buffered with `0` evictions because covered and duplicate bytes are not double-charged. Catches off-by-one eviction at the exact byte budget or double-charging covered bytes.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-STOR-ABOVE

- **Proves:** REQ-REASSEMBLY-LIMIT-STORAGE
- **Class:** error
- **Layer:** unit
- **Content:** With fragment storage budget set to `100` bytes and two 40-byte datagrams open (`80` bytes buffered), admitting a 30-byte fragment for a third key evicts the oldest other datagram (flagging budget eviction, limit-hit description naming `reassembly.maxFragmentStorage`), admitting a larger same-offset replacement charges only net byte growth and when the oldest open datagram itself triggers eviction a different open datagram is evicted rather than the active datagram, and admitting a single 101-byte fragment for a new key discards that datagram for buffer-limit overflow without evicting the existing 40-byte datagrams. Catches evicting innocent datagrams for an un-admittable single datagram, self-evicting the active datagram, over-charging replacement bytes, or omitting `reassembly.maxFragmentStorage` in hit diagnostics.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-STOR-RANGE

- **Proves:** REQ-REASSEMBLY-LIMIT-STORAGE
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to configure `reassembly.maxFragmentStorage` to `512 KiB` (below minimum `1 MiB`) and `2 TiB` (above maximum `1 TiB`). Both out-of-range values are refused naming the allowed range. Catches accepting storage limits outside `1 MiB..=1 TiB`.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-STOR-OFF

- **Proves:** REQ-REASSEMBLY-LIMIT-STORAGE
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxFragmentStorage` set to `off` overlaid from live limits, the resolved storage ceiling equals the unbounded maximum and admitting fragments exceeding `1 MiB` triggers zero budget evictions. Catches treating `off` as zero or retaining a finite cap.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-STOR-DEFAULT

- **Proves:** REQ-REASSEMBLY-LIMIT-STORAGE
- **Class:** happy
- **Layer:** unit
- **Content:** A default `IPv4` or `IPv6` reassembler with no custom setting enforces a `67,108,864`-byte (`64 MiB`) fragment storage ceiling. Catches mismatched default fragment storage limit.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-FRAGS-AT

- **Proves:** REQ-REASSEMBLY-LIMIT-FRAGS
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxFragmentsPerDatagram` set to `3`, a developer admits three distinct non-overlapping fragments (plus a same-offset duplicate under keep-largest-duplicate which adds no entry) for one datagram. All succeed without discard. Catches off-by-one refusal at exact per-datagram fragment limit or counting in-place duplicates as new entries.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-FRAGS-ABOVE

- **Proves:** REQ-REASSEMBLY-LIMIT-FRAGS
- **Class:** error
- **Layer:** unit
- **Content:** With `reassembly.maxFragmentsPerDatagram` set to `3` and three fragments stored for a datagram, admitting a fourth distinct fragment discards the datagram for fragment-limit overflow, releases its buffered bytes back to `0`, removes it from the pending count, and the limit-hit description names `reassembly.maxFragmentsPerDatagram`. Catches leaking buffered bytes or missing limit key on fragment-count discard.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-FRAGS-RANGE

- **Proves:** REQ-REASSEMBLY-LIMIT-FRAGS
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to configure `reassembly.maxFragmentsPerDatagram` to `0` (below minimum `1`) and `1,000,001` (above maximum `1,000,000`). Both out-of-range values are refused naming the allowed range. Catches accepting fragment limits outside `1..=1,000,000`.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-FRAGS-OFF

- **Proves:** REQ-REASSEMBLY-LIMIT-FRAGS
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxFragmentsPerDatagram` set to `off` overlaid from live limits, a datagram accepts more fragments than a previously configured finite limit without fragment-limit discard. Catches treating `off` as zero.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-FRAGS-DEFAULT

- **Proves:** REQ-REASSEMBLY-LIMIT-FRAGS
- **Class:** happy
- **Layer:** unit
- **Content:** A default `IPv4` or `IPv6` reassembler with no custom setting enforces `8,192` fragments per datagram. Catches mismatched default per-datagram fragment ceiling.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-PDU-DETECTORS

- **Proves:** REQ-REASSEMBLY-PDU-DETECT
- **Class:** happy
- **Layer:** unit
- **Content:** A developer exercises the delimiter detector (split delimiter returns incomplete, complete delimiter returns complete length including delimiter, defensive copy isolates caller mutation), the length-prefix detector (1/2/4-byte big- and little-endian, length including vs excluding header, explicit vs default header size, incomplete before header arrives, awaiting-length with total size when body is partial, complete with total size when enough bytes exist, invalid when below minimum PDU length or above maximum PDU size), and the pattern resync heuristic (ignores match at offset `0`, returns skip `>= 1` for later match, failure on absent or input length `<= 1`). Catches off-by-one length math, zero-byte infinite resync loops, or aliasing caller arrays.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-PDU-GUARDS

- **Proves:** REQ-REASSEMBLY-PDU-DETECT
- **Class:** error
- **Layer:** unit
- **Content:** A developer passes invalid configurations: empty delimiter, empty resync pattern, length-prefix detector with 3-byte length width, negative length offset, length offset plus length width overflowing the offset integer width (while the largest non-overflowing offset succeeds and reports incomplete on short input), negative header size, zero maximum PDU size, header size smaller than length offset plus length width when length excludes header, negative complete or awaiting-length boundary result, and negative resync skip count. Every invalid call is refused; awaiting-length values `0` and `1` normalize to incomplete. Catches silent zero-length PDU traps, offset-addition overflow, or inconsistent header configurations.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-STREAM-ORDER

- **Proves:** REQ-REASSEMBLY-STREAM-BUF
- **Class:** happy
- **Layer:** unit
- **Content:** A developer feeds segments crossing the 32-bit sequence wrap (`0xFFFF_FFFC` length 6 → `0x0000_0002`), out-of-order segments held behind a hole (both copying and retaining caller slices) then drained on gap fill, full and partial retransmissions (dropped/trimmed), a zero-byte consume before any non-zero consume (leaving the left edge unconfirmed so a subsequent earlier segment still rebases), a pre-consume earlier segment triggering a rebase (preserving packet attribution and incrementing rebase count), a post-consume earlier segment (dropped without rebase), contributing packet-ID queries across multi-packet prefixes (merging consecutive same-packet runs and skipping untracked appends), contiguous copying, consuming, and clearing. Catches 32-bit wrap bugs, zero-byte consume prematurely locking the left edge, lost attribution on rebase, or post-consume rebase corruption.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-STREAM-GUARDS

- **Proves:** REQ-REASSEMBLY-STREAM-BUF
- **Class:** error
- **Layer:** unit
- **Content:** On a stream buffer with `4` contiguous bytes, a developer appends an empty payload (no-op success), copies into an empty destination or from an empty buffer (returns false with `0` written), consumes `0` bytes (no-op), attempts to consume `-1` and `5` bytes (refused as out of range), and validates stream reassembly configs with non-positive PDU ceiling, buffer ceiling, rebase ceiling, or wire PDU maximum, or negative buffer headroom (all refused). Catches out-of-bounds consume or invalid zero stream configs.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SBUF-AT

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-BUF
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxStreamBufferSize` configured to `4,096` bytes, a developer appends a 2,048-byte contiguous segment and a 2,048-byte out-of-order held segment. Both succeed with total buffered length `4,096` and no refusal. Catches off-by-one refusal at the exact stream buffer ceiling.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SBUF-ABOVE

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-BUF
- **Class:** error
- **Layer:** unit
- **Content:** With `reassembly.maxStreamBufferSize` configured to `4,096` bytes, a developer attempts a 4,097-byte first segment (refused before initializing cursor) and, after buffering `4,096` bytes, attempts a 1-byte append and a 1-byte rebase. Each returns false with a buffer-size refusal leaving buffered bytes and cursor unchanged. Catches silent truncation or cursor corruption on buffer overflow.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SBUF-RANGE

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-BUF
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to configure `reassembly.maxStreamBufferSize` to `2 KiB` (below minimum `4 KiB`) and `2 GiB` (above maximum `1 GiB`). Both values are refused naming the allowed range. Catches accepting stream buffer limits outside `4 KiB..=1 GiB`.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SBUF-OFF

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-BUF
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxStreamBufferSize` set to `off` overlaid from live limits, a stream buffer accepts payloads exceeding the `1 MiB` default (for example `1,200,000` bytes) with no refusal. Catches treating `off` as zero or retaining the default 1 MiB cap.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SBUF-DEFAULT

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-BUF
- **Class:** happy
- **Layer:** unit
- **Content:** A default stream reassembly config with no custom setting resolves a `1,048,576`-byte (`1 MiB`) stream buffer ceiling. Catches mismatched default stream buffer ceiling.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SPDU-AT

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-PDU
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxStreamPduSize` configured to `4,096` bytes (and buffer ceiling `>= 4,096`), limit resolution resolves an effective PDU ceiling of `4,096`, configures the attached resync heuristic with `4,096`, and a length-prefix detector configured with that ceiling accepts a 4,096-byte PDU as complete (`4,096`). Catches off-by-one PDU ceiling enforcement.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SPDU-ABOVE

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-PDU
- **Class:** error
- **Layer:** unit
- **Content:** With an explicit global override `reassembly.maxStreamPduSize = 4,096` bytes on a protocol config specifying a `32 KiB` protocol PDU limit, limit resolution caps the effective PDU ceiling to `4,096` with the winning limit definition naming `reassembly.maxStreamPduSize` (and when a `2,048`-byte buffer ceiling is tighter than the PDU ceiling, caps the PDU ceiling to `2,048` with the buffer limit definition winning), and a 4,097-byte PDU is rejected as exceeding the PDU ceiling. Catches protocol policies bypassing explicit global overrides or the PDU ceiling exceeding the buffer ceiling.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SPDU-RANGE

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-PDU
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to configure `reassembly.maxStreamPduSize` to `512 B` (below minimum `1 KiB`) and `2 GiB` (above maximum `1 GiB`). Both values are refused naming the allowed range. Catches accepting stream PDU limits outside `1 KiB..=1 GiB`.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SPDU-OFF

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-PDU
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxStreamPduSize` set to `off` (and a `2 MiB` buffer ceiling with no wire maximum), limit resolution resolves a `2 MiB` PDU ceiling (constrained by the buffer), and when a `65,535`-byte wire PDU maximum is set, resolves `65,535` marked as wire-format limited. Catches treating `off` as zero or ignoring wire-format maximums.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-SPDU-DEFAULT

- **Proves:** REQ-REASSEMBLY-LIMIT-STREAM-PDU
- **Class:** happy
- **Layer:** unit
- **Content:** A default stream reassembly config with no custom setting resolves a `65,536`-byte (`64 KiB`) PDU ceiling whose winning limit definition is `reassembly.maxStreamPduSize`; overlaying live stack limits (`8 MiB` buffer, `2 MiB` PDU) onto an unassigned config adopts `8 MiB` and `2 MiB` while a config with explicitly assigned ceilings (`4 MiB`, `100,000`) retains its assigned values; and a config specifying only wire-format maximum `65,537` without an explicit PDU ceiling reports `65,537` as its registration default. Catches mismatched default stream PDU limits, overwriting explicit ceilings, or ignoring wire-format maximums.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-REBASE-AT

- **Proves:** REQ-REASSEMBLY-LIMIT-REBASES
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxStreamRebases` configured to `2`, a developer appends an initial segment at sequence `100`, then earlier segments at `90` and `80` before any consume. Both rebases succeed with rebase count `2` and no refusal. Catches off-by-one refusal at the exact rebase ceiling.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-REBASE-ABOVE

- **Proves:** REQ-REASSEMBLY-LIMIT-REBASES
- **Class:** error
- **Layer:** unit
- **Content:** With `reassembly.maxStreamRebases` configured to `2` and rebase count at `2`, a developer appends a third earlier segment at sequence `70` before any consume. The call returns false with a rebase-limit refusal, rebase count remains `2`, and buffered bytes remain untouched. Catches unbounded quadratic buffer-copy DoS from descending segments.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-REBASE-RANGE

- **Proves:** REQ-REASSEMBLY-LIMIT-REBASES
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to configure `reassembly.maxStreamRebases` to `0` (below minimum `1`) and `65,537` (above maximum `65,536`). Both values are refused naming the allowed range. Catches accepting rebase limits outside `1..=65,536`.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-REBASE-OFF

- **Proves:** REQ-REASSEMBLY-LIMIT-REBASES
- **Class:** boundary
- **Layer:** unit
- **Content:** With `reassembly.maxStreamRebases` set to `off` overlaid from live limits, a stream buffer accepts more than `64` descending pre-consume rebases (for example `70` rebases) with no refusal. Catches treating `off` as zero or retaining the default 64 cap.
- **State:** active · **Status:** ⬜

### TEST-REASSEMBLY-REBASE-DEFAULT

- **Proves:** REQ-REASSEMBLY-LIMIT-REBASES
- **Class:** happy
- **Layer:** unit
- **Content:** A default stream reassembly config with no custom setting enforces a ceiling of `64` rebases. Catches mismatched default stream rebase ceiling.
- **State:** active · **Status:** ⬜
