<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Setting

**Purpose:** Hold, validate, format, and persist the typed configuration values and trust-boundary limits of an application across
restarts, profiles, and concurrent processes, writing only what a user changed.
**Consumers:** library and application developers who declare settings, groups, storage layouts, and profiles and read values in
code; operators and end users who write setting values as text or JSON and read warnings and refusals.
**Not for:** choosing which settings exist or who may change them, rendering a settings user interface, or enforcing limits
inside a parser loop (the [limits library](limit.md) does that through the live holder this library hands out).

Exact grammars, types, warning kinds, and file formats: [settings reference](../../docs/reference/settings.md). Terms:
[concepts](../../docs/concepts.md#settings). Bounds register: [limits register](../../docs/reference/limits.md#settings).

### Foundation, names, and values

- **REQ-SETTING-STANDALONE** — The system shall offer the settings as a library that depends on no other library of the product
    except the [limits library](limit.md), carries no application-specific folder names, file names, or application-specific
    vocabulary in user-facing messages and loader-limit texts, and exposes one uniform public surface across 64-bit, 32-bit, and
    WebAssembly targets.
  - **Done when:** A developer adds only the settings library to a new program, creates an in-memory settings manager and a
    persisting settings manager with a custom storage layout, registers a string setting and a limit, inspects loader-limit texts
    and change hints for absence of application-specific vocabulary, and runs the same public calls on native and WebAssembly
    targets without resolving any other library of the product.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-NAME-GRAMMAR** — The system shall accept a setting name only in the
    [setting name grammar](../../docs/reference/settings.md#name-grammars) (one or more dot-separated ASCII identifier segments
    starting with an ASCII letter or `_` and continuing with ASCII letters, digits, or `_`), a group name only as the empty name
    (the default group) or a lower-case setting name other than `default`, a user-interface name only as non-empty Unicode text
    free of control characters (`U+0000`–`U+001F` and `U+007F`–`U+009F`), and a description (when present) as arbitrary
    tooltip-safe Unicode prose of any length allowing line breaks (`\n`, `\r`), `%`, `&`, and punctuation while refusing all
    other Unicode control characters, running each check in linear time without heap allocation.
  - **Done when:** A developer validates `app.greeting`, `_a.B_2`, group `""`, group `net.tls`, UI name `Größe (MiB)`, and
    descriptions `""` and `"100% & flags\nLine 2"` and sees all accepted; `""`, `.a`, `a.`, `a..b`, `1a`, `a-b`, `ä`, group
    `default`, group `Net`, UI name `""`, UI name `"Line\n2"`, and descriptions `"bad\0desc"`, `"bad\tdesc"`, and `"bad\x1Bdesc"`
    are refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LAYOUT** — The system shall require an immutable storage layout for every persisting settings manager, profile
    operation, and path resolution, validating the application folder name, the reserved folder list (`application` always
    included first in lower case without duplicating an explicitly supplied entry, duplicates ignoring letter case and names
    outside the profile syntax refused), the lock file name (default `.settings.lock`), and the ownership-manifest file name
    (default `.settings-owned`) by the [storage layout rules](../../docs/reference/settings.md#storage-layout-rules), comparing
    layouts by exact names and reserved-folder order, and refusing any layout that breaks a rule.
  - **Done when:** A developer creates a storage layout for `Alpha` with reserved folders `logs` and `cache` (omitting lock and
    manifest names) and reads back reserved folders `application`, `logs`, `cache`, lock `.settings.lock`, and manifest
    `.settings-owned`; layouts with `../x`, `CON`, duplicate `Logs`, a lock name without a leading dot or ending in `.json`, or
    lock and manifest names equal ignoring letter case are refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-STORAGE-NAMES** — The system shall map any name of 1 to 256 UTF-16 code units to a portable storage name by the
    [storage name mapping](../../docs/reference/settings.md#storage-name-mapping) — returning a name of at most 120 code units
    that is not an operating-system device name unchanged, and mapping longer names or device names (`CON`, `PRN`, `AUX`, `NUL`,
    `COM1`–`COM9`, `LPT1`–`LPT9` before the first dot, ignoring letter case) to `<prefix>~<16-hex-fnv1a>` with an atomic UTF-8
    sidecar `<storage>.name` (no byte-order mark, at most 1,024 bytes, accepted on read only when valid UTF-8 of at most 256 code
    units that maps back to the same storage name, refusing hash collisions with a different name while treating case-only
    differences as the same entry, and ignoring missing files and cleanup I/O or access errors on sidecar deletion) — and shall
    refuse empty names or names above 256 code units.
  - **Done when:** A developer maps `Default` and gets `Default` with no sidecar written, maps `CON.txt` and a 150-character name
    and reads both full names back from their `.name` sidecars, sees a 1,025-byte or hand-edited sidecar rejected on read, sees
    deleting a missing or already-removed sidecar complete cleanly, and sees a second distinct name that maps to the same storage
    name refused with a collision message.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-PROFILE-NAMES** — The system shall validate a profile name by the
    [profile name grammar](../../docs/reference/settings.md#name-grammars): 1 to 256 ASCII characters from letters, digits,
    space, `.`, `-`, and `_`, neither starting nor ending with a space or a dot, not an operating-system device name, and (when
    checked against a storage layout) not equal ignoring letter case to any reserved folder of the layout, reporting the exact
    refusal text of the reference.
  - **Done when:** A developer validates `Work Profile_1` against a storage layout reserving `logs` and sees it accepted; `""`, a
    257-character name, `a/b`, ` leading`, `trailing.`, `NUL`, `Application`, and `LOGS` are refused with the exact refusal text
    of the reference, while syntax-only validation accepts `application`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-VALUE-TYPES** — The system shall represent immutable setting values of the thirteen
    [setting types](../../docs/reference/settings.md#setting-types-and-activation-modes) (boolean, string, 64-bit float, unsigned
    64-bit integer, signed 64-bit integer, byte array, enum carrying name and 64-bit unsigned number, five homogeneous scalar
    arrays, and limit, with an unset setting value equal to boolean false), isolating byte and array payloads from caller
    mutation, extracting a payload only when the requested setting type matches, and comparing and hashing setting values by type
    and content with ordinal strings and IEEE 754 bit-pattern equality on 64-bit floats (`NaN` equals `NaN` with the same bits,
    `+0.0` differs from `-0.0`).
  - **Done when:** A developer constructs setting values of all thirteen setting types, mutates the source byte and integer arrays
    after construction and mutates the extracted arrays after reading without changing the stored setting value, observes two
    `NaN` 64-bit float values equal with equal hash and `+0.0` distinct from `-0.0`, and sees extracting a boolean true value as a
    string fail cleanly.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-VALUE-LABEL** — The system shall format any setting value into a culture-independent short display label by the
    [display label rules](../../docs/reference/settings.md#display-labels), both as owned text and into a caller-supplied
    character or UTF-8 byte buffer without heap allocation (failing with zero written when the buffer is too small), and shall
    report exact default-format character counts for every setting type except 64-bit float.
  - **Done when:** A developer formats boolean true, a 3-byte array, enum `("Fast", 2)`, a 4-item unsigned 64-bit integer array,
    signed 64-bit integer `-9223372036854775808`, and limit `off` into a caller UTF-8 buffer in a loop with zero heap allocations
    and reads `True`, `[3 bytes]`, `Fast (2)`, `[4 u64]`, `-9223372036854775808`, and `off`, and sees a 3-byte buffer for `True`
    fail with zero bytes written.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-ENUM-METADATA** — The system shall hold the allowed entries of an enum setting as an immutable, thread-safe
    sequence of name and 64-bit unsigned number pairs in registration order with case-insensitive ordinal name lookup and 64-bit
    unsigned numeric lookup, refusing duplicate numbers, duplicate names ignoring letter case, or unnamed entries when built.
  - **Done when:** A developer builds enum metadata from `("Auto", 0)` and `("Fast", 1)`, looks up `"fast"` and `1` concurrently
    from eight threads and reads `("Fast", 1)` in both lookups while the allowed list keeps registration order, and sees duplicate
    number `1` or duplicate name `"FAST"` refused at construction.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-ACTIVATION** — The system shall record an activation mode (immediate by default, session reset, or restart) on
    each declared setting as readable metadata for the application while still updating the setting's current value immediately
    when changes are applied in the settings manager.
  - **Done when:** A developer declares one setting with the default activation mode and one with restart activation, reads
    immediate and restart respectively, applies pending values on both, and reads both updated current values immediately.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-ORPHANS** — The system shall retain stored JSON values whose setting names are not registered in the current run
    as orphaned settings carrying their group name (`""` for the default group), setting name, and isolated JSON value, writing
    them back unchanged on save and applying them when the matching setting is later registered.
  - **Done when:** A developer loads a group file holding `"plugin.port": 9000` before registering `plugin.port`, observes one
    orphaned setting `("plugin", "plugin.port", 9000)` whose JSON payload cannot mutate the settings manager, saves without losing
    it, and registers `plugin.port` to receive `9000`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-FAILURE-MODEL** — The system shall report registration, name, type-mismatch, validation, and persistence failures
    with structured facts — the offending setting or group name (distinguishing group from setting duplicates), the rejected
    machine name, UI name, or description text, the expected and actual setting types on type mismatch, the violated constraint
    on validation failure, and the cause kind (no storage path, invalid path, access denied, I/O failure, JSON failure, or
    folder-lock timeout with the limit hit sentence) on persistence failure — without exposing secret values.
  - **Done when:** A developer triggers a duplicate group registration, a duplicate setting registration, an invalid UI name
    `"a\tb"`, an invalid description `"a\0b"`, a type mismatch (expected boolean, got string), and a save on an in-memory
    settings manager, and reads the offending name, UI name, description, expected and actual setting types, and no-storage-path
    cause respectively.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Loader limits, validation, and codecs

- **REQ-SETTING-LIMIT-FILE-SIZE** — The system shall skip or refuse any settings file, ownership manifest, referenced
    configuration file, or configuration stream whose byte length exceeds the settings file-size limit (key
    `settings.maxFileSize`, unit bytes, default `64 MiB`, hard range `1 KiB` to `1 TiB` or `off`, secure by default against
    memory exhaustion from parsing a hostile or runaway JSON document; developers, operators, and end users may change it),
    checking both reported file length and actual bytes read and reporting the key, the safe file or stream label, and the limit
    with its change hint.
  - **Done when:** An operator loads a folder or referenced configuration file of `65 MiB` at the default limit and reads a
    refusal or file-too-large load warning naming `settings.maxFileSize` and `64 MiB` while the application continues; after
    raising `settings.maxFileSize` to `128 MiB` or `off`, the `65 MiB` file loads.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LIMIT-JSON-DEPTH** — The system shall skip or refuse any settings file, referenced configuration file, or
    configuration stream whose JSON array or object nesting exceeds the settings JSON-depth limit (key `settings.maxJsonDepth`,
    unit count, default `64`, hard range `4` to `1,024` or `off`, secure by default against stack and parse-time exhaustion on
    deeply nested JSON; developers, operators, and end users may change it), reporting the key and the limit on file hits.
  - **Done when:** An operator loads a settings or referenced configuration file nested `65` levels deep at the default limit and
    reads a JSON-too-deep load warning or refusal naming `settings.maxJsonDepth` and `64`; after raising `settings.maxJsonDepth`
    to `128` or `off`, the `65`-level file loads.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LIMIT-LOCK-WAIT** — The system shall fail closed without modifying the folder when acquiring a settings or
    profile folder lock exceeds the folder-lock wait limit (key `settings.folderLockTimeout`, unit duration, default `2 s`, hard
    range `100 ms` to `1 h` or `off`, secure by default against indefinite hangs when another process holds the lock; developers,
    operators, and end users may change it), reporting the folder, the key, and the limit in the hit sentence.
  - **Done when:** A second writer saves to a folder whose lock is held by another process with `settings.folderLockTimeout` set
    to `100 ms` and receives a persistence failure naming the folder, `settings.folderLockTimeout`, and `100 ms` with the folder
    unchanged; once the holder releases the lock within a `2 s` limit, the save succeeds.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LIMIT-GROUP-FILES** — The system shall stop reading further group files in a settings folder once the count of
    group files exceeds the group-file count limit (key `settings.maxGroupFiles`, unit count, default `1,024`, hard range `1` to
    `1,000,000` or `off`, secure by default against combined memory exhaustion from many group files and orphans; developers,
    operators, and end users may change it), reporting a too-many-group-files load warning with the key and the limit while
    keeping the already loaded groups.
  - **Done when:** An operator loads a folder of `5` group files with `settings.maxGroupFiles` set to `4` and reads `4` loaded
    groups plus one too-many-group-files warning naming `settings.maxGroupFiles` and `4`; raising the limit to `5` or `off` loads
    all `5` files.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LIMIT-TEXT-LENGTH** — The system shall refuse to parse any setting value text whose character length exceeds the
    value-text length limit (key `settings.maxTextLength`, unit count, default `1,048,576`, hard range `1` to `1,073,741,824` or
    `off`, secure by default against proportional memory allocation on oversized command-line, client, or editor strings;
    developers, operators, and end users may change it) before parsing or allocating for the payload, reporting a text-too-long
    validation problem with the measured length, the key, and the limit.
  - **Done when:** A developer parses a `1,001`-character string-array text with `settings.maxTextLength` set to `1,000` and
    receives a text-too-long problem naming `1001`, `settings.maxTextLength`, and `1000`; raising the limit to `2,000` or `off`
    parses the array.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LIMIT-CATALOG** — The system shall publish the five loader limit declarations in group `settings` with the
    [loader limit texts](../../docs/reference/settings.md#loader-limits) as one duplicate-free catalog and provide an immutable
    starting-values bundle initialized to their defaults that validates every member against its declaration's hard range
    (refusing `0` and out-of-range counts while accepting `off`).
  - **Done when:** A developer checks the loader limit catalog for duplicate keys and sees zero problems, inspects the default
    starting loader-limits bundle to read `64 MiB`, `64`, `2 s`, `1,024`, and `1,048,576`, and sees validating a bundle with an
    unset (`0`) member refused naming the limit key and range.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-VALIDATE** — The system shall validate any candidate setting value through one shared rule set across programmatic
    edits, text parsing, and JSON reading — checking setting type (wrong-type problem), float finiteness before bounds (not-finite
    problem for `NaN` and `±Infinity`), inclusive numeric bounds (below-minimum and above-maximum problems with `allowed {min} – {max}`,
    substituting the finite type bounds when a bound is omitted), allowed enum numbers (unknown-enum problem with `allowed: {names}`
    in registration order), and limit rules (read-only problem with `the limit is read-only` before range when a read-only limit
    differs from its default, wrong-type problem when `off` is disallowed, else below-minimum or above-maximum), prefixing array
    element failures with 1-based `element {i}: ` and formatting a validation problem as `{setting}: {message}`.
  - **Done when:** A developer validates `NaN` on a 64-bit float setting, `70000` against unsigned integer range `1..65535`,
    `[10, -5]` against signed integer array minimum `0`, an unknown enum number, and a non-default value on a read-only limit,
    and receives not-finite, above-maximum (`allowed 1 – 65535`), below-minimum
    (`element 2: allowed 0 – 9223372036854775807`), unknown-enum, and read-only (`the limit is read-only`) validation problems.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-QUOTE-SAFE** — The system shall sanitize untrusted input echoed in setting refusal and warning messages to at
    most `32` Unicode scalar values (and parser exception details to at most `200` Unicode scalar values) without splitting a
    scalar value, replacing control characters (`U+0000`–`U+001F`, `U+007F`–`U+009F`), line and paragraph separators (`U+2028`,
    `U+2029`), and bidirectional overrides and isolates (`U+202A`–`U+202E`, `U+2066`–`U+2069`) with `U+FFFD` and appending `…`
    when shortened.
  - **Done when:** A developer parses a `40`-character invalid integer text containing `\n`, `\u202E`, and a 4-byte emoji at
    character `32`, and reads a refusal whose quoted snippet holds `32` intact characters with `\n` and `\u202E` replaced by
    `U+FFFD` followed by `…`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-TEXT-CODEC** — The system shall parse and format setting values in the culture-independent
    [text form](../../docs/reference/settings.md#text-form) for all thirteen setting types — never throwing on malformed input,
    classifying integer overflow by sign as below-minimum or above-maximum via linear digit scan without big-integer allocation,
    accepting hex bytes with optional `0x` prefix, matching enum names (exact, trimmed, or allowed number), accepting both
    comma-separated lists and JSON arrays (depth capped at `64`) for array types, and round-tripping every formatted valid value
    back to an equal setting value.
  - **Done when:** A developer formats and re-parses valid values of all thirteen setting types (including `["a,b","c"]`, `0x0A1B`
    → `0A1B`, `true`, `256 MiB`, and canonical enum names) to equal setting values under a comma-decimal locale, and sees
    `99999999999999999999999` on a signed 64-bit integer reported as above-maximum and `[1, bad]` reported at `element 2`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-JSON-CODEC** — The system shall read and write setting values in the
    [JSON form](../../docs/reference/settings.md#json-form) for all thirteen setting types — writing byte arrays as base64, enums
    as `{"name", "value"}`, and limits as base-unit integer or `"off"` (refusing non-finite 64-bit floats as a broken invariant
    before writing), while on read accepting integer strings for 64-bit integers and enum numbers, unit strings for limits,
    canonicalizing persisted enum names by authoritative numeric value with an enum-name-mismatch load warning when the stored
    name differs ignoring letter case, accepting bare enum names or numbers on direct JSON reads, distinguishing structural type
    mismatch from content deserialization errors (such as invalid base64 or bad limit unit text), and never throwing on arbitrary
    JSON values.
  - **Done when:** A developer round-trips all thirteen setting types through JSON, reads `"42"` as unsigned 64-bit `42`,
    `"256 MiB"` as a limit value, `{"name": "OldName", "value": 1}` as the canonical enum name with an enum-name-mismatch warning,
    `"not-base64!"` on a byte array as a decoding refusal rather than a structural mismatch, and JSON `null` without throwing.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-EXTERNAL-JSON** — The system shall load typed external JSON configuration from a caller-owned stream (without
    closing it) or from a file path confined under a mandatory base directory — rejecting empty paths, missing base directories,
    invalid path syntax, and normalized paths outside the base directory (including `..` segments, rooted paths elsewhere, and
    sibling-prefix directories, case-insensitively on Windows and case-sensitively elsewhere) before touching the filesystem,
    enforcing `settings.maxFileSize` (on both reported size and read stream bytes) and `settings.maxJsonDepth` (secure by default
    when limits are omitted), rejecting JSON `null` roots, and naming only the safe file name label rather than the full resolved
    path in error messages and external-config-unavailable load warnings.
  - **Done when:** A developer loads a valid JSON configuration from both a stream (verifying the stream stays open) and a
    relative path inside a temporary base directory, and sees `../outside.json`, `<base>-sibling/cfg.json`, a missing base
    directory, a JSON `null` document, and a stream exceeding `settings.maxFileSize` refused with messages that never reveal the
    host directory path.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Model, views, warnings, and registration

- **REQ-SETTING-DECLARE** — The system shall let a developer declare settings for all thirteen setting types — checking machine
    name, group name, UI name, and optional description at creation, requiring finite bounds and defaults with minimum `<=`
    default `<=` maximum on numeric scalars and per-element on numeric arrays, requiring at least one allowed enum entry and an
    allowed default number on enum settings, deriving key, title, description, group, and default from a limit declaration on
    limit settings (refusing the reserved group `default`) and the limit's local name in group `""` on local limit options,
    starting clean with current and pending values equal to default, binding each setting instance to at most one settings
    manager for its life, and registering groups and settings through a short-lived scoped registrar that exposes only
    registration (with typed shortcuts using immediate activation) without exposing bulk mutations, persistence, or a storable
    settings-manager handle.
  - **Done when:** A developer creates scalar, bounded-array, enum, limit, and local-limit-option settings and registers groups
    and settings through a scoped registrar (observing immediate activation on typed shortcuts and no bulk-apply, reset, or
    persistence operations on the registrar), sees reversed bounds (`10` to `5`), `NaN` defaults, empty enum metadata, a limit
    in group `default`, a description containing `"\0"`, and registering one setting instance into a second settings manager all
    refused, and reads `{name} ({type}: {value})` from a clean setting's display summary.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-PENDING-APPLY** — The system shall maintain each setting's current and pending values in one atomic snapshot so
    that concurrent readers inspect current value, pending value, and dirty flag lock-free without tearing, staging validated
    edits into the pending value (raising the pending-change notification outside locks only when the pending state changed),
    promoting the pending value to the current value on apply, discarding pending edits on reset, restoring both current and
    pending values to default on reset-to-default (raising the pending-change notification only when the pending state changed),
    and refusing mutations on settings whose owning settings manager is currently executing a folder load.
  - **Done when:** Eight reader threads read current value, pending value, and dirty state while a writer stages a pending value,
    applies it, stages another, resets it, and resets to default; readers never observe torn pairs, the pending-change
    notification fires outside locks only on actual pending changes, invalid pending values leave the pending value untouched, and
    mutating during a folder load is refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LIVE-HOLDER** — The system shall give each limit setting its own live limit holder whose read-only handle never
    changes identity, is isolated per settings manager even when two managers register the same limit declaration, and updates
    atomically whenever the setting's current value changes (apply, persistence load, reset-to-default, or inherited option
    seeding) while remaining unaffected by unapplied pending edits or pending resets.
  - **Done when:** Two settings managers register the same limit declaration, a reader holds the live limit handle from each,
    staging a pending value leaves both ceilings at the default, applying on manager 1 updates only manager 1's ceiling while
    keeping the same handle identity, and resetting to default restores the default ceiling.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-INHERITED-OVERRIDE** — The system shall distinguish an untouched default from an explicitly applied or loaded
    value on inherited limits, local limit options, and signed 64-bit aliases — persisting an explicit value even when equal to
    the default, reporting explicit presence and active limit override until reset-to-default or unset clears it, letting
    profile-value inheritance seed a local limit option without marking it explicit so a later inline default still overrides it,
    and converting preloaded unsigned 64-bit counts up to `2^63 - 1` into base-unit limit values when registering a migrated
    unsigned limit.
  - **Done when:** A developer registers an inherited limit (default `64 MiB`), applies `64 MiB` explicitly, observes explicit
    presence true, limit override `64 MiB`, and `64 MiB` written on save until reset-to-default clears it; seeds a local limit
    option from a profile value `128 MiB` (explicit presence false) and overrides it back to `64 MiB` (explicit presence true);
    and preloads unsigned 64-bit `4096` before registering a migrated unsigned limit to read limit `4096`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-GROUPS** — The system shall organize settings into named setting groups (plus the default group `""` with UI name
    `General`), validating group name, UI name, and optional description at creation and publishing each group's settings list as
    an immutable copy-on-write snapshot in registration order so concurrent readers inspect setting count and group members
    lock-free without seeing partial registrations.
  - **Done when:** A developer creates the default group and a custom group `net`, registers settings while reader threads
    concurrently inspect the group's count and settings snapshot, and sees registration order preserved, the default-group flag
    true only for `""`, and previously taken group snapshots unchanged by later registrations.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-READONLY-SURFACE** — The system shall provide a read-only view over a settings manager, its setting groups, and
    its settings — exposing counts, storage path, active loader limits, group and setting snapshots, live limit handles,
    explicit-value status, active limit overrides, and typed value lookups (which return absent when the key is unregistered or
    has another setting type) while offering no capability to register, stage, apply, reset, or save.
  - **Done when:** A consumer holding only the read-only manager view reads scalar, array, enum, and limit settings, receives
    absent when querying string setting `app.greeting` as a boolean or querying an unknown key, and reads live limit handles and
    group snapshots without mutating access.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LOAD-WARNINGS** — The system shall report non-fatal persistence issues through structured load warnings carrying
    one of the twelve [load warning kinds](../../docs/reference/settings.md#load-warnings-and-registration-results), the group
    name, the setting name (`""` for group-wide issues), and an actionable message (formatted as
    `[{Kind}] Group '{GroupName}': {Message}` or `[{Kind}] Setting '{SettingName}' (group '{GroupName}'): {Message}`), and shall
    return a registration result from every setting registration whose load outcome and default indicator distinguish no persisted
    value (default indicator true) from a persisted value that was refused and fell back to the default (default indicator false,
    loaded indicator false, load warning populated).
  - **Done when:** A developer registers a setting through a scoped registrar when no stored value exists (default indicator true,
    loaded indicator false), when a valid stored value exists (loaded indicator true, default indicator false), and when an
    out-of-range stored value exists (out-of-range outcome, default indicator false, value equals default, load warning populated),
    and checks both group-level and setting-level load warning text forms.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Manager, persistence, and concurrency

- **REQ-SETTING-MANAGER** — The system shall provide an in-memory settings manager (without storage path or storage layout,
    refusing folder loads, saves, merges, and unsets with the no-storage-path persistence failure) and a persisting settings
    manager (requiring a storage layout and validated starting loader limits at creation without touching the filesystem until I/O),
    registering groups explicitly or implicitly on setting registration (`General` for `""`, the group name otherwise) and
    registering settings by exact case-sensitive name (refusing invalid names, duplicate names, or a setting bound to another
    settings manager before mutating groups or preloads), exposing case-sensitive setting and group lookups, registration-ordered
    group and setting snapshots, counts, dirty-setting presence, active loader-limit snapshots, and effective group JSON depth
    (`1,000,000` when `settings.maxJsonDepth` is `off`), and refusing operations after idempotent disposal.
  - **Done when:** A developer creates an in-memory settings manager (seeing save refused with no-storage-path) and a persisting
    settings manager on a non-existent folder path (created cleanly without touching disk), registers groups and settings, queries
    counts, snapshots, dirty state, and effective depth (`64`, or `1,000,000` when `off`), sees a duplicate setting refused
    without creating its implicit group, and sees operations refused after disposal.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-PRELOAD** — The system shall let a developer preload a typed setting value for any valid setting name before that
    setting is registered (overwriting any earlier preloaded value for the same name and leaving already registered settings
    untouched), consuming the preloaded value upon registration with precedence over orphaned JSON values on disk, applying valid
    preloads to both current and pending values (success outcome) even while a folder load is running, and keeping the setting's
    default while reporting type-mismatch or out-of-range in the registration result when the preloaded value is incompatible.
  - **Done when:** A developer loads `app.json` holding `{"app.port": 8080}`, preloads `9000` for `app.port` and `"bad"` for
    integer `app.workers` (default `4`), registers both settings, and reads `9000` (success outcome) on `app.port` and `4`
    (type-mismatch outcome, preloaded value consumed) on `app.workers`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-OWN-LIMITS** — The system shall let a developer opt in once per settings manager to register the five loader
    limits of group `settings` (`settings.json`) as settings of that manager (using optional validated setting defaults or the
    manager's starting loader limits for reset and sparse save, and refusing if any of the five keys is already registered),
    adopting the manager's live limit holders so applying, loading, or resetting any of the five settings updates the enforced
    loader bound at once, returning load warnings for any refused orphaned values already loaded for those keys, and reading
    `settings.json` before every other group file on subsequent folder loads so stored loader limits bound the rest of the same
    load.
  - **Done when:** A developer creates a settings manager, opts in to own limits, writes `{"settings.maxFileSize": 2048}` into
    `settings.json` and a `3,000`-byte `app.json` into the same folder, runs a folder load, and sees `settings.json` applied first
    so `app.json` is skipped with a file-too-large warning naming `2 KiB`, whereas a manager that did not opt in lists zero
    `settings.*` entries.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-BULK-OPS** — The system shall apply all dirty settings in registration order or a named subset in first-mention
    order (deduplicating repeated names and verifying every named setting is registered before applying any, so an unknown name
    leaves all pending values untouched), returning the changed setting names and raising the applied-settings notification once
    outside all locks only when at least one current value changed, and shall reset all or named pending values to current values
    or reset all registered settings (current and pending) to their defaults (refusing before any change while a folder load is
    active, raising pending-changed outside all locks only for settings whose pending state changed, and never raising
    applied-settings).
  - **Done when:** A developer stages pending edits on `b` and `a`, sees applying `["a", "missing"]` fail while leaving both
    dirty, applies `["a", "a", "b"]` to receive `["a", "b"]` and one applied-settings notification outside locks, stages `b` again,
    resets all to defaults, and observes both current values back at defaults with pending-changed raised only for `b` and zero
    applied-settings notifications.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-SUGGEST-NAMES** — The system shall return up to a requested positive count (at least `1`) of registered setting
    names matching a query by the [similarity ranking](../../docs/reference/settings.md#similarity-ranking) — ranking outside the
    registry lock, placing each matching name once in its best tier (`0` case-insensitive prefix, `1` case-insensitive Levenshtein
    distance at most `max(2, query length / 4)` nearest first, `2` non-empty last dot-segment substring ignoring case), and
    breaking ties by ordinal name.
  - **Done when:** On a settings manager with `tcp.port`, `tcp.keepalive`, `udp.port`, and `http.proxy_port`, a developer queries
    `"tcp.p"` (getting `tcp.port` at tier 0), `"tcp.prot"` (getting `tcp.port` at tier 1 distance 2), and `"x.port"` with cap `2`
    (getting `http.proxy_port` and `tcp.port` in ordinal order before `udp.port`), and sees cap `0` refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-LOAD** — The system shall load `*.json` group files from the configured storage folder (returning empty warnings
    when the folder does not exist, mapping `default.json` to `""`, opening files with shared read and delete access, and decoding
    JSON outside the registry lock), isolating per-file and per-key content faults as
    [load warnings](../../docs/reference/settings.md#load-warnings-and-registration-results) without aborting startup (silently
    skipping files deleted mid-scan, warning on invalid group names, oversized files, over-deep JSON, non-object roots, invalid
    syntax, duplicate JSON keys, wrong-group keys kept as orphans of that file, and bad setting values while applying valid
    sibling keys to both current and pending values — discarding any pending edit without raising pending-change or
    applied-settings notifications — and ignoring explicit JSON `null` on registered settings), failing only on non-disappearance
    I/O or access errors or overlapping loads, adopting values for settings registered concurrently during conversion, and
    recording every `(group, name)` read within limits until the next load.
  - **Done when:** A developer loads a folder containing `default.json` (`{"root_key": "ok", "null_key": null}`), `app.json` with
    one valid key (which had an unapplied pending edit), one out-of-range key, and one key belonging to group `net`, plus
    `BadName.json` and a broken `corrupt.json`; `root_key` and the valid `app` key update both current and pending values (clearing
    dirty with zero change notifications), `null_key` stays at its default without warning while both keys report as loaded in
    `""`, the wrong-group key stays an orphan of `app.json`, warnings report every fault, and overlapping loads are refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-SAVE** — The system shall save the settings manager's state under the cross-process
    [folder lock](../../docs/reference/settings.md#folder-storage-manifest-temporary-files-and-lock) within
    `settings.folderLockTimeout` (refusing before any write when a folder load is active) — omitting ordinary defaults, writing
    explicit inherited overrides and unregistered orphans (while skipping stale refused orphans whose setting is now registered in
    that group), preflight-reading every target and stale file and failing closed before any write if any such file is unreadable,
    invalid, oversized, too deep, or belonged to an unread group of an incomplete load, writing each non-empty group as indented
    UTF-8 JSON without BOM to `<target>.<32-lower-hex>.tmp` and replacing the target atomically, deleting stale `*.json` files
    only when listed as plain `*.json` file names in the ownership manifest and known to and covered by this manager, updating the
    ownership manifest atomically while keeping other managers' entries, and deleting leftover `<stem>.json.<32-lower-hex>.tmp`
    files while leaving foreign `.json` and `.tmp` files untouched.
  - **Done when:** A developer saves non-default values in group `app`, resets them to default and saves again (seeing `app.json`
    removed while foreign `notes.json` and `notes.json.tmp` survive and a leftover `app.json.0123456789abcdef0123456789abcdef.tmp`
    is cleaned up), sees full save refused without writing while a folder load is active, and sees save fail closed without
    overwriting `app.json` when `app.json` on disk was hand-broken or skipped by `settings.maxGroupFiles`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-MERGE-SAVE** — The system shall merge a named set of registered settings and orphans into the storage folder
    (synchronously or with a non-blocking cancellable folder-lock wait) — snapshotting edits in first-mention order and verifying
    every name is registered or orphaned before touching disk, returning without creating the folder, lock file, or manifest when
    every edit removes an unstored key, acquiring the folder lock within `settings.folderLockTimeout` (retrying with `1 ms` to
    `64 ms` exponential backoff on lock contention only), failing closed without modifying an affected group file if the existing
    ownership manifest or that group file is unreadable, oversized, too deep, non-object, syntactically invalid, or repeats a
    property name, reading each affected `<group>.json` under the lock and updating only the named keys (preserving keys written by
    other processes, keeping JSON `null` orphans, removing non-explicit defaults, and deleting group files that become empty), and
    recording written and deleted files in the ownership manifest even if a later group fails.
  - **Done when:** Two settings managers open the same folder and each merges a different key in `app.json` so both keys survive;
    merging a defaulted key removes that key and deletes `app.json` when it was the last key; merging an unstored default on a
    missing folder creates nothing; merging into a damaged or over-deep `app.json` fails closed leaving it unchanged; and canceling
    a waiting asynchronous merge before lock acquisition writes nothing.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-ORPHAN-EDIT** — The system shall return orphaned settings as isolated JSON clones sorted ordinally by group name
    then setting name (preserving explicit JSON `null` payloads) and let a caller replace the JSON value of an existing
    unregistered orphan when the new JSON is defined and nests within `settings.maxJsonDepth - 1`, reporting no change without
    mutation for registered names, unknown names, undefined JSON, or deeper nesting.
  - **Done when:** A developer loads orphans in groups `"z"` and `""` (including a `null` payload), reads them back in ordinal
    `("", …)` then `("z", …)` order, updates an existing orphan with a valid JSON object, and sees updates refused for a
    registered setting, an unknown key, undefined JSON, or a JSON array nested to `settings.maxJsonDepth`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-UNSET** — The system shall remove a named setting or orphan from its group file on disk first under the folder
    lock (reporting that nothing existed without touching disk when the name is neither registered nor orphaned, and refusing
    before any write when no storage path is configured or a folder load is active) and then bring memory in line by dropping the
    orphan or resetting the registered setting to its default, raising applied-settings when a stored override existed followed by
    pending-changed when the pending value changed.
  - **Done when:** A developer unsets an applied setting in `app.json` (seeing `app.json` deleted on disk, the setting restored to
    default, and applied-settings raised), unsets an orphan (seeing it removed from disk and memory), and unsets `"unknown.key"`
    on a missing folder (observing a not-found result with no folder created).
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-CONCURRENCY** — The system shall exhibit race-free and deadlock-free concurrent setting registration, lookup,
    value reads, pending staging, bulk apply and reset, similarity search, and folder load and save across threads on a shared
    settings manager, executing zero file I/O, JSON parsing or serialization, edit-distance scans, or change-notification
    callbacks while holding the registry lock.
  - **Done when:** Eight threads concurrently register late settings, read values and group snapshots, stage and apply changes,
    run similarity searches, and call back into the settings manager from applied-settings and pending-changed handlers while a
    persistence thread loads and merges in a temporary folder over 200 iterations without deadlocks, data races, or torn snapshots.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

### Path resolution, referenced configuration, and profiles

- **REQ-SETTING-FACTORY-PATH** — The system shall resolve a settings storage path from a storage layout, an optional explicit base
    folder (used verbatim without forcing an absolute path when given, or the platform application-data folder plus the
    application folder name when omitted), and an optional profile name (returning the base folder directly when absent or empty,
    or checking the profile name against syntax-only rules — allowing layout-reserved folder names such as `application` while
    refusing path separators, traversal segments, device names, leading or trailing spaces or dots, and overlong names — and
    appending its mapped storage name), and shall create a persisting settings manager with that path, the storage layout, and
    validated starting or default loader limits.
  - **Done when:** A developer resolves paths with an explicit relative base `"cfg"` and no profile (`"cfg"`), with profile
    `"application"` (`"cfg/application"`), with a `130`-character profile name (`"cfg/<100-lower>~<16-lower-hex>"`), and with
    omitted base (under the platform application-data folder), creates a settings manager from the resolved path, and sees
    `"../escape"` and device name `"CON"` refused.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-REFERENCED-CONFIG** — The system shall load a typed external JSON configuration file referenced by a named string
    setting on any read-only or mutable settings manager view — returning absent with **no** load warning when the setting is
    unregistered, not a string, empty, or whitespace-only, resolving relative paths under the manager's storage path (or the
    application base directory for an in-memory manager, reporting an external-config-unavailable warning when neither is
    available), enforcing the manager's live `settings.maxFileSize` and `settings.maxJsonDepth`, and reporting any path, I/O,
    size, depth, null-root, or parse failure as an external-config-unavailable load warning attributed to that setting name and
    the group prefix before its last dot (or the full setting name when no dot appears after character 0) without throwing.
  - **Done when:** A component calls referenced-configuration loading on `"reader.config_file"`: when set to `""` or `"   "` it
    receives absent and zero warnings; when set to `"sub/cfg.json"` inside the storage folder it receives the deserialized
    configuration; and when set to `"../outside.json"` or a missing file it receives absent and an external-config-unavailable
    warning with group `"reader"` and setting `"reader.config_file"`.
  - **State:** active · **Met:** ⬜
  - **Proof:** test

- **REQ-SETTING-PROFILES** — The system shall manage named profile folders under a settings base folder (with default profile name
    `"default"` and case-insensitive profile identity) by reading the directory on every call without caching and serializing all
    mutations under `.profiles.lock` in the settings base folder within the default `settings.folderLockTimeout` — listing valid
    non-hidden, non-reserved profile names (requiring a valid `.name` sidecar for mapped folders) sorted case-insensitively with
    ordinal tie-break, checking case-insensitive existence (reporting absent for invalid or missing names), creating empty or
    recursively copied profiles (copying every file except the layout's lock file inside a hidden `.work-<32-lower-hex>` folder
    and writing any `.name` sidecar without overwriting case-only differences before moving the folder into place), renaming
    profiles including case-only renames (updating the `.name` sidecar and moving changed storage names through
    `.work-<32-lower-hex>` with rollback on I/O failure), refusing to delete the last remaining profile even under concurrent
    deletes (by moving the folder to `.work-<32-lower-hex>` before recounting listable profiles and restoring it if none remain or
    if recursive deletion fails), and reporting the exact
    [profile error strings](../../docs/reference/settings.md#path-resolution-referenced-configuration-and-profiles).
  - **Done when:** In a temporary base folder, a developer lists `0` profiles before creation, creates `"default"` and copies it
    to `"Work"` (while `"default"` holds `.settings.lock` open, seeing `.settings.lock` skipped in `"Work"`), performs a case-only
    rename `"Work"` → `"work"`, deletes `"default"`, and sees deleting `"work"` refused as the last profile with `"work"` still
    listed and intact.
  - **State:** active · **Met:** ⬜
  - **Proof:** test
