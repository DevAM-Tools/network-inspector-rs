<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Requirements — Stack (protocols, tables, parse plans, and builder)

Continuation of [`stack.md`](stack.md) for protocol dispatch tables, protocol contracts, parse context, ingest gating,
parse options/plans, stack execution, and stack building.

### Protocol tables, contracts, context, and ingest gating

- **REQ-STACK-PROTOCOL-TABLES** — The system shall provide protocol dispatch tables supporting five key types (`U64`, ordinal
    `String`, value-equal `Bytes` via immutable uppercase-hex byte keys, `Bool`, and keyless `Any`), heuristic dispatch
    tables, and startup-computed `U64` dispatch caches ([core-stack § Protocol tables and dispatch caches](../../docs/reference/core-stack.md#protocol-tables-and-dispatch-caches)):
    tables shall be populated single-threaded during stack build and read concurrently without locks after build, deduplicate
    repeated registrations of the same protocol under one key while preserving registration order for distinct protocols,
    refuse registration with a mismatched key type, evaluate heuristic parsers in registration order stopping at the first
    match without allocation, and build dense (domain size in `1..=65,536`, refusing values outside that range) and sparse
    `U64` dispatch caches containing only single-protocol keys (leaving multi-protocol keys uncached for full table dispatch
    and returning empty/absent caches for unknown table IDs).
  - **Done when:** A protocol author registers protocols across all five table key types (observing deduplication, registration
    order, byte-key content equality and uppercase hex formatting, and wrong-key-type refusal), registers two overlapping
    heuristic parsers observing the first registered wins, and builds dense and sparse `U64` caches during startup observing
    unique keys cached, multi-protocol keys omitted, and out-of-range dense domain sizes (`0`, `65,537`) refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-PROTOCOL-CONTRACT** — The system shall define public contracts for protocol dissectors (machine name, required
    display name, optional description, startup hook, shutdown hook, and parse entry), heuristic payload matchers (target
    protocol ID, name, display name, optional description, and side-effect-free test), and lazy container populators
    (receiving a call-scoped context with an eager-only container write cursor, read-only non-materializing access to the
    sealed packet, packet buffers, already-published parent/child/sibling fields, and stack metadata,
    borrowed input value available in both Build and Skip modes, and optional shared state), isolating startup failures into
    stack build diagnostics so subsequent protocols still start and invoking shutdown even for protocols whose startup failed.
  - **Done when:** A protocol author implements a protocol with startup, parse, and shutdown hooks, a heuristic parser, and a
    lazy populator reading its input value, shared state, parent/sibling fields, packet buffers, and stack metadata in both
    Build and Skip modes, and verifies a failing startup hook is recorded as a build diagnostic while later protocols still
    start and shutdown still runs on teardown.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-PARSE-CONTEXT** — The system shall pass a scoped, non-escaping parse context through synchronous protocol
    dissection carrying stack reference, executing protocol ID, tree-building flag (default true on an empty context), replay
    flag, optional packet index (with eager protocol and index-group presence recording — marked in the eager parse context
    even for groups whose fields are decoded lazily so presence indexing remains sound in tree-free mode — acting as
    zero-overhead no-ops when unindexed),
    physical call-chain depth tracking, and an engine-created read-only dispatch provenance describing the table hop (key kind
    among none, `U64`, `String`, `Bytes`, `Bool`, `Any`, dispatch-present flag, table ID, caller protocol ID, and exact typed
    key extraction returning absent for non-matching key kinds).
  - **Done when:** A protocol inspects an empty parse context (verifying unindexed, tree-building true, replay false, no stack,
    absent protocol ID, no dispatch provenance, and no-op recording) and inspects dispatch provenance inside a dispatched
    protocol across all five key kinds plus direct calls (verifying exact table ID, caller protocol ID, and typed key
    extraction while wrong-kind accessors return absent).
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-INGEST-GATE** — The system shall provide a first-parse-versus-replay gate and scoped guard for stateful
    protocols that reports replay status lock-free from any thread whenever either the parse context's
    replay flag is true or `packet_id <= watermark` (with the watermark initialized to absent and 64-bit wide), refuses
    entering a first-parse scope on any replay, supports nested same-packet first-parse scopes on the single first-parse
    thread so inner scopes remain first-parse, monotonically advances the watermark with release publication only when the
    outermost scope ends (including on error or unwind), and refuses closing a scope when no scope is open.
  - **Done when:** A stateful protocol enters nested scopes for packet `5` observing non-replay inside the inner scope and
    watermark `5` with replay true after the outermost scope exits (even if an error occurred inside), verifies the parse
    context's replay flag forces replay true for skipped packet IDs, verifies entering on a replay and closing an unheld
    scope are refused, and verifies concurrent replay threads observing replay true see every effect published inside the
    scope.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-PACKET-PROTOCOL** — The system shall include built-in `root` (owning the synthetic root field) and `packet`
    (registering index groups `packet` and `packet.unparsed` and fields `packet`, `packet.id`, `packet.timestamp`,
    `packet.frame_source_id`, `packet.info`, `packet.unparsed_data`;
    [core-stack § Built-in packet protocol](../../docs/reference/core-stack.md#built-in-packet-protocol)) protocols; during
    parsing the `packet` protocol shall record `packet` group presence, emit metadata fields only when field consumers exist,
    dispatch to the first-protocol override if valid else the stack's `frame` protocol with isolated error containment so
    registered post-parsers always run in order with isolated error containment, append `packet.unparsed_data` (and record
    `packet.unparsed`) only when main dispatch succeeded with unconsumed trailing bytes, append `packet.info` as a deferred
    string when demanded, contain field-limit overflow on trailing fields without rolling back the packet index, and report
    the full frame byte length consumed.
  - **Done when:** A developer parses frames through a stack observing `packet`, `packet.id`, `packet.timestamp`,
    `packet.frame_source_id`, `packet.unparsed_data` (only on partial success), and deferred `packet.info`, observes a
    first-protocol override taking precedence over `frame`, observes post-parsers still running when main dispatch or an
    earlier post-parser fails, observes tree-free parses without consumers skipping field emission while still indexing, and
    observes a full field tree containing trailing-field overflow without index rollback.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Parse plans, parse outcomes, and stack runtime

- **REQ-STACK-PARSE-PLAN** — The system shall combine zero or more consumer parse demands (each declaring a requested parse
    depth `None < Packet < FieldTree`, an optional field observer paired with its watched-fields filter and its per-field
    display-text watch—defaulting to none so tree-free parses format custom text and gated custom representations only for
    explicitly watched fields—an optional value cache, an optional packet index, and a replay-recording flag; a fields-only
    demand creation shall refuse a missing observer) into one validated parse plan and effective parse options
    ([core-stack § Parse demands, options, and plans](../../docs/reference/core-stack.md#parse-demands-options-and-plans)):
    an empty demand sequence shall yield depth `None` and require no parsing; any demand carrying an observer, value cache,
    or packet index shall raise the effective depth to at least `Packet`; field-tree construction shall be enabled only when
    the combined depth is `FieldTree` and skipped otherwise; identical cache or index references repeated
    across demands shall deduplicate while conflicting distinct caches, conflicting distinct indexes, foreign-stack caches
    or indexes, invalid depth values, missing observer entries, and duplicate observer instances shall be refused with
    structured parse-plan error codes; observer order and each observer's watched-fields and display-text watches shall be
    preserved; replay recording shall be enabled when any demand requests it; and a human-readable plan summary shall format
    the exact depth, watched-field and observer counts, cache, and index presence.
  - **Done when:** A developer combines demands from a field-tree viewer, a packet index, a value cache, and two observers
    (one specifying a per-field display-text watch) observing `FieldTree` depth, `Build` mode, preserved observer order and
    display-text watch, and the exact summary string; combines only an observer watching `3` fields observing `Packet` depth,
    `Skip` mode, and summary `"fields only, no tree (3 fields, 1 observer)"`; passes an empty demand list observing `None`
    depth and no parse needed; and triggers a missing-observer fields-only demand and all seven parse-plan error codes
    observing structured refusal with no plan produced.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-PARSE-RESULT** — The system shall represent protocol dissection outcomes as three mutually exclusive states—a
    non-negative consumed byte count (64-bit wide in target, `REQ-PLATFORM-WIDE-COUNTS`), a distinct not-dispatched marker
    (distinct from zero consumed bytes), or an expected parse error—and shall represent generic sub-parse outcomes as either
    a typed value or an expected parse error, propagating errors cleanly as return values, without heap allocation on
    success or not-dispatched paths, and without thread-local error state that can be overwritten by nested calls or
    corrupted across thread boundaries.
  - **Done when:** A protocol returns consumed `0`, consumed `42`, not-dispatched, and a parse error (observing `0` distinct
    from not-dispatched, error propagation preserving protocol and message across nested calls and threads, and zero heap
    allocations on success and not-dispatched paths), and a generic sub-parser returns a typed value or a parse error
    observing exact extraction and refusal when querying the absent side.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-REGISTRY-EXEC** — The system shall provide an immutable post-build runtime stack exposing lock-free O(1)
    lookups by dense identifier and ordinal machine name for protocols, fields, field alias groups, index groups, protocol
    tables (plus full entry iteration for all five key types), heuristic tables, post-parsers, stream reassembly
    configurations, build diagnostics, settings, live core limits, the shared frame interface registry, error stack-trace
    preference, and direct parse-handler resolution (returning absence for unknown IDs or names); it shall optionally allow
    registering and removing persistent stack-level field observers (`REQ-FIELD-OBSERVER`, zero overhead when none are
    registered); during dissection it shall track a monotonic 64-bit first-parse packet-ID watermark (`0, 1, 2, ...`, refusing
    gaps and classifying any packet ID at or below the watermark as lock-free concurrent replay), return an
    expected `"stack"` parse error for unknown protocol IDs, unwind protocol call depth on error, invoke every protocol's
    shutdown hook once in registration order across concurrent callers isolating per-protocol failures into one aggregate
    failure for explicit shutdown, and during idempotent stack release wait for any concurrent shutdown on another thread (or
    defer owned settings-manager release on re-entrant same-thread release inside shutdown) while publishing captured shutdown
    errors as shutdown diagnostics rather than failing.
  - **Done when:** Four reader threads concurrently query protocol, field, alias-group, index-group, table, and heuristic
    lookups and replay packets at or below the watermark while verifying unknown IDs return absence (and unknown dispatch IDs
    return a `"stack"` parse error), a packet-ID gap is refused, explicit shutdown runs every protocol in registration order
    even when the first fails (returning all failures once and ignoring second calls), and concurrent or re-entrant stack
    release waits safely without dropping settings mid-shutdown and publishes shutdown failures in shutdown diagnostics.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Stack building and deferred registration

- **REQ-STACK-BUILDER-REG** — The system shall provide a single-threaded stack builder initialized with a settings manager
    (transferred to the built stack) and a shared frame interface registry that immediately registers built-in `root` and
    `packet` protocols, built-in fields (`root`, `packet`, `packet.id`, `packet.timestamp`, `packet.frame_source_id`,
    `packet.info`, `packet.unparsed_data`, `packet.error`, `packet.choice`), and all eleven core limits (assigning
    `SessionReset` activation to `reassembly.*` limits, `Immediate` activation to all others, registering the three stream
    limits as inherited limits, and recording refused stored core limits as build setting warnings); it shall allow
    registering protocols (with optional post-registration callback), fields (every field always belongs to a valid index
    group: an explicitly supplied shared index group, or an automatically created/bound index group named identically to
    the field's machine name when none is given, including built-in fields), lazy-container output declarations (declaring
    specific produced index groups, protocol-local output, or leaving undeclared/open as the safe default for extension
    containers), field alias groups (non-empty, duplicate-free, owning-protocol members,
    defensively copied, preserving order and allowing heterogeneous field types), index groups, protocol tables and typed
    table entries (`U64`, `String`, `Bytes`, `Bool`, `Any`, by ID or name), heuristic protocol tables and parsers,
    post-parsers (kept sorted by ascending priority then registration order), stream reassembly configs (one per protocol,
    refusing a static buffer ceiling smaller than the static PDU ceiling), and settings through a non-escaping scoped
    registrar; protocols, fields, and field alias groups shall share one ordinal conflict namespace where only a protocol's
    own container field may carry its owning protocol's name while protocol tables and heuristic tables keep separate
    namespaces; every registration shall validate all inputs before mutating state so failed calls leave no partial entry
    behind; and registration after build shall be refused.
  - **Done when:** A developer registers protocols, fields (including a container field matching its owning protocol's name
    and an alias group coexisting with a same-named protocol table), dispatch tables, heuristic tables, post-parsers (observing
    priority-then-registration ordering), stream reassembly configs, and protocol settings; verifies cross-kind name collisions
    report the conflicting holder kind, invalid names, unknown IDs, cross-protocol or duplicate alias members, duplicate
    reassembly configs, and a buffer ceiling smaller than the PDU ceiling leave builder state untouched; and verifies
    registration after build is impossible or refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-STACK-BUILDER-BUILD** — The system shall support order-independent deferred registration callbacks for protocols,
    fields, and protocol tables (validating name grammar at subscription, invoking immediately if already registered, else
    queuing in subscription order and firing after target commit with re-entrant subscriptions answered immediately and all
    waiting subscribers invoked even if an earlier subscriber fails without rolling back the registration) and a single-shot
    stack build operation that freezes all registries, name maps, sorted post-parsers, and pre-bound parse handlers,
    auto-discovers the `"frame"` protocol by name (recording a missing-frame-protocol build warning when absent), emits build
    callback warnings for every still-unresolved deferred callback, binds live `frames.maxInterfaces` and
    `frames.maxCachedPayload` holders onto the shared frame interface registry only upon build (never while a replacement
    builder is still being configured), invokes every protocol's startup hook once in registration order isolating startup
    failures into build startup errors so sibling protocols still start, attaches all build diagnostics to the returned stack,
    and prevents building a second stack from the same builder.
  - **Done when:** A developer subscribes deferred callbacks for a protocol, field, and table (one already registered, one
    registered later with a failing first subscriber and succeeding second subscriber, and one never registered), builds the
    stack without `"frame"` and with one protocol failing startup, and observes immediate firing for existing names, both
    subscribers executing on late commit without rollback, missing-frame-protocol warning, unresolved callback warnings, and
    isolated startup errors on the built stack's build diagnostics while later protocols still started, live interface/cache
    limits bound to the shared registry only after build, and a second build refused or prevented at compile time.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Declarative protocol authoring

- **REQ-STACK-PROTO-DECL** — The system shall provide a zero-reflection, compile-time declarative protocol authoring
    mechanism ([core-stack § Declarative protocol authoring](../../docs/reference/core-stack.md#declarative-protocol-authoring-and-compile-time-diagnostics))
    allowing a protocol author to declare a protocol's machine name, display name, and optional description, its typed fields
    (all thirteen field types, with an explicit shared index group or an auto-assigned field-named index group, optional lazy
    output declarations, and optional description), its owned dispatch tables (all five key types,
    generating stable compile-time protocol-name and table-name constants and table-ID accessors), its external dispatch-table
    references (resolved via deferred table registration), its registrations into parent dispatch tables (`U64`, `String`,
    `Bool`, `Bytes`, `Any`), its protocol settings (all twelve non-limit setting types, registered via the scoped settings
    registrar and loaded into protocol backing fields before custom setup hooks run), and optional custom setup, startup, and
    shutdown hooks; index groups shall be resolved in deterministic lexicographic order regardless of declaration order, and
    compile-time validation shall reject duplicate field, setting, or table names within a protocol, invalid identifier
    characters, non-numeric enum-setting values, invalid hex byte-setting defaults, invalid boolean dispatch keys, and absent
    elements in array-setting defaults without generating broken output.
  - **Done when:** A protocol author declares a protocol with fields (across multiple index groups), an owned `U64` table, an
    external table reference, a parent table registration, typed settings (including enum and byte-hex defaults), and custom
    hooks, builds it observing stable name constants, deterministic registration order, loaded setting values visible in the
    custom registration hook, and compile-time rejection of duplicate field/setting/table names, invalid identifier characters,
    non-numeric enum pairs, and odd-length hex defaults.
  - **State:** active · **Met:** ⬜
  - **Proof:** test
