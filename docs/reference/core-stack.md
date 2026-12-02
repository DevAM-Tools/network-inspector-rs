<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Core stack, tables, and protocol contracts reference

Exact enumerations, dispatch cache bounds, built-in `packet` / `root` fields, parse options, parse plan rules, stack
execution, and builder rules for the protocol stack.

## Protocol tables and dispatch caches

### `ProtocolTableKeyType` and `DispatchKeyKind`

| Value | `ProtocolTableKeyType` | `DispatchKeyKind` | Semantics |
|-------|------------------------|-------------------|-----------|
| `0` | `U64` | `None` (no table hop) | — |
| `1` | `String` (ordinal) | `U64` | Unsigned 64-bit numeric key |
| `2` | `Bytes` (`BytesKey`) | `String` | Ordinal case-sensitive string key |
| `3` | `Bool` | `Bytes` | Content-equal byte key; `BytesKey` `Display` formats uppercase hex with no separators (`"AB01"`, `""` for empty) |
| `4` | `Any` (keyless catch-all) | `Bool` | Boolean `false` / `true` dispatch |
| `5` | — | `Any` | Keyless wildcard dispatch |

- **Table lifecycle:** Populated single-threaded during build; immutable and lock-free readable after build. Duplicate
  registration of the same `ProtocolId` under one key is a no-op; distinct protocols keep registration order. Registering a
  key of the wrong `KeyType` is refused with an error.
- **Heuristic table (`HeuristicProtocolTable`):** Evaluates `HeuristicParser::test(data)` in registration order without
  allocation and returns the first matching `ProtocolId`.
- **Pre-computed `U64` dispatch caches:**
  - Built once in `Protocol::on_start(stack)`.
  - Only keys with **exactly one** registered protocol are cached; keys with `0` or `>= 2` protocols remain uncached so
    callers fall back to full table dispatch. Unknown `ProtocolTableId` yields an empty cache.
  - **Dense domain bound (`FACT`):** `domain_size` must be in `1..=65,536` (16-bit protocol key
    domain); values `< 1` or `> 65,536` are refused with a range error.
  - Dense and sparse `u64` dispatch caches forward `DispatchContext::for_u64(table_id, key, context.self_protocol_id)` to
    `Stack::call_dispatched_protocol`.

## Built-in packet protocol

- **`RootProtocol`:** `name = "root"`, `ui_name = "Root"`, `description = "Owning protocol for the root field"`. Owns the
  synthetic root field (`root_field_id`). `parse` returns `Consumed(0)`.
- **`PacketProtocol`:** `name = "packet"`, `ui_name = "Packet"`, `description = "Top-level packet protocol with metadata fields and frame dispatch"`.
  - Index groups: `"packet"` (recorded on every parse), `"packet.unparsed"` (recorded only when main dispatch succeeded and
    `frame_consumed < data.len()`).
  - Fields registered by `PacketProtocol`:

| Field name | UI name | `FieldType` | Index group | Description |
|------------|---------|-------------|-------------|-------------|
| `packet` | `Packet` | `None` | `packet` | Container for packet-level metadata |
| `packet.id` | `Packet Id` | `U64` | `packet` | Unique sequential packet identifier |
| `packet.timestamp` | `Timestamp` | `Timestamp` | `packet` | Capture timestamp |
| `packet.frame_source_id` | `Frame Source` | `U64` | `packet` | Frame source identifier |
| `packet.info` | `Info` | `String` | `packet` | Packet summary/info line set by sub-protocols (appended deferred at step 5) |
| `packet.unparsed_data` | `Unparsed Data` | `Bytes` | `packet.unparsed` | Trailing bytes the frame protocol did not consume (zero-copy slice) |

- **Execution order:**
  1. Record `"packet"` group presence.
  2. If the packet has field consumers: emit `packet`, `packet.id`, `packet.timestamp`, `packet.frame_source_id`.
  3. Dispatch to `first_protocol_override` (if set) else `stack.frame_protocol_id()` inside error containment (errors
     recorded as `packet.error` / `error_count`; already-appended fields survive).
  4. Execute all `stack.post_parsers()` in order (each receiving root as parent, errors isolated individually).
  5. Inside a field-append error guard (so full-tree packets never trigger outer index rollback):
     - If main dispatch succeeded and `frame_consumed < data.len()`: record `"packet.unparsed"` group and (if
       field consumers are active) append `packet.unparsed_data`.
     - If field consumers are active and `packet.info` is wanted: append deferred `packet.info` and record its slot index.
  6. Return `Consumed(data.len())`.

## Ingest gate and parse context rules

- **`IngestGate`:** `watermark` starts as `Option<PacketId>::None`. `is_replay(context, id)` is
  `context.is_replay() || id <= watermark` (acquire load). `enter(context, id)` returns an error if
  `is_replay`, increments single-thread nesting depth, and returns an `IngestScope` RAII guard. Dropping `IngestScope`
  decrements nesting depth, and when nesting reaches `0` and `id > watermark`, release-stores `watermark = Some(id)`.
- **`ParseContext<'a>`:** Stack-scoped borrowed context (default has `has_index = false`, `has_field_tree = true`,
  `is_replay = false`, `self_protocol_id = None`, `dispatch = None`). Carries thread-local
  physical protocol depth across nested/reentrant parses.
- **`LazyContext<'a>`:** Stack-scoped borrowed context carrying read-only non-materializing access to the sealed packet,
  stack, buffers, parent/sibling fields, `input: &FieldValue`, and optional shared state.

## Parse demands, options, and plans

### `ParseDepth`

| Value | Name | Meaning |
|-------|------|---------|
| `0` | `None` | Frames only; do not parse into packets |
| `1` | `Packet` | Parse packets with `FieldTreeMode::Skip` (index, value cache, observers, packet metadata) |
| `2` | `FieldTree` | Parse packets with `FieldTreeMode::Build` (full field tree) |

- Convenience presets on `ParseDemand`: `FramesOnly` (`depth = None`), `FieldTree` (`depth = FieldTree`), `fields(observer)` (`depth = Packet, observer`).
- `ParseObserver`: `observer` (required), `watch` (defaults to `FieldWatch::None`), `display_text` (`FieldWatch`, default `FieldWatch::None`: selects which fields have custom text and gated custom representation built in a tree-free parse).
- `ParseOptions`: `field_tree` (default `Build`), `cache` (default `None`), `record_on_replay` (default `false`), `index` (default `None`), `first_protocol` (default `None`), `observers` (default empty).

### `ParsePlanErrorCode`

| Value | Name | Trigger |
|-------|------|---------|
| `0` | `None` | No error |
| `1` | `MultipleValueCaches` | Two or more demands specify distinct value cache instances |
| `2` | `MultipleIndexes` | Two or more demands specify distinct packet index instances |
| `3` | `CacheStackMismatch` | A demand's value cache belongs to a different stack |
| `4` | `MissingObserver` | A demand specifies a non-`None` `watch` or `display_text` watch without an `observer` |
| `5` | `InvalidDepth` | A demand carries a `ParseDepth` outside `{None, Packet, FieldTree}` |
| `6` | `DuplicateObserver` | The same observer instance appears in more than one demand |
| `7` | `IndexStackMismatch` | A demand's packet index belongs to a different stack |

### `ParsePlan` `Display` summary format

| Effective depth & observers | Base text | Optional suffixes (in order) |
|-----------------------------|-----------|------------------------------|
| `Depth == None` | `"none"` | — |
| `Depth == FieldTree`, `0` observers | `"field tree"` | `", value cache"`, `", index"` |
| `Depth == FieldTree`, `N >= 1` observers | `"field tree (N observer[s])"` | `", value cache"`, `", index"` |
| `Depth == Packet`, `0` observers | `"packet only, no tree"` | `", value cache"`, `", index"` |
| `Depth == Packet`, `N >= 1` observers, any observer watches `All` | `"fields only, no tree (all fields, N observer[s])"` | `", value cache"`, `", index"` |
| `Depth == Packet`, `N >= 1` observers, none watches `All` | `"fields only, no tree (K field[s], N observer[s])"` (`K` = distinct watched field count across observers) | `", value cache"`, `", index"` |

## Parse outcomes and stack runtime

- **Protocol outcome (`ParseOutcome`):**
  - Three mutually exclusive states: `Consumed(u64)`, `NotDispatched` (distinct from `0` consumed bytes), and `Error(ParseError)`.
  - `Display` formats: `"Ok(<n>)"`, `"NotDispatched"`, `"Error(<error.message>)"`.
  - Fallible helper results use `Result<T, ParseError>`.
- **Stack runtime (`Stack`):**
  - Immutable post-build name lookups (ordinal case-sensitive) and dense zero-based ID arrays for protocols, fields, field alias groups, index groups, protocol tables, heuristic tables, post-parsers, stream reassembly configs, build diagnostics, settings manager, live core limits (`CoreLimitSet`), shared `FrameInterfaceRegistry`, and backtrace-capture policy.
  - Protocol dispatch: unknown `ProtocolId` returns `ParseError::custom("stack", "Invalid protocol ID: <id>")`.
  - Depth limit (`packet.maxProtocolDepth`, minimum depth `4`): shallow dispatches with zero-based `depth < 4` skip reading the live limit; at `depth >= 4`, if `depth >= effective.ceiling()`, returns `ParseError::custom("stack", ...)` with the `packet.maxProtocolDepth` hit sentence (`"Protocol dispatch requested level <depth + 1>"`).
  - Shutdown latch states: `0` (running) → `1` (shutting down on owning thread) → `2` (done). `shutdown()` runs every `Protocol::on_shutdown(stack)` once in registration order and returns collected shutdown errors to the first caller if any failed; `Drop` is single-shot, captures shutdown errors into `shutdown_diagnostics` without panicking, waits until state `2` (or defers final cleanup on re-entrant same-thread drop inside `on_shutdown`), and releases the settings manager.

## Stack builder rules and built-in registrations

- **Built-ins registered by `StackBuilder::new` (before any caller registration):**
  - Protocols: `root` (`RootProtocol`), `packet` (`PacketProtocol`).
  - Fields (every field always belongs to a valid index group — explicit shared group, or auto-assigned group named identically to the field): `root` (owned by `root`, `FieldType::None`, auto-group `root`), `packet` (`None`, group `packet`), `packet.id` (`U64`, group `packet`),
    `packet.timestamp` (`Timestamp`, group `packet`), `packet.frame_source_id` (`U64`, group `packet`), `packet.info`
    (`String`, group `packet`), `packet.unparsed_data` (`Bytes`, group `packet.unparsed`), `packet.error` (`String`, auto-group `packet.error`),
    `packet.choice` (`String`, auto-group `packet.choice`, description `"Groups alternative parse results from ambiguous protocol dispatch"`).
  - Lazy-container output scopes (frozen at `build`): (1) **Declared index groups** (`lazy_produces_groups` — exact non-empty list of index groups the container may emit, keeping sibling lazy containers in the same protocol closed when disjoint), (2) **Protocol-local** (`protocol_local_lazy` — emits only fields of its owning protocol, keeping foreign protocols' watches from expanding it), or (3) **Open / undeclared** (default safe fallback for extension containers that may emit foreign-protocol fields).
  - Core limits: all 10 registered on `SettingsManager` (`reassembly.*` with `SettingActivation::SessionReset`,
    all others with `SettingActivation::Immediate`; `reassembly.maxStreamPduSize`, `reassembly.maxStreamBufferSize`, and
    `reassembly.maxStreamRebases` registered as inherited limits); refused preloaded/stored values recorded as
    `BuildSettingWarning` entries in `build_diagnostics`.
- **Conflict namespaces (all ordinal case-sensitive):**
  - Shared namespace: **protocols**, **fields**, and **field alias groups** (first registration wins; duplicate reports
    `RegistrationHolderKind`: `Protocol`, `Field`, or `FieldAliasGroup`). Sole exception: a protocol's own container field
    may share its owning protocol's name.
  - Separate namespaces: **protocol tables**, **heuristic protocol tables**, and **index groups** (may share names with
    fields/aliases, e.g. alias `"udp.port"` and table `"udp.port"`).
- **Build sequence (`StackBuilder::build`):**
  1. Consumes the builder by value so a second build and post-build registrations are compile-time impossible.
  2. Collects registration diagnostics (`BuildSettingWarning`) + unresolved deferred callbacks (`BuildCallbackWarning` for
     `Protocol`, `Field`, `ProtocolTable`).
  3. Freezes arrays, pre-binds protocol parse dispatch entries, sorts post-parsers by `(priority asc, id asc)`, freezes ordinal name maps
     and stream reassembly configs, and auto-discovers `"frame"` protocol (`MissingFrameProtocol` warning if absent).
  4. Binds live `frames.maxInterfaces` and `frames.maxCachedPayload` holders onto `FrameInterfaceRegistry` (deferred until
     `build` so preparing a replacement builder never alters an active capture).
  5. Calls `Protocol::on_start(stack)` in registration order, catching any startup failure into `BuildStartupError` on
     `Stack::build_diagnostics` so later protocols still start.

## Declarative protocol authoring and compile-time diagnostics

- **Generated / expanded elements for a declared protocol:**
  - Stable compile-time constants for protocol name, display name, index-group names, and public dispatch-table names.
  - Protocol metadata (`name`, `ui_name`, optional `description`) and protocol/index-group ID backing storage.
  - Registration routine (`register_fields`) executing in fixed order:
    1. Resolve all referenced index groups sorted in ordinal byte order for reproducible builds.
    2. Register all declared fields (`None`, `I64`, `U64`, `F64`, `String`, `Bytes`, `MacAddress`, `IPv4Address`,
       `IPv6Address`, `Eui64`, `Uuid`, `Timestamp`, `Bool`), with or without index group and description.
    3. Register owned dispatch tables (`U64`, `String`, `Bytes`, `Bool`, `Any`) and expose public table-ID accessors.
    4. Subscribe external table references via deferred table-registration callbacks.
    5. Register all declared settings (`Bool`, `String`, `F64`, `U64`, `I64`, `Bytes` from pre-validated hex, `Enum` from
       pre-validated `Name=Value;...` pairs, `BoolArray`, `StringArray`, `F64Array`, `U64Array`, `I64Array`) via
       `SettingsRegistrar`.
    6. Register protocol into parent dispatch tables (`U64`, `String`, `Bool`, `Bytes`, `Any` by table name).
    7. Load current setting values from `builder.settings()` into protocol backing fields (falling back to declared defaults).
    8. Invoke optional custom registration hook.
  - Lifecycle wrappers delegating `on_start` and `on_shutdown` to optional custom hooks.

### Compile-time validation diagnostics

| Condition | Enforcement |
|-----------|-------------|
| Duplicate field name within one protocol | Compile-time macro uniqueness check |
| Duplicate setting name within one protocol | Compile-time macro uniqueness check |
| Duplicate dispatch table name within one protocol | Compile-time macro uniqueness check |
| Invalid character outside `[A-Za-z0-9._]` in protocol, field, index-group, or dispatch-table name | Compile-time macro grammar check |
| Non-numeric (`!u64`) value in enum setting allowed-value pair | Typed enum pairs (`("Name", 1u64)`) checked by `rustc` |
| Generic protocol declaration | Macro syntax accepts concrete protocol struct only |
| Non-boolean key in bool dispatch-table registration | Typed macro parameter (`bool`) checked by `rustc` |
| Unknown field type | Macro accepts only closed set of 13 field types (compile error on typo) |
| Odd-length or non-hex bytes-setting default | Compile-time byte-slice literal (`&[0x01, 0xAB]`) or `const` hex validation |
| Incomplete declarative attribute payload | Macro grammar requires mandatory arguments (compile error) |
| Premature custom-text formatting | `FieldWriter` takes a lazy formatter closure evaluated only when `wants_custom_text` is true (zero premature allocation by signature) |
| Capturing lazy populator closure | `LazyPopulator` is a non-capturing function pointer `fn(&mut LazyContext<'_>) -> ParseOutcome` — capturing locals is a hard compile error |
