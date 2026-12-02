<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Performance benchmark suite

Structured, fast-executing, high-signal benchmark and profiling suite for the parse engine, value cache, presence index,
and display-filter libraries. Requirements: `REQ-PACKET-PERF-TARGET`, `REQ-FILTER-PERF-TARGET`.

## Design principles

1. **Deterministic pre-generated frame corpora (zero I/O or RNG in timed loops):** Generate frames once from a fixed
   `Xoroshiro128PlusPlus` seed before warmup so every A/B run processes the exact same byte corpus.
2. **Short wall-clock budget with background-load-resistant statistics:**
   - `2` quick warmup iterations (`>= 100 ms` total, settling CPU frequency boost).
   - `5` timed rounds of `200 ms`–`400 ms` each (`~1.5 s` per scenario; full fast Core suite finishes in `< 25 s`, full
     combinatoric matrix in `< 90 s`).
   - Report **peak/best (`min` ns/packet, `max` packets/s)** as the primary unpolluted capability indicator (since OS
     background load skews runs slower, never faster) alongside **upper quantile (`p25`)**, **median (`p50`)**, and
     **IQR (`p75 − p25`)** so both peak capability and run-to-run consistency are visible together.
   - Record core count, OS, CPU model, build profile (`Release`), and detected SIMD ISA (`AVX2`/`NEON`/`Scalar`) in
     every CSV/JSON header for trustworthy A/B diffs.
3. **Allocation and memory profiling without permanent overhead:**
   - Support `--alloc` (global counting allocator with one relaxed atomic load when disabled, zero impact on timed
     throughput runs) reporting `allocs/packet` and `bytes/packet`, plus `--alloc-sites` (prime-997 sampled stack
     traces) for pinpointing unexpected hot-path allocations.
   - Support `--profile <scenario> --seconds N` (runs one scenario continuously so `perf`, `samply`, or `VTune` can
     attach directly).
4. **Stable scenario IDs and CSV/JSON schema:** A comparison script computes `Candidate / Baseline` A/B deltas per
   scenario (for both peak/best and `p25`/median) with noise-band flagging (`delta > 2 * max(IQR_a, IQR_b)`).

## Core benchmark suite

### A. Combinatoric parse matrix (single-threaded ingest and recycled parse)

Four orthogonal switches on the parse pipeline (`2 × 2 × 2 × 2 = 16` combinations, with a curated **Core-8 fast preset**
for everyday A/B checks and the **Full-16 matrix** for release gates):

| Dimension | Values | What it isolates |
|-----------|--------|------------------|
| Field-tree mode | `Build` vs `Skip` | Field-storage allocation, tree linking, and `FieldBody` layout cost |
| `FieldObserver` | `Off` vs `On` (per-parse + stack-level empty fast-path check) | Observer dispatch, `FieldWatch` filtering, and zero-overhead unregistered fast path |
| `ValueCache` | `Off` vs `On` (2–4 typed series: `U64`, `IPv4`/`IPv6`, `String`) | Columnar SoA append, monotonic flags, and `Skip`-mode cache recording |
| `PacketIndex` | `Off` vs `On` | Bit-vector dedup, roaring bitmap append, and chunk run-optimization |

**Curated Core-8 fast preset** (runs in `~12 s`):
1. `build-bare` (`Build`, Observer Off, Cache Off, Index Off) — pure field-tree construction ceiling.
2. `skip-bare` (`Skip`, Observer Off, Cache Off, Index Off) — pure dissector and dispatch overhead ceiling.
3. `build-obs` (`Build`, Observer On, Cache Off, Index Off) — observer overhead with tree.
4. `skip-obs` (`Skip`, Observer On, Cache Off, Index Off) — streaming extraction without field tree.
5. `skip-vcache` (`Skip`, Observer Off, Cache On, Index Off) — columnar value-cache ingest without tree.
6. `skip-index` (`Skip`, Observer Off, Cache Off, Index On) — presence-index ingest without tree.
7. `build-all` (`Build`, Observer On, Cache On, Index On) — full pipeline under Build mode.
8. `skip-all` (`Skip`, Observer On, Cache On, Index On) — full pipeline under Skip mode.

### B. Representative frame corpora (pure and mixed)

- **Core standalone (deterministic synthetic dissectors matching real protocol shapes):**
  - `pure-small`: uniform 8–12 field frames (models CAN / Ethernet+ARP; tests inline 16-slot first chunk).
  - `pure-medium`: uniform 25–40 field frames with 1 lazy container and 2 deferred texts (models Ethernet+IPv6+UDP/TCP).
  - `mixed-fanout`: 70 % small + 29 % medium + 1 % wide `600`-field fanout frames (tests chunk growth and 80-slot recycle cap).
- **Real protocol dissectors (same harness and scenario IDs):**
  - `pure-can`, `pure-udp-ipv6`, `pure-tcp-http`, and `mixed-real` (CAN + CAN FD + Ethernet/IPv4/IPv6/UDP/TCP/DNS/TLS mix).

### C. Multi-threaded scaling and memory-retention scenarios

| Scenario | What it measures | Primary metrics |
|----------|------------------|-----------------|
| `mt-reparse-1`, `mt-reparse-4`, `mt-reparse-8` | Lock-free parallel re-parse of `10,000` frames across `1`, `4`, `8` worker threads | cumulative packets/s, scaling factor (`4t/1t`, `8t/1t`) |
| `mt-shared-readers-4`, `mt-shared-readers-8` | `4` / `8` threads concurrently opening lazy containers and walking a sealed `Packet` | throughput, p50 / p99 walk latency |
| `mem-recycled-mixed` | Recycled single `Packet` across `10,000` `mixed-fanout` frames | allocs/packet (`== 0` steady state), retained bytes |
| `mem-rolling-10k` | Rolling `10,000`-packet FIFO retention window (`Build` mode) | packets/s, p99 latency, retained B/kept packet |
| `mem-sparse-keep` | Parse `200,000` packets keeping every `1,000`th (`200` kept packets) — catches slab pinning | retained B/kept packet (must not pin large slabs) |
| `vcache-scan` | Columnar `ValueCache` range scan and SIMD filter vs full-tree re-parse | rows/s, ns/row |

### D. Filter benchmark scenarios

Deterministic filter workloads (each evaluation scenario paired with a `-nomatch` miss-path twin, using the same
peak/best + `p25`/median + IQR and `--alloc` zero-alloc discipline):

| Scenario | Expression / path | What it isolates |
|----------|-------------------|------------------|
| `filter-simple` / `-nomatch` | `udp.port == 12345` without index | Classic flat-lookup value comparison and alias traversal |
| `filter-complex` / `-nomatch` | Compound boolean + `in { ... }` + `contains` | Short-circuit bytecode, SIMD set and substring kernels |
| `filter-indexed` / `-nomatch` | `udp.port == 12345` with `PacketIndex` | `PrunePlan` per-packet roaring candidate rejection |
| `filter-scoped` / `-nomatch` | `$udp[0] { udp.port == 12345 }` | BFS anchor discovery, early stop, subtree walk and scratch reuse |
| `filter-flank` / `filter-flank-prune` | Armed `flank(from: < 100, to: >= 200, within: 50packets)` | Bounded 3-slot state machine and mandatory match cache |
| `filter-multi-nomatch` | Four distinct fields, no index, no match | Full worst-case field lookup cost |
| `filter-compile` | Compile 4 expressions (compound, scoped, flank, set) | Lex + LL(1) parse + bind + flat bytecode emission latency |
| `parse-combo-filter-observer` / `-flank` | `FieldTreeMode::Skip` + `FilterObserver` (classic and flank) | Callback-based tree-free pre-filtering and bitset frame reset |

## Performance targets

| Scope | Workload | Target |
|-------|----------|--------|
| Parse engine (`REQ-PACKET-PERF-TARGET`) | Core-8 fast preset, Full-16 matrix, MT scaling, and memory-retention suite | `0` steady-state allocations/packet in `mem-recycled-mixed`; bounded retained bytes/kept packet without cross-packet slab pinning in `mem-sparse-keep` and `mem-rolling-10k`; near-linear multi-threaded replay scaling; reproducible peak/best and `p25`/median regression baselines |
| Display filter (`REQ-FILTER-PERF-TARGET`) | Filter suite (`filter-simple` through `parse-combo-filter-observer-flank`) | `0` steady-state allocations/packet across all evaluation scenarios; SIMD-accelerated set and substring kernels with bit-identical scalar fallbacks (`REQ-PLATFORM-SIMD-FALLBACK`) |
