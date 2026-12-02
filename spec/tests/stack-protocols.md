<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Tests — Stack (protocols, tables, parse plans, and builder)

Cards for [`spec/requirements/stack-protocols.md`](../requirements/stack-protocols.md). Every card is Contained
and isolated for parallel execution.

### TEST-STACK-TABLES-DISPATCH

- **Proves:** REQ-STACK-PROTOCOL-TABLES
- **Class:** happy
- **Layer:** unit
- **Content:** A developer registers protocols across `U64`, ordinal `String`, `Bytes` (checking byte-key defensive copy, content equality/hashing, default equal to empty, and uppercase hex text `"AB01"`), `Bool`, and `Any` protocol tables, verifies duplicate registration of the same protocol under one key deduplicates while distinct protocols preserve registration order, verifies a heuristic table returns the first registered matching parser in order with zero allocation, and verifies dense and sparse `U64` ID and handler caches cache only single-protocol keys (omitting multi-protocol keys and keys at or above the dense domain size, and returning empty/absent for unknown table IDs). Catches broken deduplication, reversed heuristic priority, or caching ambiguous multi-protocol keys.
- **State:** active · **Status:** ⬜

### TEST-STACK-TABLES-GUARDS

- **Proves:** REQ-STACK-PROTOCOL-TABLES
- **Class:** error
- **Layer:** unit
- **Content:** A developer attempts to register a `String` key on a `U64` table, a `Bool` key on a `String` table, an `Any` entry on a `Bool` table, and builds dense `U64` dispatch caches with domain sizes `0`, `-1`, and `65,537`. Every invalid call is refused with an error. Catches silent cross-type table corruption or oversized dense cache allocations.
- **State:** active · **Status:** ⬜

### TEST-STACK-PROTO-CONTRACTS

- **Proves:** REQ-STACK-PROTOCOL-CONTRACT
- **Class:** happy
- **Layer:** integration
- **Content:** A protocol author registers a custom protocol with startup (one succeeding, one failing), parse, and shutdown hooks, a heuristic parser, and a lazy container passing explicit input and shared state via its lazy context. The failing startup hook is isolated into stack build diagnostics while the second protocol still starts, shutdown runs for both protocols on stack shutdown, and the lazy populator receives identical input and shared state in both Build and Skip modes. Catches startup failure aborting sibling protocols or losing lazy input in Skip mode.
- **State:** active · **Status:** ⬜

### TEST-STACK-CONTEXT-DISPATCH

- **Proves:** REQ-STACK-PARSE-CONTEXT
- **Class:** happy
- **Layer:** integration
- **Content:** A developer inspects an empty parse context (unindexed, tree-building true, replay false, no stack, absent protocol ID, no dispatch provenance, and presence recording as safe no-ops) and verifies dispatch provenance inside dispatched protocols across `U64`, `String`, `Bytes`, `Bool`, `Any`, and direct (none) invocations, plus a three-protocol chain (`outer` → `middle` via table `first` → `leaf`): dispatch-present flag, key kind, table ID, caller protocol ID, and typed key extraction match the exact hop while mismatched key accessors return absent, direct calls, resolved parse handlers, and heuristic dispatch clear the outer hop's provenance (no dispatch present, absent caller and table), and cached unique `U64` dispatch (by ID, dense cache, and sparse cache) updates provenance to `middle`, table `second`, and key `2`. Catches stale dispatch provenance leaking into direct or heuristic hops or wrong caller protocol ID.
- **State:** active · **Status:** ⬜

### TEST-STACK-INGEST-WATERMARK

- **Proves:** REQ-STACK-INGEST-GATE
- **Class:** happy
- **Layer:** unit
- **Content:** A stateful protocol creates an ingest gate (initial watermark absent), enters an outer and nested inner scope for packet `5` verifying replay is false inside the inner scope and watermark advances to `5` with replay true only after the outermost scope exits (and likewise when an error/unwind exits the scope), verifies a parse-context replay flag forces replay true even for a packet ID above the gate's watermark, and verifies entering on a replay and closing an unheld scope are refused. Catches premature watermark advance on tunneled inner scopes or skipped packets re-entering first-parse mutation.
- **State:** active · **Status:** ⬜

### TEST-STACK-INGEST-CONCURRENT

- **Proves:** REQ-STACK-INGEST-GATE
- **Class:** concurrency
- **Layer:** unit
- **Content:** One ingest thread executes 10,000 ascending packets under the ingest gate, recording effects before scope exit, while four replay threads concurrently poll replay status and read published effects for completed IDs. Every thread observing replay true reads the exact published effect with zero races or torn visibility. Catches missing release-acquire ordering on watermark publication.
- **State:** active · **Status:** ⬜

### TEST-STACK-PACKET-PROTO

- **Proves:** REQ-STACK-PACKET-PROTOCOL
- **Class:** happy
- **Layer:** integration
- **Content:** Parsing frames through a stack verifies the built-in `packet` protocol records `"packet"` index group presence, emits `packet`, `packet.id`, `packet.timestamp`, `packet.frame_source_id`, `packet.unparsed_data` (with `"packet.unparsed"` group only when main dispatch succeeded with trailing unconsumed bytes, omitted on error or full consumption), and deferred `packet.info`, skips emitting those fields in Skip mode with no consumers while still indexing and running post-parsers, respects a first-protocol override, isolates main-dispatch and post-parser errors so subsequent post-parsers still execute, and contains field-limit overflow on trailing fields without rolling back the packet index. Catches missing unparsed tail capture, post-parsers skipped after main-dispatch error, or index rollback on full-tree `packet.info` append.
- **State:** active · **Status:** ⬜

### TEST-STACK-PLAN-COMBINE

- **Proves:** REQ-STACK-PARSE-PLAN
- **Class:** happy
- **Layer:** integration
- **Content:** A developer builds parse plans from an empty demand sequence (depth `None`, no parse needed, summary `"none"`), from a frames-only demand (depth `None`), from a packet-depth demand with no observers (depth `Packet`, tree-free `Skip` mode, summary `"packet only, no tree"`), from an observer watching 3 fields paired with a per-field display-text watch on 1 of those fields (depth `Packet`, tree-free `Skip` mode, summary `"fields only, no tree (3 fields, 1 observer)"`, and effective parse options preserving both watches), from an observer watching all fields (depth `Packet`, tree-free `Skip` mode, summary `"fields only, no tree (all fields, 1 observer)"`), and from an index + cache + observer + full-tree demand with repeated identical cache and index references (depth `FieldTree`, `Build` mode, preserved observer order, replay recording enabled when any demand sets it, summary `"field tree (1 observer), value cache, index"`). Catches miscomputed parse depth, dropped observers or display-text watches, or wrong verbose summary strings.
- **State:** active · **Status:** ⬜

### TEST-STACK-PLAN-ERRORS

- **Proves:** REQ-STACK-PARSE-PLAN
- **Class:** error
- **Layer:** integration
- **Content:** A developer constructs a fields-only demand with a missing observer (refused) and submits invalid demand combinations to parse-plan creation covering all seven refusal codes: two distinct value caches, two distinct packet indexes, a cache bound to another stack, an index bound to another stack, a watch or display-text watch with a missing observer, an out-of-range depth value, and the same observer instance listed twice, plus a missing stack argument. Every invalid combination is refused with its exact error code and diagnostic message and yields no plan. Catches silently overwriting a second cache/index or binding cross-stack consumers.
- **State:** active · **Status:** ⬜

### TEST-STACK-RESULT-STATES

- **Proves:** REQ-STACK-PARSE-RESULT
- **Class:** happy
- **Layer:** unit
- **Content:** A developer constructs protocol outcomes for consumed `0`, consumed `42`, not-dispatched, and a custom parse error, verifies `0` is distinct from not-dispatched and error propagation forwards errors across nested calls and across threads without thread-local overwrite (measuring zero heap allocations on success and not-dispatched paths in the smallest round), and verifies generic parse outcomes extract the value on success, the error on failure, and refuse reading the absent side. Catches collapsing `0` consumed bytes into not-dispatched or losing error messages across nested calls or thread hops.
- **State:** active · **Status:** ⬜

### TEST-STACK-RUNTIME-EXEC

- **Proves:** REQ-STACK-REGISTRY-EXEC
- **Class:** happy
- **Layer:** integration
- **Content:** On a built stack with protocols, fields, alias groups, index groups, all five protocol-table key types, heuristic tables, post-parsers, and stream reassembly configs, four concurrent threads look up valid and unknown IDs/names, iterate table entries, match heuristics, and resolve direct parse handlers (unknown IDs returning absence; dispatching an unknown protocol ID returning a `"stack"` parse error `"Invalid protocol ID: <id>"` and restoring depth on error); first-parse packets `0`, `1`, `2` advance the watermark while a gap (`4`) is refused and packets `<= 2` run as concurrent lock-free replays. Catches stale depth after error, unknown-ID abort, or broken replay watermark enforcement.
- **State:** active · **Status:** ⬜

### TEST-STACK-SHUTDOWN-RACE

- **Proves:** REQ-STACK-REGISTRY-EXEC
- **Class:** concurrency
- **Layer:** integration
- **Content:** A stack with three protocols—the first failing on shutdown, the second invoking re-entrant release on the same thread while still reading settings, and the third verifying it still runs in registration order—is exercised under both explicit shutdown (first caller receives all failures once; second caller returns immediately without re-running protocols) and concurrent shutdown + release from two threads (release waits until shutdown finishes before releasing the owned settings manager, never fails out to the caller, and exposes captured failures via shutdown diagnostics). Catches double shutdown execution, settings released while shutdown hooks still run, or deadlock on same-thread re-entrant release.
- **State:** active · **Status:** ⬜

### TEST-STACK-BUILDER-REG

- **Proves:** REQ-STACK-BUILDER-REG
- **Class:** happy
- **Layer:** integration
- **Content:** A developer constructs a stack builder (verifying built-in `root` and `packet` protocols, built-in `root` and `packet.*` fields each with a valid index group including auto-assigned groups for `root`, `packet.error`, and `packet.choice`, and all ten core limits registered with `SessionReset` for `reassembly.*`, `Immediate` for others, and inherited flags for the three stream limits), registers protocols with setup callbacks, fields (including a container field sharing its owning protocol's name, explicitly shared-group fields, a field omitting an index group receiving an auto-assigned index group named after the field, a lazy container declaring specific produced index groups, and a protocol-local lazy-container declaration), a heterogeneous multi-member field alias group sharing its name with a protocol table (confirming alias-group names never resolve through field lookup while canonical field names never resolve through alias-group lookup before or after build), entries in all five protocol-table key types (by ID and by name), a heuristic table and parser, post-parsers with mixed priorities (verifying ascending priority then registration-ID order), a stream reassembly config, and protocol settings via the scoped settings registrar. Every query snapshot reflects committed entries, every registered field carries a valid index group, and direct parse-handler resolution returns absent before build. Catches broken namespace exceptions, ungrouped fields lacking a valid index group, field-to-alias lookup cross-fallbacks, wrong post-parser sort order, or missing built-in registrations.
- **State:** active · **Status:** ⬜

### TEST-STACK-BUILDER-GUARDS

- **Proves:** REQ-STACK-BUILDER-REG
- **Class:** error
- **Layer:** unit
- **Content:** On a stack builder, a developer attempts every invalid registration: invalid identifier or display name, protocol/field/alias cross-kind collision (verifying the exact conflicting holder kind), another protocol registering a field with an existing protocol's name, unknown owning protocol ID (including on heuristic protocol table registration, while an absent owner is accepted as unowned), empty/duplicate/unknown/cross-protocol field alias group member list (plus mutating the input array after valid registration), unknown table ID or name, duplicate stream reassembly config, static buffer ceiling smaller than static PDU ceiling, unknown lazy-container field ID or empty/invalid produced index-group list, and registration after build. Every invalid call is refused before state mutation so builder counts and maps remain unchanged. Catches partial registrations left behind on failure, accepting unregistered heuristic-table owners, or post-build table mutation.
- **State:** active · **Status:** ⬜

### TEST-STACK-BUILDER-DEFERRED

- **Proves:** REQ-STACK-BUILDER-BUILD
- **Class:** happy
- **Layer:** integration
- **Content:** A developer subscribes deferred registration callbacks for a protocol, a field, and a protocol table: for an already-registered name (fires immediately), for a grouped field registered later (confirming the subscriber observes the field's index-group assignment already committed when invoked), for a name registered later with two subscribers where the first fails and the second re-subscribes to the same name (both run, re-entrant subscription fires immediately, failure surfaces without undoing the committed registration), for an invalid identifier name (refused immediately), and for a name never registered (produces an unresolved callback warning with exact waiting count at build time). Catches invoking field callbacks before committing index groups, dropped subscribers after an earlier subscriber fails, infinite re-entry loops, or silent unresolved callbacks.
- **State:** active · **Status:** ⬜

### TEST-STACK-BUILDER-BUILD

- **Proves:** REQ-STACK-BUILDER-BUILD
- **Class:** happy
- **Layer:** integration
- **Content:** A developer prepares a second stack builder with a different `frames.maxInterfaces` setting on a shared frame interface registry (verifying the live registry limit stays bound to stack 1 until stack 2 builds), builds a stack lacking `"frame"` with a refused preloaded core-limit value and two protocols where the first fails startup and the second succeeds, and verifies build diagnostics contain the refused-setting warning, the missing-frame-protocol warning, and the startup error while the second protocol still started, live limits switch to the newly built stack, and building a second time from the same builder is refused or prevented at compile time. Catches preparing a builder clobbering an active stack's limits, startup failure aborting sibling protocols, or double-building one builder.
- **State:** active · **Status:** ⬜

### TEST-STACK-PROTO-DECL-EMIT

- **Proves:** REQ-STACK-PROTO-DECL
- **Class:** happy
- **Layer:** integration
- **Content:** A protocol author declares a protocol using the declarative authoring mechanism with machine name, display name, description, fields across two explicit shared index groups declared in reverse alphabetical order plus one standalone field receiving an auto-assigned index group named after the field, an owned `U64` table, an external table reference, dispatch registrations across `U64`/`String`/`Bool`/`Bytes`/`Any` parent tables, settings across scalar, enum, bytes-hex, and array types, and custom registration/start/shutdown hooks. After registration and stack build, stable protocol-name and table-name constants exist, index groups resolve in deterministic ordinal order, all fields carry valid index groups, tables and settings register, loaded setting values are already populated before the custom registration hook runs, external tables resolve via deferred callbacks, and custom start/shutdown hooks execute on stack lifecycle transitions. Catches missing setting pre-load before custom hooks, non-deterministic index-group order, ungrouped standalone fields, or broken table-constant generation.
- **State:** active · **Status:** ⬜

### TEST-STACK-PROTO-DECL-ERRORS

- **Proves:** REQ-STACK-PROTO-DECL
- **Class:** error
- **Layer:** unit
- **Content:** A protocol author supplies invalid declarative protocol definitions: duplicate field name, duplicate setting name, duplicate dispatch table name, invalid character in a protocol/field/index-group name, non-numeric enum setting pair value, odd-length or non-hex bytes-setting default, invalid boolean dispatch key, and missing/malformed declaration arguments. Every invalid declaration is rejected at compile time with an actionable diagnostic and emits no broken registration code. Catches silent duplicate registrations, invalid generated identifiers, or runtime-only failures for static declaration mistakes.
- **State:** active · **Status:** ⬜
