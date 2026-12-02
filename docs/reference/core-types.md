<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Core identifiers, metadata, errors, and modes — reference

Exact vocabularies, enum discriminants, diagnostic templates, and metadata fields for core identifiers, descriptors,
errors, and modes. Requirements: [stack](../../spec/requirements/stack.md).

## Strong identifier spaces

- `FrameId` and `PacketId` are always **64-bit unsigned (`u64`)** on every target (including 32-bit and WebAssembly) and are **publicly constructible** from outside Core.
- `FieldId` is **16-bit unsigned (`u16`, max `65,534`)** (keeping `FieldBody` at `72 B` and `Field<'a>` at `16 B`), and per-packet field slot indices stay **16-bit (`65,534` fields/packet)**.
- `ProtocolId`, `FieldAliasGroupId`, `IndexGroupId`, `ProtocolTableId`, `HeuristicProtocolTableId`, `PostParserId`, `FrameSourceId`, and `FrameInterfaceId` are **32-bit unsigned (`u32`)** and — together with `FieldId` — are **internally constructible only** inside Core (opaque handles preventing forged IDs).

| Identifier | Identifies | Scope / notes |
|------------|------------|---------------|
| `ProtocolId` | Registered protocol | Dense index in stack protocol table and packet index protocol bitmaps |
| `FieldId` | Registered field definition | Dense index in stack field table; disjoint from `FieldAliasGroupId` |
| `FieldAliasGroupId` | Registered field alias group | Own ID space; alias names never resolve through field-ID lookup |
| `IndexGroupId` | Registered cross-packet index group | Dense index in packet index group bitmaps |
| `ProtocolTableId` | Registered keyed protocol dispatch table | Dense index in stack protocol table list |
| `HeuristicProtocolTableId` | Registered heuristic protocol dispatch table | Dense index in stack heuristic table list |
| `PostParserId` | Registered post-parser | Registration-order tie-breaker after ascending `Priority` |
| `FrameSourceId` | Registered frame source | Owned by a frame-interface registry |
| `FrameInterfaceId` | Registered capture interface | Owned by a frame-interface registry |
| `FrameId` | Captured frame | Zero-based frame index within a source/session |
| `PacketId` | Parsed packet | Zero-based packet index within a session/stack |

## Metadata descriptors

| Descriptor | Fields | Notes |
|------------|--------|-------|
| `ProtocolInfo` | `id`, `name`, `ui_name`, `description: Option` | Immutable after build |
| `FieldInfo` | `id`, `protocol_id`, `name`, `ui_name`, `field_type`, `description: Option`, `index_group: Option`, `has_protocol_local_lazy_output` | `ui_name` is the default display-line label (Sync with exporter catalog `ui_name`) |
| `FieldAliasGroupInfo` | `id`, `protocol_id`, `name`, `description: Option`, `members` (ordered slice of `FieldId`), `member_count` | Members may have heterogeneous `FieldType`s |
| `IndexGroupInfo` | `id`, `name` | Shared by name |
| `ProtocolTableInfo` | `id`, `name`, `ui_name`, `key_type`, `description: Option` | Key kind is `U64`, `String`, `Bytes`, `Bool`, or `Any` |
| `HeuristicProtocolTableInfo` | `id`, `name`, `ui_name`, `description: Option`, `owning_protocol_id` | Immutable after build |
| `PostParserInfo` | `id`, `priority` (default `0`, lower first), `protocol_id`, `description: Option` | Sorted ascending by `(priority, id)` |
| `FrameInterfaceInfo` | `id`, `source_id`, `ui_name`, `description: Option`, `link_type: Option`, `properties` | `ui_name` validated by interface-name grammar; `properties` defensively copied into an immutable map |
| `FrameSourceInfo` | `id`, `source: Option`, `ui_name` (source UI name or decimal `id`), `description: Option`, `is_stoppable` | Atomic one-slot stop callback (`register_stop_callback`, `clear_stop_callback`, `stop`) |

## Registration errors and holder kinds

| Holder kind | Value | Noun in message |
|-------------|-------|-----------------|
| `Unknown` | `0` | `registration` |
| `Protocol` | `1` | `protocol` |
| `Field` | `2` | `field` |
| `FieldAliasGroup` | `3` | `field alias group` |

| Error variant | Fields | Message form |
|---------------|--------|--------------|
| Duplicate name (same kind) | `Name`, `HolderKind = Unknown` | `Duplicate name: '{Name}'` |
| Duplicate name (shared namespace) | `Name`, `HolderKind` | `Duplicate name: '{Name}' is already registered as a {noun}.` |
| Invalid identifier name | `Name` | `Invalid name: '{Name}'. Names must be dot-separated C-style identifiers (e.g. "ip.src", "tcp.flags.syn").` |
| Invalid display name | `ui_name` | `Invalid UI name: '{ui_name}'. UI names must be non-empty, single-line text without control characters.` |
| Not found | `Message` | Caller-supplied detail naming missing ID or name |

## Parse error kinds and standard messages

Display returns `Message` when non-empty, else the `Kind` name.

| Kind | Value | Standard factory message |
|------|-------|--------------------------|
| `InsufficientData` | `0` | `"Insufficient data"` or `"Insufficient data: expected {expected} bytes, got {actual}"` |
| `InvalidData` | `1` | Caller detail (or empty → `"InvalidData"`) |
| `Custom` | `2` | Caller detail (or empty → `"Custom"`) |
| `InternalError` | `3` | Caller detail (no protocol name) |
| `FieldAppendFailed` | `4` | `"Field append failed: packet may be finalized or field tree full."` (no protocol name) |
| `FieldTypeMismatch` | `5` | `"Field type mismatch for '{fieldName}': expected {expected}, got {actual}"` (no protocol name) |
| `ProtocolTableMissing` | `6` | Caller detail (optional protocol name) |

## Build diagnostics

| Diagnostic | Severity | Fields | Message form |
|------------|----------|--------|--------------|
| `BuildCallbackWarning` (`Protocol` / `Field` / `ProtocolTable`) | `Warning` | `EntityKind`, `Name`, `CallbackCount` | `Unresolved deferred callback(s) ({CallbackCount}) for {EntityKind} '{Name}'.` |
| `BuildCallbackWarning` (`MissingFrameProtocol`) | `Warning` | `EntityKind = MissingFrameProtocol`, `Name = "frame"`, `CallbackCount = 0` | `Required protocol '{Name}' was not registered; link-layer parsing will be skipped.` |
| `BuildSettingWarning` | `Warning` | `Key`, `Reason` (`SettingLoadResult`), `Detail` | `{Key}: {Detail}` |
| `BuildStartupError` | `Error` | `protocol_id`, `protocol_name`, `protocol_ui_name`, `error` | `Protocol '{protocol_name}' failed during startup: {error}` |

`Display` on `BuildCallbackWarning` and `BuildStartupError` formats as `[{severity}] {message}`.

## Modes, buffer-bind, parse-precondition, and source/export error vocabularies

| Vocabulary | Values |
|------------|--------|
| `FieldTreeMode` | `Build = 0` (default; full tree), `Skip = 1` (no field storage; index/cache/observer hooks still run; only root readable) |
| `ScanMode` | `Full` (upfront scan/index; `EstimatedFrameCount` ready on open), `Lazy` (incremental scan; `EstimatedFrameCount` absent until EOF) |
| `ErrorToleranceMode` | `Tolerant` (default; skip recoverable items, count and report), `Strict` (stop on first recoverable error; already-read frames stay accessible) |
| `BufferBindFailure` | `None = 0`, `TableFull = 1` (255 additional buffers reached), `Sealed = 2` (packet buffer table frozen) |
| `ParseFailure` | `None = 0`, `InvalidFrame = 1`, `NotFinalized = 2`, `MaterializerActive = 3`, `RegistryMismatch = 4`, `StackMismatch = 5`, `InvalidFieldTree = 6`, `CacheStackMismatch = 7`, `IndexStackMismatch = 8`, `ParseIdGap = 9`, `InvalidPacketId = 10` |
| `FrameReadErrorKind` | `CorruptedBlock`, `DecompressionFailure`, `UnresolvedInterface`, `MalformedHeader`, `ChecksumMismatch`, `Other`, `TruncatedStream`, `SourceFileChanged` |
| `FrameReadError` | `frame_index: Option<u64>`, `file_offset: Option<u64>`, `kind`, `message` |
| `ExportErrorKind` | `UnsupportedType`, `MalformedData`, `SerializationError`, `CompressionFallback`, `IoError`, `Other`, `StackMismatch` |
| `ExportError` | `item_index: Option<u64>`, `kind`, `message` |
