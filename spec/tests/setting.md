<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Setting — test cards

Requirements: [setting](../requirements/setting.md). Reference: [settings](../../docs/reference/settings.md). Order: the
requirements; under one requirement happy, error, boundary, collection, absence, concurrency, trust-boundary. Scenario cards
close the file. Every card runs in isolation (its own in-memory manager or per-test temporary folder) so the suite executes in
parallel.

### TEST-SETTING-STANDALONE

- **Proves:** REQ-SETTING-STANDALONE
- **Class:** happy
- **Layer:** integration
- **Content:** A consumer program depends only on the settings and limits libraries, creates both an in-memory settings manager and a persisting settings manager in its own temporary folder with a custom storage layout, registers a string setting and `limit-entry-size`, applies and saves a change, inspects all five loader-limit texts and change hints for absence of application-specific CLI, protocol, or plugin vocabulary, and compiles and runs the same public calls on native and WebAssembly targets without resolving any other product library. Catches an unintended product dependency, hard-coded application file names, leaked application vocabulary, or target-gated public signatures.
- **State:** active · **Status:** ⬜

### TEST-SETTING-NAME-GRAMMAR

- **Proves:** REQ-SETTING-NAME-GRAMMAR
- **Class:** happy
- **Layer:** unit
- **Content:** The setting names `a`, `_`, `app.greeting`, `_a1.B_2.c3`, the group names `""`, `app`, `net.tls_1`, the UI names `Greeting`, `Größe (MiB)`, and `日本語`, and the descriptions `""`, `"100% & flags\nLine 2"`, and `"Übersicht\r\nDetail"` are checked against their respective name and description predicates. Every one is accepted with zero heap allocations across 10,000 checks. Catches an overly strict ASCII check on UI names or descriptions, rejection of line breaks or `%`/`&` in descriptions, rejection of underscores or digits after segment starts, or per-check allocation.
- **State:** active · **Status:** ⬜

### TEST-SETTING-NAME-REFUSED

- **Proves:** REQ-SETTING-NAME-GRAMMAR
- **Class:** error
- **Layer:** unit
- **Content:** The setting names `""`, `.a`, `a.`, `a..b`, `1a`, `a.1b`, `a-b`, `a b`, `ä`, the group names `default`, `Default`, `App`, `net.Tls`, `.net`, `net.`, the UI names `""`, `"Line\n2"`, `"Tab\there"`, `"\r"`, `"\0"`, and `"\u0085"`, and the descriptions `"bad\0desc"`, `"bad\tdesc"`, `"bad\x1Bdesc"`, and `"bad\u0085desc"` are checked. Every one is refused. Catches acceptance of leading/trailing/double dots, leading digits, reserved `default` or upper-case group names, or disallowed C0/C1 control characters in UI names or descriptions.
- **State:** active · **Status:** ⬜

### TEST-SETTING-NAME-EDGES

- **Proves:** REQ-SETTING-NAME-GRAMMAR
- **Class:** boundary
- **Layer:** unit
- **Content:** Single-character setting names `a`, `Z`, `_`, single-character group names `a`, `_` vs refused `A`, `0`, `.`, the group names `default_1` and `defaults` (accepted, unlike `default`), UI names holding `U+0020` (space, accepted) vs `U+001F` and `U+007F` (refused), and descriptions holding `"\n"`, `"\r"`, `U+0020`, and a 10,000-character tooltip paragraph (all accepted) vs `U+000B`, `U+000C`, `U+001F`, and `U+007F` (all refused) are checked. Each returns the exact expected accepted or refused outcome. Catches off-by-one ASCII control boundaries, artificial description length caps, or prefix matching on `default`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LAYOUT

- **Proves:** REQ-SETTING-LAYOUT
- **Class:** happy
- **Layer:** unit
- **Content:** Two storage layouts are created with application `Alpha`, reserved folders `logs` and `cache`, lock `.alpha.lock`, and manifest `.alpha-owned`, and a third with reserved folders `cache` and `logs`. The first two are equal with equal hash and expose reserved folders `["application", "logs", "cache"]`; the third is not equal because reserved-folder order differs. Catches missing `application` injection or order-insensitive equality.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LAYOUT-REFUSED

- **Proves:** REQ-SETTING-LAYOUT
- **Class:** error
- **Layer:** unit
- **Content:** Storage layouts are created with empty or whitespace application name, `../Alpha`, `Alpha/Sub`, `Alpha:1`, `CON`, `"Alpha\n"`, `Alpha.` (trailing dot), `Alpha ` (trailing space), reserved folder `bad/name`, duplicate reserved folders `["logs", "Logs"]`, duplicate `["Application", "application"]`, lock file `alpha.lock` (no leading dot), `.alpha.json` (ends in `.json`), `.alpha.JSON`, and lock `.same` with manifest `.SAME`. Every call is refused naming the offending argument and rule. Catches path traversal, `.json` collision with group files, or case-blind lock/manifest collision.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LAYOUT-EDGES

- **Proves:** REQ-SETTING-LAYOUT
- **Class:** boundary
- **Layer:** unit
- **Content:** Storage layouts with a 120-character application name and 120-character lock and manifest names (accepted) versus 121-character names (refused) are created. The 120-character layout succeeds and the 121-character layouts fail. Catches an off-by-one on the 120-character direct-name cap.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LAYOUT-RESERVED

- **Proves:** REQ-SETTING-LAYOUT
- **Class:** collection
- **Layer:** unit
- **Content:** Storage layouts are created with reserved-folder lists `[]`, `["logs"]`, and `["logs", "APPLICATION", "cache"]`. All three succeed and expose `["application"]`, `["application", "logs"]`, and `["application", "logs", "cache"]` respectively (with `application` always first in lower case and without duplicating it). Catches duplicate insertion, upper-case retention, or wrong placement when the caller explicitly passes `application` in another case or position.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LAYOUT-DEFAULTS

- **Proves:** REQ-SETTING-LAYOUT
- **Class:** absence
- **Layer:** unit
- **Content:** A storage layout is created for `Alpha` and `["logs"]` while omitting the lock and manifest file names. The lock file name is `.settings.lock` and the ownership-manifest file name is `.settings-owned`. Catches wrong default bookkeeping file names.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LAYOUT-ISOLATION

- **Proves:** REQ-SETTING-LAYOUT, REQ-SETTING-PROFILES, REQ-SETTING-SAVE
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** Against two distinct storage layouts (Alpha reserving `logs` with `.alpha.lock` and `.alpha-owned`; Beta reserving `plugins` with `.beta.lock` and `.beta-owned`) over fresh temporary folders, a manager with Alpha saves while a trash file named `.settings-owned` lists `stale.json`, profile copy under Alpha copies a source folder holding `.alpha.lock`, `.beta.lock`, and `demo.json`, and profile listing runs on a base folder containing a `plugins` subfolder under both Alpha and Beta. Under Alpha, `.settings-owned` and `stale.json` are left untouched, profile copy omits `.alpha.lock` while preserving `.beta.lock`, and `plugins` is listed as a profile under Alpha while hidden as reserved under Beta. Catches hard-coded default bookkeeping names or cross-layout reserved-folder leakage.
- **State:** active · **Status:** ⬜

### TEST-SETTING-STORAGE-DIRECT

- **Proves:** REQ-SETTING-STORAGE-NAMES
- **Class:** happy
- **Layer:** integration
- **Content:** In a fresh temporary folder, `Default` (7 chars), `CON.txt` (device stem), and a 150-character mixed-case name ending in spaces and dots before position 100 are mapped to storage names, written with sidecars, and read back; sidecar deletion is then called. `Default` stays `Default` (unmapped, no `.name` file written); `CON.txt` maps to `con.txt~<16-lower-hex>` (mapped) and its `.name` file reads back `CON.txt`; the 150-character name maps to `<trimmed-lower-100>~<16-lower-hex>` with identical hash for upper/lower variants and reads back verbatim; deleting the sidecar removes `<storage>.name` and is a no-op when called twice. Catches broken FNV-1a UTF-16 LE hashing, trailing dot/space retention on Windows, or BOM emission.
- **State:** active · **Status:** ⬜

### TEST-SETTING-STORAGE-COLLIDE

- **Proves:** REQ-SETTING-STORAGE-NAMES
- **Class:** error
- **Layer:** integration
- **Content:** Empty `""` and a 257-character name are passed to storage-name mapping, and two distinct names (`AlphaLong...` and `BetaLong...`) mapped onto the same `<prefix>~<16-hex>` storage name are written to the same temporary folder, while a case-only variant (`ALPHALONG...`) is also tested under create vs rename semantics. Empty and 257-character names are refused; the distinct name is refused with `The name '...' collides with the existing name '...'`; the case-only variant succeeds, leaving the original spelling on create and updating the spelling on rename. Catches silent folder sharing on hash collision or lost case-only renames.
- **State:** active · **Status:** ⬜

### TEST-SETTING-STORAGE-EDGES

- **Proves:** REQ-SETTING-STORAGE-NAMES
- **Class:** boundary
- **Layer:** integration
- **Content:** Names of length 1, 120, 121, and 256 ASCII characters, plus device boundaries `CON`, `NUL`, `COM1`, `COM9`, `LPT1`, `LPT9` (mapped) versus `COM0`, `COM10`, `LPT0`, `CONSOLE` (direct), and mapped-name detection inputs `~0123456789abcdef` (17 chars, mapped), `0123456789abcdef` (no tilde, direct), and `a~0123456789ABCDEF` (upper-case hex, direct) are tested. Every case returns the exact documented classification and storage name. Catches off-by-one at 120/121/256 or wrong device-name stem boundaries.
- **State:** active · **Status:** ⬜

### TEST-SETTING-STORAGE-ABSENT

- **Proves:** REQ-SETTING-STORAGE-NAMES
- **Class:** absence
- **Layer:** integration
- **Content:** Reading a name sidecar and deleting a name sidecar are called on an existing temporary folder that has no `.name` sidecar file. Reading returns absent with no name and deleting completes without failure. Catches unhandled missing-file errors when listing unmapped or partially cleaned folders.
- **State:** active · **Status:** ⬜

### TEST-SETTING-STORAGE-RACE

- **Proves:** REQ-SETTING-STORAGE-NAMES
- **Class:** concurrency
- **Layer:** integration
- **Content:** Eight threads concurrently write and read the sidecar of the same 150-character mapped name in a temporary folder 200 times. Every write and read succeeds without partial UTF-8 bytes or temporary-file collisions, and no `.tmp` file remains afterwards. Catches shared temporary file names or non-atomic sidecar replacement.
- **State:** active · **Status:** ⬜

### TEST-SETTING-STORAGE-TRUST

- **Proves:** REQ-SETTING-STORAGE-NAMES
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** Sidecar files in a temporary folder are crafted with 0 bytes, 1,024 valid bytes vs 1,025 bytes, invalid UTF-8 bytes `FF FE`, a valid 260-character UTF-8 string, and a valid name `Other` that maps to a different storage name. Sidecar reading returns absent for every crafted invalid sidecar without reading past 1,025 bytes. Catches unbounded sidecar reads, lossy UTF-8 decoding, or sidecar spoofing across folders.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILE-NAMES

- **Proves:** REQ-SETTING-PROFILE-NAMES
- **Class:** happy
- **Layer:** unit
- **Content:** `Default`, `Work Profile-1_2.0`, and `a` are validated against a storage layout reserving `logs`, and `application` is validated with syntax-only validation. All four succeed with no refusal text. Catches rejection of spaces, interior dots, dashes, or `application` in syntax-only mode.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILE-REFUSED

- **Proves:** REQ-SETTING-PROFILE-NAMES
- **Class:** error
- **Layer:** unit
- **Content:** Against a storage layout reserving `logs`, profile validation checks `""`, a 257-character name, `bad/name`, `bad\name`, `ä`, ` leading`, `trailing `, `.leading`, `trailing.`, `CON`, `lpt1.sub`, `Application`, and `LOGS`. They are refused with the exact strings `a profile name is needed`, `at most 256 characters`, `letters, digits, space, dot, dash, and underscore only`, `must not start or end with a space or a dot`, `{name} is reserved by the operating system`, and `{name} is reserved` in check-precedence order (for example, a 257-character name with `/` reports `at most 256 characters`). Catches wrong check order or altered refusal wording.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILE-EDGES

- **Proves:** REQ-SETTING-PROFILE-NAMES
- **Class:** boundary
- **Layer:** unit
- **Content:** Profile names of length 1 (`a`) and 256 (`a` repeated 256 times), interior dot `a.b`, consecutive interior dots `x..y`, and interior space `a b` are validated and passed to path resolution. All five succeed and resolve to their ordinary folder name. Catches off-by-one at 1 or 256 characters, interior dot/space rejection, or naive substring rejection of `..` inside a valid name.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILE-TRUST

- **Proves:** REQ-SETTING-PROFILE-NAMES
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** Hostile profile inputs `..`, `../escape`, `..\\escape`, `"nul\0"`, and `"line\nbreak"` are validated. Every input is refused before reaching any filesystem call. Catches path-traversal or control-character injection through profile names.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-TYPES

- **Proves:** REQ-SETTING-VALUE-TYPES
- **Class:** happy
- **Layer:** unit
- **Content:** Setting values of all 13 setting types (boolean true, string `"abc"`, 64-bit float `1.5`, unsigned 64-bit integer `42`, signed 64-bit integer `-7`, bytes `[1, 2]`, enum `("Fast", 2)`, boolean array `[true, false]`, string array `["a", "b"]`, 64-bit float array `[1.0, 2.0]`, unsigned 64-bit integer array `[10, 20]`, signed 64-bit integer array `[-1, 1]`, limit `off` and limit `1024`) are constructed, extracted via their matching typed extractor, and compared for equality and hash against identical reconstructions. Each reports its setting type, extracts its exact payload, and compares equal with equal hash while differing across types (such as unsigned `1` vs signed `1` vs limit `1`). Catches payload corruption, cross-type false equality, or `off` encoded as `0`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-MISMATCH

- **Proves:** REQ-SETTING-VALUE-TYPES
- **Class:** error
- **Layer:** unit
- **Content:** On each of boolean true, string `"hi"`, and unsigned 64-bit integer `7`, every non-matching typed extractor of the 13 setting types is called. Every non-matching call reports mismatch without panicking or throwing. Catches cross-variant bit reinterpretation (such as reading signed 64-bit integer bits from a float or unsigned integer).
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-BITS

- **Proves:** REQ-SETTING-VALUE-TYPES
- **Class:** boundary
- **Layer:** unit
- **Content:** 64-bit float `NaN` vs `NaN` (same canonical bits), `+0.0` vs `-0.0`, float array `[NaN]` vs `[NaN]`, signed 64-bit minimum (`-9223372036854775808`) vs maximum (`9223372036854775807`), unsigned 64-bit maximum (`18446744073709551615`, whose top bit is 1, matching `-1` in signed bits) vs limit `off`, and enum `("Fast", 1)` vs `("fast", 1)` and `("Fast", 2)` are compared for equality and hash. Same-bit `NaN`s are equal with equal hash, `+0.0` and `-0.0` differ, unsigned 64-bit maximum extracts `18446744073709551615` and differs from limit `off`, and enum compares ordinally on name plus number. Catches infinite dirty loops on `NaN` or sign-bit confusion between the largest unsigned 64-bit integer and limit `off`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-ARRAYS

- **Proves:** REQ-SETTING-VALUE-TYPES
- **Class:** collection
- **Layer:** unit
- **Content:** Byte arrays and all five scalar-array setting value kinds are constructed with 0, 1, and 2 elements; the caller mutates the input sequence after construction and mutates any owned array returned by extraction. Empty vs 1-element vs 2-element values compare distinct, and neither caller mutation alters the setting value or a subsequent read. Catches shared mutable backing arrays.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-DEFAULT

- **Proves:** REQ-SETTING-VALUE-TYPES
- **Class:** absence
- **Layer:** unit
- **Content:** An unset default setting value is inspected. Its setting type is boolean, extracting as boolean yields false, and it equals boolean false. Catches an invalid discriminant on default initialization.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-LABEL

- **Proves:** REQ-SETTING-VALUE-LABEL
- **Class:** happy
- **Layer:** unit
- **Content:** Every row of the [display labels table](../../docs/reference/settings.md#display-labels) (boolean true → `True`, boolean false → `False`, string `"Größe"` → `Größe`, 64-bit float `1.5` → `1.5`, unsigned 64-bit `18446744073709551615` → `18446744073709551615`, signed 64-bit `-9223372036854775808` → `-9223372036854775808`, limit `off` → `off`, limit `2048` → `2048`, bytes `[1,2,3]` → `[3 bytes]`, enum `("Größe", 7)` → `Größe (7)`, 2-item boolean array → `[2 bool]`, 1-item string array → `[1 string]`, 0-item float array → `[0 f64]`, 4-item unsigned integer array → `[4 u64]`, 3-item signed integer array → `[3 i64]`) is formatted as owned text, into a character buffer, and into a UTF-8 byte buffer, and its exact default-format character size is queried. Every output and character size matches the reference (64-bit float reports no exact size). Catches wrong capitalization (`true` instead of `True`), locale-dependent decimals, overflow on signed 64-bit minimum, or UTF-8 byte-vs-character miscalculation on non-ASCII enum or string labels.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-SHORTBUF

- **Proves:** REQ-SETTING-VALUE-LABEL
- **Class:** error
- **Layer:** unit
- **Content:** Each of boolean false (needs 5), 1-byte array (needs 9), enum `("Größe", 7)` (needs 9 chars / 11 UTF-8 bytes), string `"Größe"` (needs 5 chars / 7 UTF-8 bytes), and limit `off` (needs 3) is formatted into a destination buffer 1 unit shorter than required. Every call returns failure with 0 written without panicking. Catches partial writes or panics on undersized caller buffers, especially when UTF-8 byte length exceeds character count.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-NOHEAP

- **Proves:** REQ-SETTING-VALUE-LABEL
- **Class:** boundary
- **Layer:** unit
- **Content:** Across 5 measurement rounds of 10,000 iterations each, boolean true, signed `-42`, float `3.25`, bytes `[1, 2, 3]`, enum `("Fast", 2)`, unsigned integer array `[1, 2]`, and limit `off` are formatted into a reused 64-byte UTF-8 stack buffer, plus owned formatting on a 300-character string and enum label (above the 256-character stack threshold). The smallest round into the caller buffer records zero heap allocations, and owned formatting returns the exact 300+ character text. Catches hidden intermediate string allocations on buffer formatting or truncation above 256 characters.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALUE-LABELARR

- **Proves:** REQ-SETTING-VALUE-LABEL
- **Class:** collection
- **Layer:** unit
- **Content:** Byte arrays and string arrays with 0, 1, and 12 elements are formatted. They produce `[0 bytes]`, `[1 bytes]`, `[12 bytes]` and `[0 string]`, `[1 string]`, `[12 string]`, never printing array contents. Catches singular/plural drift or accidental element dumping in display labels.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ENUM-METADATA

- **Proves:** REQ-SETTING-ENUM-METADATA
- **Class:** happy
- **Layer:** unit
- **Content:** Enum metadata is built from `[("Auto", 0), ("Fast", 10), ("Detailed", 20)]`. The allowed-values sequence preserves registration order; looking up `"FAST"`, `"fast"`, and `10` all return `("Fast", 10)`; allowed predicates accept `"auto"` and `20`, and Turkish-locale `i`/`I` (`"detailed"` vs `"DETAILED"`) matches ordinally regardless of locale. Catches culture-sensitive `i`/`İ` bugs or sorted/reordered allowed lists.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ENUM-REFUSED

- **Proves:** REQ-SETTING-ENUM-METADATA
- **Class:** error
- **Layer:** unit
- **Content:** Enum metadata construction is attempted with duplicate numbers `[("A", 1), ("B", 1)]`, duplicate names differing only in case `[("Auto", 0), ("AUTO", 1)]`, and an unnamed default entry. Every construction is refused with a validation failure naming the duplicate or index. Catches silent shadowing of duplicate enum names or numbers.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ENUM-COUNT

- **Proves:** REQ-SETTING-ENUM-METADATA
- **Class:** collection
- **Layer:** unit
- **Content:** Enum metadata is built from 0, 1, and 2 pairs, and the caller mutates the input list afterwards. All three build cleanly and keep their exact snapshot of 0, 1, and 2 entries. Catches external list aliasing.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ENUM-ABSENT

- **Proves:** REQ-SETTING-ENUM-METADATA
- **Class:** absence
- **Layer:** unit
- **Content:** Name lookup and allowed-name check for `"Unknown"`, and numeric lookup and allowed-number check for `999`, are called on enum metadata holding `[("Auto", 0)]`. Lookups return absent and predicates report not allowed. Catches default-entry fallback on unknown enum keys.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ENUM-THREADS

- **Proves:** REQ-SETTING-ENUM-METADATA
- **Class:** concurrency
- **Layer:** unit
- **Content:** Eight threads concurrently perform name lookups, numeric lookups, and allowed-list iteration 5,000 times on one shared enum metadata instance. Every thread observes identical entries without data races. Catches interior mutability in lookup tables.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ACTIVATION

- **Proves:** REQ-SETTING-ACTIVATION
- **Class:** happy
- **Layer:** unit
- **Content:** Three settings are declared with immediate, session-reset, and restart activation modes, registered in an in-memory settings manager, given new pending values, and applied. Each exposes its declared activation mode, and all three update their current value immediately upon bulk apply. Catches manager logic that delays updating current values for session-reset or restart modes.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ACTIVATION-OMIT

- **Proves:** REQ-SETTING-ACTIVATION
- **Class:** absence
- **Layer:** unit
- **Content:** Settings of scalar, array, enum, and limit types are declared without specifying an activation parameter. Every setting reports immediate activation. Catches a wrong default activation discriminant.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ORPHANS

- **Proves:** REQ-SETTING-ORPHANS
- **Class:** happy
- **Layer:** integration
- **Content:** In a fresh temporary folder, `plugin.json` holding `{"plugin.port": 9000}` and `default.json` holding `{"root_flag": true}` are loaded into a settings manager before those settings are registered, saved back to disk, and then `plugin.port` (unsigned 64-bit integer) and `root_flag` (boolean in group `""`) are registered. Before registration the orphaned settings list `("plugin", "plugin.port", 9000)` and `("", "root_flag", true)`; saving preserves both files; registering both settings consumes the orphans (orphan count drops to `0`) and yields `9000` and `true`. Catches lost unregistered plugin settings across a save or wrong `""` group mapping for `default.json`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ORPHANS-COUNT

- **Proves:** REQ-SETTING-ORPHANS
- **Class:** collection
- **Layer:** integration
- **Content:** Settings managers load folders with 0, 1, and 2 unregistered keys, and clearing orphaned entries is called on a manager with 2 orphans. Counts are 0, 1, and 2 respectively, and `0` after clearing. Catches stale orphan counts.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ORPHANS-TRUST

- **Proves:** REQ-SETTING-ORPHANS
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** An orphaned setting with a nested JSON object and array is read from the manager's orphans list and the caller drops or mutates its copy before saving. The stored orphan written by save is unchanged. Catches shared mutable JSON DOM nodes exposed through orphaned entries.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FAILURE-MODEL

- **Proves:** REQ-SETTING-FAILURE-MODEL
- **Class:** happy
- **Layer:** unit
- **Content:** Duplicate group `app`, duplicate setting `app.port`, invalid machine name `1bad`, invalid UI name `"Bad\tName"`, invalid description `"Bad\0Desc"`, type mismatch (expected boolean, got string), and validation failure (minimum above maximum) are triggered. Each failure exposes its exact structured fields (offending name, UI name, description, expected and actual setting types) and message pattern (`Group 'app' already exists` vs `Setting 'app.port' already exists`, `Invalid name: 1bad`, `Invalid UI name: 'Bad\tName'...`, invalid description message, `Type mismatch: expected Bool, got String`, `Validation error: ...`). Catches conflated group/setting duplicate messages or lost structured fields.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FAILURE-KINDS

- **Proves:** REQ-SETTING-FAILURE-MODEL
- **Class:** error
- **Layer:** integration
- **Content:** Persistence failures are triggered for an in-memory settings manager (no storage path), an invalid path containing `\0`, a locked folder exceeding `settings.folderLockTimeout` (checked for the `settings.folderLockTimeout` hit sentence naming the folder), and an unreadable or corrupt save target (I/O or JSON failure). Each reports a persistence failure preserving the cause kind and underlying error without leaking setting values. Catches raw uncaught OS or argument failures escaping persistence calls or missing limit hit text on lock timeout.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FILESIZE-DEFAULT

- **Proves:** REQ-SETTING-LIMIT-FILE-SIZE
- **Class:** happy
- **Layer:** unit
- **Content:** The default starting loader limits and a newly created settings manager without explicit limits are inspected, and external JSON stream loading is called without passing limits on a stream of 1,024 bytes vs a synthetic stream yielding `64 MiB + 1` bytes. The default of `settings.maxFileSize` is `64 MiB` (`67,108,864`); the 1,024-byte stream loads and the `64 MiB + 1` stream fails naming `settings.maxFileSize` and `64 MiB`. Catches an unbounded default stream reader or wrong default byte count.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FILESIZE-RANGE

- **Proves:** REQ-SETTING-LIMIT-FILE-SIZE
- **Class:** error
- **Layer:** unit
- **Content:** Starting loader-limits bundles with `settings.maxFileSize` set to `1,023 B` (below `1 KiB`), `0`, and `1 TiB + 1 B` are passed to bundle validation, manager construction, and external JSON stream loading. Every call is refused naming `settings.maxFileSize` and `1 KiB – 1 TiB, or off`. Catches unvalidated custom file-size limits or `0` treated as `off`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FILESIZE-AT

- **Proves:** REQ-SETTING-LIMIT-FILE-SIZE
- **Class:** boundary
- **Layer:** integration
- **Content:** With `settings.maxFileSize` set to `1 KiB` (`1,024` bytes), a settings group file and a referenced JSON configuration file of exactly `1,024` UTF-8 bytes are loaded. Both load with zero warnings. Catches `<` instead of `<=` at the byte ceiling.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FILESIZE-OFF

- **Proves:** REQ-SETTING-LIMIT-FILE-SIZE
- **Class:** absence
- **Layer:** integration
- **Content:** With `settings.maxFileSize` set to `off`, a settings group file and a JSON stream larger than `1 KiB` (and larger than a lowered ceiling) are loaded. Both load completely without warning. Catches `off` failing to lift the byte cap.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FILESIZE-ABOVE

- **Proves:** REQ-SETTING-LIMIT-FILE-SIZE
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** With `settings.maxFileSize` set to `1 KiB` (`1,024` bytes), a `1,025`-byte group file on disk and a non-seekable stream producing `1,025` bytes (simulating a file that grew during read) are loaded. Both are refused or skipped with the `settings.maxFileSize` hit sentence (`1 KiB`, change hint) rather than a truncated-JSON syntax error, reading at most `1,025` bytes. Catches TOCTOU truncation syntax errors or unbounded memory reads.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSONDEPTH-DEFAULT

- **Proves:** REQ-SETTING-LIMIT-JSON-DEPTH
- **Class:** happy
- **Layer:** integration
- **Content:** With default starting loader limits, a JSON configuration file nested `64` levels deep and one nested `65` levels deep are loaded. The default of `settings.maxJsonDepth` is `64`; the `64`-level file succeeds and the `65`-level file fails naming `settings.maxJsonDepth` and `64`. Catches an unapplied default JSON depth cap.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSONDEPTH-RANGE

- **Proves:** REQ-SETTING-LIMIT-JSON-DEPTH
- **Class:** error
- **Layer:** unit
- **Content:** Starting loader-limits bundles with `settings.maxJsonDepth` set to `3`, `0`, and `1,025` are validated. Each is refused naming `settings.maxJsonDepth` and `4 – 1024, or off`. Catches out-of-range depth settings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSONDEPTH-AT

- **Proves:** REQ-SETTING-LIMIT-JSON-DEPTH
- **Class:** boundary
- **Layer:** integration
- **Content:** With `settings.maxJsonDepth` set to `4`, a settings group file containing an orphaned array nested to total JSON depth `4` is loaded. It loads with zero warnings. Catches an off-by-one between outer object depth and element nesting.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSONDEPTH-OFF

- **Proves:** REQ-SETTING-LIMIT-JSON-DEPTH
- **Class:** absence
- **Layer:** integration
- **Content:** With `settings.maxJsonDepth` set to `off`, a settings group file nested `80` levels deep (above the `64` default) is loaded. It loads with zero warnings. Catches `off` passing `0` (which some JSON readers interpret as default `64`) instead of lifting the depth ceiling.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSONDEPTH-ABOVE

- **Proves:** REQ-SETTING-LIMIT-JSON-DEPTH
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** With `settings.maxJsonDepth` set to `4`, a group file and a referenced configuration file nested `5` levels deep (including brackets inside JSON string literals at depth `4` vs real structural nesting at depth `5`) are loaded. String-literal brackets at depth `4` pass, while real nesting at depth `5` is skipped or refused with a JSON-too-deep diagnostic naming `settings.maxJsonDepth` and `4`. Catches a depth probe fooled by brackets inside JSON strings or missing the limit key in the warning.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOCKWAIT-DEFAULT

- **Proves:** REQ-SETTING-LIMIT-LOCK-WAIT
- **Class:** happy
- **Layer:** unit
- **Content:** The default folder-lock wait in starting loader limits is inspected and an uncontended save runs in a fresh temporary folder. The default is `2,000 ms` (`2 s`) and the uncontended save completes immediately. Catches a wrong default lock timeout.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOCKWAIT-RANGE

- **Proves:** REQ-SETTING-LIMIT-LOCK-WAIT
- **Class:** error
- **Layer:** unit
- **Content:** Starting loader-limits bundles with `settings.folderLockTimeout` set to `99 ms`, `0 ms`, and `3,600,001 ms` (`1 h + 1 ms`) are validated. Each is refused naming `settings.folderLockTimeout` and `100 ms – 1 h, or off`. Catches zero-wait or >1h lock timeouts.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOCKWAIT-AT

- **Proves:** REQ-SETTING-LIMIT-LOCK-WAIT
- **Class:** boundary
- **Layer:** integration
- **Content:** With `settings.folderLockTimeout` set to its minimum `100 ms`, a holder keeps the folder lock in a temporary folder and releases it as a contender retries within the `100 ms` window. The contender acquires the lock upon release and writes its group file cleanly. Catches failure to retry until the configured timeout budget.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOCKWAIT-OFF

- **Proves:** REQ-SETTING-LIMIT-LOCK-WAIT
- **Class:** absence
- **Layer:** integration
- **Content:** With `settings.folderLockTimeout` set to `off`, a second thread or task starts an asynchronous merge save while the folder lock is held, and the holder releases the lock after `150 ms` (longer than the `100 ms` minimum). The waiting writer stays waiting until release and succeeds without timing out. Catches `off` timing out immediately.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOCKWAIT-ABOVE

- **Proves:** REQ-SETTING-LIMIT-LOCK-WAIT
- **Class:** concurrency
- **Layer:** integration
- **Content:** In a temporary folder containing `app.json`, an exclusive holder keeps `.settings.lock` open while another settings manager with `settings.folderLockTimeout = 100 ms` saves. The save fails after `~100 ms` with a persistence failure containing the `settings.folderLockTimeout` hit sentence (`100 ms` and the folder path), and `app.json` on disk is untouched. Catches writes bypassing the folder lock or missing the hit sentence on timeout.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPFILES-DEFAULT

- **Proves:** REQ-SETTING-LIMIT-GROUP-FILES
- **Class:** happy
- **Layer:** unit
- **Content:** The default group-file count in starting loader limits is inspected. Its value is `1,024`. Catches a drifted default group-file limit.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPFILES-RANGE

- **Proves:** REQ-SETTING-LIMIT-GROUP-FILES
- **Class:** error
- **Layer:** unit
- **Content:** Starting loader-limits bundles with `settings.maxGroupFiles` set to `0` and `1,000,001` are validated. Both are refused naming `settings.maxGroupFiles` and `1 – 1000000, or off`. Catches `0` or `> 1,000,000` accepted.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPFILES-AT

- **Proves:** REQ-SETTING-LIMIT-GROUP-FILES
- **Class:** boundary
- **Layer:** integration
- **Content:** In a temporary folder holding `3` `.json` group files plus `.settings.lock` and `.settings-owned`, folder loading runs with `settings.maxGroupFiles = 3`. All `3` group files load with zero warnings (bookkeeping files are not counted as group files). Catches bookkeeping files counted against `settings.maxGroupFiles` or off-by-one at the limit.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPFILES-OFF

- **Proves:** REQ-SETTING-LIMIT-GROUP-FILES
- **Class:** absence
- **Layer:** integration
- **Content:** In a temporary folder holding `5` `.json` group files, folder loading runs with `settings.maxGroupFiles = off`. All `5` group files load with zero warnings. Catches `off` stopping at `0` files.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPFILES-ABOVE

- **Proves:** REQ-SETTING-LIMIT-GROUP-FILES
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** In a temporary folder holding `4` `.json` group files (`a.json`, `b.json`, `c.json`, `d.json`), folder loading runs with `settings.maxGroupFiles = 3`. Exactly `3` group files are read, the `4`th is left unread, and one too-many-group-files warning naming `settings.maxGroupFiles` and `3` is returned. Catches reading all files into memory before checking the count.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXTLEN-DEFAULT

- **Proves:** REQ-SETTING-LIMIT-TEXT-LENGTH
- **Class:** happy
- **Layer:** unit
- **Content:** The default value-text length in starting loader limits is inspected and text parsing with the default length limit parses `"hello"`. The default is `1,048,576` and `"hello"` parses cleanly. Catches a wrong default text-length limit.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXTLEN-RANGE

- **Proves:** REQ-SETTING-LIMIT-TEXT-LENGTH
- **Class:** error
- **Layer:** unit
- **Content:** Text parsing and loader-limits bundle validation are called with `settings.maxTextLength` set to `0` and `1,073,741,825` (`2^30 + 1`). Both are refused naming `settings.maxTextLength`. Catches unvalidated text-length limit arguments.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXTLEN-AT

- **Proves:** REQ-SETTING-LIMIT-TEXT-LENGTH
- **Class:** boundary
- **Layer:** unit
- **Content:** Text parsing parses a `16`-character hex string `"0011223344556677"` for a byte-array setting with `settings.maxTextLength = 16`. It succeeds and produces `8` bytes. Catches `<` instead of `<=` on the value-text length limit.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXTLEN-OFF

- **Proves:** REQ-SETTING-LIMIT-TEXT-LENGTH
- **Class:** absence
- **Layer:** unit
- **Content:** Text parsing parses a `2,048`-character string with `settings.maxTextLength = off`. It succeeds and returns the `2,048`-character string setting value. Catches `off` rejecting non-empty text.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXTLEN-ABOVE

- **Proves:** REQ-SETTING-LIMIT-TEXT-LENGTH
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** Text parsing parses a `17`-character comma list for a string-array setting with `settings.maxTextLength = 16`. It fails with a text-too-long validation problem and the `settings.maxTextLength` hit sentence naming `17` characters and `16` before splitting elements. Catches element-splitting allocations occurring before the length check.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LIMIT-CATALOG

- **Proves:** REQ-SETTING-LIMIT-CATALOG
- **Class:** happy
- **Layer:** unit
- **Content:** Duplicate-key catalog checking runs on the loader-limits catalog, and every declaration's group name is checked against `"settings"`. The catalog holds `5` declarations, duplicate checking returns `0` problems, and every declaration belongs to group `"settings"`. Catches duplicate keys or a limit placed outside `settings.json`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LIMIT-ZERO

- **Proves:** REQ-SETTING-LIMIT-CATALOG
- **Class:** error
- **Layer:** unit
- **Content:** Five starting loader-limits bundles, each replacing one of the five members with an unset (`0`) limit value, are validated. Every one is refused naming that member's limit key and range. Catches a forgotten limit-value field failing open instead of closed.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LIMIT-TEXTS

- **Proves:** REQ-SETTING-LIMIT-CATALOG
- **Class:** collection
- **Layer:** unit
- **Content:** Every declaration in the loader-limits catalog is compared against the [loader limits table](../../docs/reference/settings.md#loader-limits) (key, unit, default value, minimum, maximum, off allowed, read-only flag, and all seven texts). Every field matches verbatim. Catches drifted help texts, units, or defaults.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALIDATE

- **Proves:** REQ-SETTING-VALIDATE
- **Class:** happy
- **Layer:** unit
- **Content:** Valid values for boolean, string, byte array, bounded unsigned integer `8080` (`1..65535`), signed integer `-10` (`-100..100`), 64-bit float `0.5` (`0.0..1.0`), enum `("Fast", 1)`, unsigned integer array `[1, 65535]`, and limit `256 MiB` (plus default value on a read-only limit) are validated, and formatting a validation problem for setting `"app.port"` with message `"msg"` is checked. All valid values pass, and the problem formats as `"app.port: msg"`. Catches false rejections on valid values or wrong problem formatting.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALIDATE-REFUSED

- **Proves:** REQ-SETTING-VALIDATE
- **Class:** error
- **Layer:** unit
- **Content:** Validation runs on a string given to a signed 64-bit integer setting (wrong-type, `expected I64, got String`), 64-bit float `NaN`, `Infinity`, and `-Infinity` (not-finite, `'NaN' is not a finite number`), enum `("Other", 99)` (unknown-enum, `allowed: Auto, Fast`), a non-default value and `off` on a read-only limit (read-only, `the limit is read-only`, even when the value is also outside the range), and `off` on a limit that disallows `off` (wrong-type). Every refusal returns the exact problem kind and message of the [validation table](../../docs/reference/settings.md#validation-problems). Catches `NaN` slipping past range comparisons or range checked before read-only.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALIDATE-BOUNDS

- **Proves:** REQ-SETTING-VALIDATE
- **Class:** boundary
- **Layer:** unit
- **Content:** On unsigned 64-bit integer (`10..20`), signed 64-bit integer (`-5..5`), 64-bit float (`-1.5..1.5`), and limit (`1 KiB..4 KiB`) settings, values at minimum, maximum, one below minimum (or `-1.6`), and one above maximum (or `1.6`) are validated. Values at minimum and maximum pass; values below fail with below-minimum and `allowed {min} – {max}` (spaced en dash); values above fail with above-maximum and `allowed {min} – {max}`. Catches exclusive bounds or ASCII hyphen instead of en dash in range messages.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALIDATE-ARRAY

- **Proves:** REQ-SETTING-VALIDATE
- **Class:** collection
- **Layer:** unit
- **Content:** On signed 64-bit integer array (`0..10`) and 64-bit float array (`0.0..1.0`) settings, `[]`, `[5]`, `[0, 10]`, `[5, -1, -2]`, and `[0.5, NaN]` are validated. The first three pass; `[5, -1, -2]` fails at the first bad element with below-minimum and `element 2: allowed 0 – 10`; `[0.5, NaN]` fails with not-finite and `element 2: 'NaN' is not a finite number`. Catches 0-based instead of 1-based element numbering or skipped finiteness on float arrays.
- **State:** active · **Status:** ⬜

### TEST-SETTING-VALIDATE-UNBOUNDED

- **Proves:** REQ-SETTING-VALIDATE
- **Class:** absence
- **Layer:** unit
- **Content:** Unsigned 64-bit integer with only minimum `1` (no maximum), signed 64-bit integer with only maximum `0` (no minimum), and 64-bit float with only minimum `0.0` (no maximum) are validated with `0`, `1`, and `-1.0` respectively. They fail with `allowed 1 – 18446744073709551615`, `allowed -9223372036854775808 – 0`, and `allowed 0 – 1.7976931348623157E+308` (finite 64-bit float bounds, never `Infinity`). Catches missing-bound messages printing empty text or `Infinity`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-QUOTE-SHORT

- **Proves:** REQ-SETTING-QUOTE-SAFE
- **Class:** happy
- **Layer:** unit
- **Content:** Refusal messages are generated for invalid inputs `""` (0 chars) and `"bad_input_32_characters_exactly!"` (32 ASCII chars, no controls). Both appear verbatim in single quotes without `…` or replacement characters. Catches premature truncation at 32 characters.
- **State:** active · **Status:** ⬜

### TEST-SETTING-QUOTE-WIDE

- **Proves:** REQ-SETTING-QUOTE-SAFE
- **Class:** boundary
- **Layer:** unit
- **Content:** Refusal messages are generated for a 32-scalar string ending with `🌐` (`U+1F310`, 2 UTF-16 code units / 4 UTF-8 bytes) and a 33-scalar string with `🌐` at scalar position 32. The 32-scalar string appears intact without `…`; the 33-scalar string keeps `🌐` intact at position 32 followed by `…` without splitting the character. Catches UTF-8 byte or UTF-16 surrogate splitting at the 32-character boundary.
- **State:** active · **Status:** ⬜

### TEST-SETTING-QUOTE-TRUST

- **Proves:** REQ-SETTING-QUOTE-SAFE
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** Refusal and JSON-error messages are triggered with inputs containing `\n`, `\r`, `\t`, `\0`, `\u001B` (ANSI escape), `\u0085` (NEL), `\u2028`, `\u2029`, `\u202E` (RLO), and `\u2066`, plus a parser error message over `200` characters. Every control, line/paragraph separator, and bidi character is replaced by `U+FFFD`, and parser messages above `200` scalar values end with `…`. Catches log-line forgery (CWE-117), terminal escape injection, or bidi spoofing.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXT-ROUNDTRIP

- **Proves:** REQ-SETTING-TEXT-CODEC
- **Class:** happy
- **Layer:** unit
- **Content:** Under both invariant and comma-decimal (`de-DE`) locales, values of all 13 setting types (boolean true → `"true"`, string `" a "` → `" a "`, float `1.25` → `"1.25"`, unsigned `42` → `"42"`, signed `-42` → `"-42"`, bytes `[0x0A, 0x1B]` → `"0A1B"` and parsed from `" 0x0a1b "`, enum `("Fast Mode", 2)` parsed from `"FAST MODE"`, `" fast mode "`, and `"2"` → `"Fast Mode"`, limit `256 MiB` → `"256 MiB"`, string array `["a,b", "c'd"]` → `["a,b","c'd"]` without `\u0027`, and unsigned integer array `[1, 2]` parsed from `"1, 2"` and `"[1,2]"`) are formatted in text form and re-parsed. Every formatted string matches the [text form table](../../docs/reference/settings.md#text-form) and parses back to an equal setting value. Catches locale-sensitive floats, HTML-escaped apostrophes in arrays, trimmed string spaces, or broken enum name-with-space lookup.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXT-REFUSED

- **Proves:** REQ-SETTING-TEXT-CODEC
- **Class:** error
- **Layer:** unit
- **Content:** Text parsing runs on `"maybe"` (boolean), `"abc"` (signed integer with default `8080` → `'abc' is not a whole number; example: 8080`), `"x"` (64-bit float → `'x' is not a number; example: ...`), `"NaN"`, `"Infinity"`, and `"1e400"` (64-bit float → not-finite), `"0x123"` (odd hex digits on byte array) and `"0xZZ"` (`'0xZZ' is not hex bytes; example: 0A1B`), `"unknown"` (enum → unknown-enum), `"256 MB"` (limit → unit suggestion), `"[1,"` and `"[1] extra"` (signed integer array → `is not a valid JSON array`), `"[123]"` (string array → `element 1: 123 is not a JSON string`), and `"1, bad"` (unsigned integer array → `element 2: 'bad' is not a whole number...`). Every case fails without throwing and produces the exact validation problem kind and message pattern. Catches `1e400` treated as range instead of not-finite, unquoted JSON numbers accepted into string arrays, or missing default-based examples.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXT-OVERFLOW

- **Proves:** REQ-SETTING-TEXT-CODEC
- **Class:** boundary
- **Layer:** unit
- **Content:** Text parsing parses `"18446744073709551616"` (`2^64`) and `"-1"` on unsigned 64-bit integer, `"-9223372036854775809"` (`-2^63 - 1`) and `"9223372036854775808"` (`2^63`) on signed 64-bit integer, and a `100,000`-digit integer string (within `settings.maxTextLength`). Positive overflows return above-maximum, negative values and underflows return below-minimum with `allowed {min} – {max}`, and the `100,000`-digit string finishes in `<= 10 ms` (linear scan, no big-integer parse). Catches integer overflow misclassified as wrong-type or quadratic big-integer CPU DoS.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXT-ARRAYS

- **Proves:** REQ-SETTING-TEXT-CODEC
- **Class:** collection
- **Layer:** unit
- **Content:** All five scalar-array setting types are parsed from `"[1]"` or single item, `"a, b"` (2 comma items), and `"[1, \"2\"]"` (JSON array with numeric string element on unsigned 64-bit integer array). Single and multi-element comma and JSON forms parse to identical arrays, and numeric arrays accept stringified numbers in JSON form. Catches divergence between JSON-array and persisted-JSON numeric string rules.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXT-EMPTY

- **Proves:** REQ-SETTING-TEXT-CODEC
- **Class:** absence
- **Layer:** unit
- **Content:** `""` and `"   "` are parsed for byte array, string, and all five scalar-array setting types. Byte array and all five scalar-array types produce empty `0`-length payloads (`[]`), while string keeps `""` and `"   "` verbatim. Catches `""` producing a 1-element `[""]` on a string array instead of an empty array.
- **State:** active · **Status:** ⬜

### TEST-SETTING-TEXT-TRUST

- **Proves:** REQ-SETTING-TEXT-CODEC
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** A hostile bracket text `"["` repeated `65` times followed by `"]"` repeated `65` times is passed to text parsing for a signed integer array. It is refused cleanly as `is not a valid JSON array` without stack overflow. Catches missing depth cap `64` on the text-array JSON parser.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSON-ROUNDTRIP

- **Proves:** REQ-SETTING-JSON-CODEC
- **Class:** happy
- **Layer:** unit
- **Content:** Values of all 13 setting types (boolean, string, 64-bit float, unsigned 64-bit integer including `18446744073709551615`, signed 64-bit integer including `-9223372036854775808`, bytes as base64, enum as `{"name","value"}`, limit as base integer and `"off"`, and all five scalar-array types) are written in JSON form and read back, plus direct JSON reading and folder loading are tested with `"42"` and `-0` on unsigned 64-bit integer, `"-7"` on signed 64-bit integer, `"256 MiB"` on limit, and bare `"fast"`, `2`, and `{"name": "Zero", "value": -0}` (directly and on late registration from an orphan) on enum. Every written JSON matches the [JSON form table](../../docs/reference/settings.md#json-form) and reads back to an equal setting value (with `-0` decoded as `0`). Catches precision loss on 64-bit integers (`> 2^53`) routed through 64-bit float, rejection of RFC 8259 `-0`, or unit strings written into persisted limit JSON.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSON-REFUSED

- **Proves:** REQ-SETTING-JSON-CODEC
- **Class:** error
- **Layer:** unit
- **Content:** Direct JSON reading and persisted-node decoding run on wrong JSON kinds (`123` for boolean → `expected Bool, got JSON number`), invalid base64 `"!!!"` vs number `123` for byte array (`cannot be decoded as Bytes` / deserialization error vs `expected Bytes, got JSON number` / type mismatch), negative `-1` and `"256 MB"` for limit (unit/whole-number explanation), unknown bare `"nope"` and `999` for enum (unknown-enum), out-of-range `70000` for unsigned integer (`1..65535` → above-maximum), and JSON writing is called with 64-bit float `NaN`. Every read fails cleanly with the exact problem or load result without throwing, and writing rejects non-finite float before emitting invalid JSON tokens. Catches invalid base64 conflated with structural type mismatch or `NaN` written into JSON files.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSON-ENUMNAME

- **Proves:** REQ-SETTING-JSON-CODEC
- **Class:** boundary
- **Layer:** integration
- **Content:** A group file holding `{"mode": {"name": "LegacyLabel", "value": 1}}` and one holding `{"mode": {"name": "fast", "value": 1}}` (case-only difference from canonical `"Fast"`) are loaded for an enum setting `[("Auto", 0), ("Fast", 1)]`. Both apply canonical `("Fast", 1)`; `"LegacyLabel"` emits one enum-name-mismatch warning naming `LegacyLabel`, `Fast`, and `1`, while case-only `"fast"` emits zero warnings. Catches persisted files breaking when an enum display name is renamed in code, or noisy warnings on case-only differences.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSON-ARRAYS

- **Proves:** REQ-SETTING-JSON-CODEC
- **Class:** collection
- **Layer:** unit
- **Content:** JSON arrays `[]`, `[1]`, `[1, "2"]` (on unsigned and signed 64-bit integer arrays), `[null]` (on string and boolean arrays), and `[1, "bad"]` are read in JSON form. `[]`, `[1]`, and `[1, "2"]` succeed; `[null]` and `[1, "bad"]` are refused cleanly without throwing. Catches JSON `null` elements accepted into typed arrays.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSON-NULL

- **Proves:** REQ-SETTING-JSON-CODEC
- **Class:** absence
- **Layer:** unit
- **Content:** JSON `null` (and an undefined JSON element where representable) is passed to direct JSON reading for string, boolean, enum, limit, and string-array settings. Every call fails with wrong-type (`expected {Type}, got JSON null`) without throwing. Catches JSON `null` turning into `""` or throwing.
- **State:** active · **Status:** ⬜

### TEST-SETTING-JSON-TRUST

- **Proves:** REQ-SETTING-JSON-CODEC
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** A JSON enum object with duplicate property names `{"name": "Fast", "name": "Auto", "value": 1}` and an enum object missing `"value"` or with `"value": -1` are loaded. None panics; each is refused cleanly as a deserialization error or type mismatch while keeping the setting's default. Catches duplicate-key failures crashing folder load.
- **State:** active · **Status:** ⬜

### TEST-SETTING-EXTJSON-LOAD

- **Proves:** REQ-SETTING-EXTERNAL-JSON
- **Class:** happy
- **Layer:** integration
- **Content:** A typed JSON object is loaded from a memory stream (both error-message and load-warning forms) and from relative paths inside a manager's storage directory (including `"foo..bar.json"`, consecutive dots inside a file name) via referenced-configuration loading. All calls return the deserialized object with no error or warning, and the caller's stream remains open and usable after loading. Catches stream loading closing caller-owned streams or rejecting ordinary file names containing consecutive dots.
- **State:** active · **Status:** ⬜

### TEST-SETTING-EXTJSON-ERRORS

- **Proves:** REQ-SETTING-EXTERNAL-JSON
- **Class:** error
- **Layer:** integration
- **Content:** External JSON loads are called on a missing file `sub/missing.json`, a malformed JSON file `sub/broken.json`, a file and stream whose type converter refuses the content (such as an unknown discriminator), an unreadable or closed stream, and a stream whose read fails with an I/O error, using both error and load-warning forms. Each fails without throwing (emitting an external-config-unavailable warning on the warning form) with `Configuration file not found: missing.json`, `Failed to parse JSON in 'broken.json': ...`, `Configuration stream is not readable.`, or `Failed to read ...`, never including the base directory path in the message. Catches host-path disclosure in error strings or uncaught JSON, converter, or I/O errors.
- **State:** active · **Status:** ⬜

### TEST-SETTING-EXTJSON-STREAM

- **Proves:** REQ-SETTING-EXTERNAL-JSON
- **Class:** boundary
- **Layer:** unit
- **Content:** Stream-based external JSON loading reads a non-seekable stream of exact length `settings.maxFileSize` vs `settings.maxFileSize + 1` bytes. Exact length succeeds; `+ 1` fails with the `settings.maxFileSize` hit sentence on `"configuration stream"`. Catches stream loaders querying length on non-seekable streams or failing to bound them.
- **State:** active · **Status:** ⬜

### TEST-SETTING-EXTJSON-NOBASE

- **Proves:** REQ-SETTING-EXTERNAL-JSON
- **Class:** absence
- **Layer:** integration
- **Content:** Confined external JSON file loading is called with an empty or whitespace file path, with an omitted or whitespace base directory (and referenced-configuration loading on a manager whose storage path is whitespace-only), and on a file containing the JSON literal `null`. They fail with `Configuration file path is empty.`, `A base directory is required to load configuration files.` (or `Cannot load an external configuration file because no storage path or application base directory is available.` for a whitespace storage path), and `Deserializing '...' produced a null result. Expected a JSON object.` respectively. Catches default-allow when the base directory is absent or a JSON `null` root succeeding with an empty result.
- **State:** active · **Status:** ⬜

### TEST-SETTING-EXTJSON-TRAVERSE

- **Proves:** REQ-SETTING-EXTERNAL-JSON
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** Against base folder `<tmp>/base`, referenced JSON configuration loads are attempted with `../secret.json`, an absolute path `<tmp>/other/secret.json`, a sibling prefix `<tmp>/base-other/secret.json`, and `"bad\0path.json"`. Every call fails (`resolves outside the allowed base directory` or `is not a valid path`) before opening any file outside `<tmp>/base`, and error messages show only `secret.json`, never `<tmp>`. Catches sibling-prefix bypass (prefix matching without trailing separator), rooted-path bypass, or `\0` path errors.
- **State:** active · **Status:** ⬜

### TEST-SETTING-DECLARE

- **Proves:** REQ-SETTING-DECLARE
- **Class:** happy
- **Layer:** unit
- **Content:** Settings of all 13 setting types (including a limit setting on `archive.maxEntrySize` and a local limit option producing name `maxEntrySize` in group `""`) are created, inspected before registration, formatted as display summaries, and registered along with groups through a scoped registrar. Each exposes its exact name, UI name, description, group name, setting type, default value, clean initial state (current and pending equal to default, not dirty), and summary `{Name} ({Type}: {Value})`; typed scoped-registrar shortcuts default to immediate activation while prebuilt settings keep their declared activation, and the scoped registrar exposes no bulk-apply, reset, or persistence operations and cannot outlive its manager borrow. Catches wrong metadata mapping from a limit declaration, dirty initial state, or mutation or persistence operations leaking onto the scoped registrar.
- **State:** active · **Status:** ⬜

### TEST-SETTING-DECLARE-REFUSED

- **Proves:** REQ-SETTING-DECLARE
- **Class:** error
- **Layer:** unit
- **Content:** Setting creation is attempted with invalid name `1bad`, invalid group `App` and `default` (including declaring a limit setting from a limit declaration with key `default.maxItems`), invalid UI name `"a\nb"`, invalid description `"a\0b"` and `"a\x1Bb"`, 64-bit float with `NaN` or `Infinity` default or bounds, numeric scalar and array types with minimum `10` above maximum `5` or default `20` outside `1..10`, enum with empty allowed entries, and enum with default `99` not in allowed entries. Every call is refused with the exact failure of the [declaration constraints](../../docs/reference/settings.md#setting-declaration-constraints). Catches unvalidated descriptions, unvalidated array default elements, `default.maxItems` slipping into `default.json`, or `NaN` bounds stored in metadata.
- **State:** active · **Status:** ⬜

### TEST-SETTING-DECLARE-BOUNDS

- **Proves:** REQ-SETTING-DECLARE
- **Class:** boundary
- **Layer:** unit
- **Content:** Unsigned 64-bit integer, signed 64-bit integer, and 64-bit float scalar and array settings are created with minimum equal to default equal to maximum (`5..5` with default `5` and `[5, 5]`). All six succeed and store scalar minimum and maximum bounds. Catches `<` instead of `<=` on minimum `<=` default `<=` maximum at declaration time.
- **State:** active · **Status:** ⬜

### TEST-SETTING-DECLARE-ARRAY

- **Proves:** REQ-SETTING-DECLARE
- **Class:** collection
- **Layer:** unit
- **Content:** Float-array, unsigned-integer-array, signed-integer-array, string-array, and byte-array settings are created with empty `[]` defaults (even with tight bounds on numeric arrays) and 2-element defaults `[1, 2]`, and the caller mutates the passed default array afterwards. Empty array defaults pass element-bound checks, and mutating the caller's array leaves the stored default and current values unchanged. Catches empty array defaults rejected by bounds or aliased default arrays.
- **State:** active · **Status:** ⬜

### TEST-SETTING-DECLARE-OPT

- **Proves:** REQ-SETTING-DECLARE
- **Class:** absence
- **Layer:** unit
- **Content:** Numeric settings are created with both bounds omitted, minimum only, and maximum only, and with description omitted. Omitted bounds and description read back as absent while enum metadata, limit declaration, and live limit handle are absent on non-enum and non-limit settings. Catches sentinel numbers invented for omitted bounds.
- **State:** active · **Status:** ⬜

### TEST-SETTING-DECLARE-BIND

- **Proves:** REQ-SETTING-DECLARE
- **Class:** concurrency
- **Layer:** unit
- **Content:** One setting instance is concurrently registered into two separate settings managers from two threads. Exactly one settings manager succeeds and binds the setting; the other refuses registration because the setting already belongs to another manager. Catches two managers sharing one setting's load guard and pending-change notification target.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PENDING-APPLY

- **Proves:** REQ-SETTING-PENDING-APPLY
- **Class:** happy
- **Layer:** unit
- **Content:** On a registered signed 64-bit integer setting (default `10`), staging `20` sets pending to `20` (current stays `10`, dirty is true, pending-change notification fires once with the setting name), applying promotes `20` (current is `20`, dirty is false, reports a change, applied-settings notification is NOT raised by per-setting apply), staging `30` sets pending to `30`, resetting pending restores pending to `20` (pending-change notification fires once), and resetting to default restores both current and pending to `10` (raising pending-change only when pending differed from `10`). Catches pending-change firing when nothing changed, per-setting apply firing applied-settings, or reset-to-default leaving current untouched.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PENDING-REFUSED

- **Proves:** REQ-SETTING-PENDING-APPLY
- **Class:** error
- **Layer:** unit
- **Content:** On a bounded signed 64-bit integer setting (`0..10`, current `5`, pending `7`), validating `-1`, staging `-1`, and staging string `"bad"` are attempted, and mutation is also attempted while the owning settings manager is executing a folder load. Invalid calls fail (below-minimum or type-mismatch) leaving pending at `7` and raising zero pending-change notifications, and mutating during a folder load is refused. Catches failed edits clobbering the pending value or racing a folder load.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PENDING-SAME

- **Proves:** REQ-SETTING-PENDING-APPLY
- **Class:** boundary
- **Layer:** unit
- **Content:** On an ordinary signed 64-bit integer setting (`0..10`, pending `5`), staging `5` again (both throwing and try forms), applying when clean, and resetting pending when clean are called. The throwing form reports no change, the try form succeeds as valid, apply reports no change, and zero pending-change notifications fire. Catches spurious dirty notifications on idempotent writes.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PENDING-THREADS

- **Proves:** REQ-SETTING-PENDING-APPLY
- **Class:** concurrency
- **Layer:** unit
- **Content:** Eight reader threads continuously inspect current value, pending value, and dirty state on a string-array setting while two writer threads alternate staging pending values, applying, resetting pending, and resetting to default 2,000 times, and a pending-change subscriber re-enters manager lookup and pending reads inside its callback. No deadlock occurs (locks are released before notifications), and whenever an apply or reset completes without concurrent pending writes the dirty flag is consistent with the atomic snapshot. Catches deadlocks from holding the setting write lock across pending-change callbacks or torn snapshot reads.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LIVE-HOLDER

- **Proves:** REQ-SETTING-LIVE-HOLDER
- **Class:** happy
- **Layer:** unit
- **Content:** `archive.maxEntrySize` (default `128 MiB`) is registered on a settings manager, its read-only live limit handle is captured once, `256 MiB` is staged as pending, bulk apply runs, `512 MiB` is staged and pending reset runs, and reset-to-default runs. While `256 MiB` is only pending, the live ceiling stays `134,217,728`; after bulk apply, the same handle reads `268,435,456` and querying the manager returns the identical handle; pending reset keeps `268,435,456`; reset-to-default updates the live ceiling back to `134,217,728`. Catches pending edits leaking into the live holder or querying allocating a disconnected holder per call.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LIVE-ISOLATED

- **Proves:** REQ-SETTING-LIVE-HOLDER
- **Class:** boundary
- **Layer:** unit
- **Content:** Two independent settings managers register the same limit declaration (`archive.maxEntrySize`), and manager 1 applies `off` while manager 2 keeps the default `128 MiB`. Manager 1's live ceiling is the largest signed 64-bit integer (`off`) while manager 2's live ceiling remains `134,217,728`. Catches a live holder shared on the limit declaration across profiles or managers.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LIVE-NONLIMIT

- **Proves:** REQ-SETTING-LIVE-HOLDER
- **Class:** absence
- **Layer:** unit
- **Content:** The live limit handle is queried on an unsigned 64-bit integer setting and on an unregistered key. All calls return absent. Catches non-limit settings fabricating a live limit handle.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LIVE-THREADS

- **Proves:** REQ-SETTING-LIVE-HOLDER
- **Class:** concurrency
- **Layer:** unit
- **Content:** Eight reader threads read the live ceiling and live value 50,000 times while a writer thread alternates applying `64 MiB`, `off`, and resetting to default on the limit setting. Every read observes one of `64 MiB`, `off`, or `128 MiB` with zero heap allocations on the reader threads. Catches torn 64-bit live values or reader-path allocations.
- **State:** active · **Status:** ⬜

### TEST-SETTING-INHERIT-EXPLICIT

- **Proves:** REQ-SETTING-INHERITED-OVERRIDE
- **Class:** happy
- **Layer:** integration
- **Content:** In a temporary folder, a settings manager registers `archive.maxEntrySize` (default `128 MiB`) as an inherited limit, stages and applies `128 MiB` (numerically equal to default), saves, and reloads into a fresh manager; separately, a local limit option is seeded from a profile value `256 MiB` and then explicitly set to `128 MiB`, and a signed 64-bit alias is explicitly set to its default `10`. Applying `128 MiB` on the inherited limit marks explicit presence true with limit override `128 MiB`, saving writes `archive.json` despite matching the default, reload restores explicit presence true, and resetting to default clears explicit presence and limit override; seeding the local limit option with `256 MiB` sets current value `256 MiB` with explicit presence false so setting `128 MiB` afterwards marks it explicit; the signed 64-bit alias also preserves its explicit default on save. Catches sparse save dropping explicit inherited defaults or profile seeding blocking inline default overrides.
- **State:** active · **Status:** ⬜

### TEST-SETTING-INHERIT-REFUSED

- **Proves:** REQ-SETTING-INHERITED-OVERRIDE
- **Class:** error
- **Layer:** unit
- **Content:** Seeding a profile limit value is called on a boolean setting, on a full-key registered limit setting (name differs from local name), and on a local limit option with an out-of-range value `512 B` (below `1 KiB`). The first two are refused as invalid calls (`Only a local limit option can inherit a profile value`), and the out-of-range value fails with below-minimum leaving the option at its default. Catches profile seeding mutating global settings or bypassing range checks.
- **State:** active · **Status:** ⬜

### TEST-SETTING-INHERIT-MIGRATE

- **Proves:** REQ-SETTING-INHERITED-OVERRIDE
- **Class:** boundary
- **Layer:** unit
- **Content:** Unsigned 64-bit `268,435,456` and `18,446,744,073,709,551,615` (`2^64 - 1`) are preloaded for `archive.maxEntrySize` on two settings managers before registering a migrated unsigned limit. `268,435,456` (`256 MiB <= 2^63 - 1`) converts cleanly to limit `256 MiB` (loaded), whereas `2^64 - 1` (`> 2^63 - 1`) is refused with type-mismatch keeping the default. Catches unsigned-to-signed wraparound above `2^63 - 1` or broken legacy unsigned migration.
- **State:** active · **Status:** ⬜

### TEST-SETTING-INHERIT-NONE

- **Proves:** REQ-SETTING-INHERITED-OVERRIDE
- **Class:** absence
- **Layer:** unit
- **Content:** Limit override and explicit-value presence are read on an untouched inherited limit setting, an untouched ordinary limit setting, a modified ordinary limit setting (`256 MiB`), and a string setting. Both untouched limit settings and the string setting report absent limit override and explicit presence false, while the modified ordinary limit setting reports limit override `256 MiB`. Catches untouched defaults falsely reporting an active override.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPS

- **Proves:** REQ-SETTING-GROUPS
- **Class:** happy
- **Layer:** unit
- **Content:** Setting group `net.tls` (UI name `"TLS"`, description `"Transport security"`) is created and registered alongside settings in `""` and `"net.tls"`. Its name is `"net.tls"`, UI name is `"TLS"`, description is `"Transport security"`, and default-group flag is false, while the default group has name `""`, UI name `"General"`, and default-group flag true. Catches wrong default-group flag or lost group metadata.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPS-REFUSED

- **Proves:** REQ-SETTING-GROUPS
- **Class:** error
- **Layer:** unit
- **Content:** Setting group creation and registration are called with group name `"default"`, group name `"Upper"`, UI name `""`, UI name `"a\tb"`, description `"bad\0desc"`, and a duplicate already-registered group name `"net"`. Invalid group names fail with invalid-name, invalid UI names fail with invalid-UI-name, invalid descriptions fail with invalid-description, and the duplicate fails with duplicate-group (`Group 'net' already exists`). Catches duplicate groups overwriting UI metadata, unvalidated group descriptions, or `"default"` accepted as a custom group.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPS-ORDER

- **Proves:** REQ-SETTING-GROUPS
- **Class:** collection
- **Layer:** unit
- **Content:** A setting group is inspected with `0`, `1` (`z_first`), and `2` (`z_first`, `a_second`) settings registered in non-alphabetical order. Setting count reads `0`, `1`, and `2`, and the group's settings snapshot preserves exact registration order `[z_first, a_second]`. Catches dictionary or hash reordering of group settings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPS-DEFAULT

- **Proves:** REQ-SETTING-GROUPS
- **Class:** absence
- **Layer:** unit
- **Content:** A setting is registered in group `""` and another in group `"auto_created"` without registering those groups first. Both groups are created automatically (`""` with UI name `"General"`, `"auto_created"` with UI name `"auto_created"` and absent description). Catches settings failing when their group was not pre-registered.
- **State:** active · **Status:** ⬜

### TEST-SETTING-GROUPS-COW

- **Proves:** REQ-SETTING-GROUPS
- **Class:** concurrency
- **Layer:** unit
- **Content:** A settings snapshot is taken from a group when it holds `1` setting; `8` reader threads loop over the group's settings snapshot and setting count while a writer registers `50` more settings into the group. The earlier snapshot still has length `1`, and every reader sees monotonic counts `1..=51` with zero missing slots. Catches in-place list mutation corrupting concurrent group iteration.
- **State:** active · **Status:** ⬜

### TEST-SETTING-READONLY-VIEW

- **Proves:** REQ-SETTING-READONLY-SURFACE
- **Class:** happy
- **Layer:** unit
- **Content:** Through the read-only manager view, a caller queries setting count, group count, storage path, active loader limits, setting lookup, group lookup, live limit lookup, and all 13 typed value getters on registered settings of each setting type. Every metadata property and typed value matches the underlying settings manager, and mutating a byte or element array returned by a typed getter does not change the stored setting. Catches stale or unforwarded read-only view members or mutable array leaks.
- **State:** active · **Status:** ⬜

### TEST-SETTING-READONLY-LISTS

- **Proves:** REQ-SETTING-READONLY-SURFACE
- **Class:** collection
- **Layer:** unit
- **Content:** All-settings, all-groups, and settings-in-group snapshots are queried through the read-only manager view with `0`, `1`, and `2` groups and settings, and then another setting is registered. Each returned list is an isolated snapshot unaffected by the subsequent registration, and querying settings in `"missing"` returns an empty list `[]`. Catches live-mutating collection views or failures on unknown group names.
- **State:** active · **Status:** ⬜

### TEST-SETTING-READONLY-ABSENT

- **Proves:** REQ-SETTING-READONLY-SURFACE
- **Class:** absence
- **Layer:** unit
- **Content:** Through the read-only manager view, setting lookup, group lookup, live limit lookup, and every typed value getter are called for `"missing"` and for a registered setting of a different setting type (for example, querying a string setting as boolean). Every call returns absent without throwing. Catches typed getters failing with type-mismatch instead of returning absent.
- **State:** active · **Status:** ⬜

### TEST-SETTING-READONLY-THREADS

- **Proves:** REQ-SETTING-READONLY-SURFACE
- **Class:** concurrency
- **Layer:** unit
- **Content:** Eight threads concurrently call typed getters, dirty-flag checks, and group snapshot reads through the read-only manager view while a writer updates and applies values on the settings manager. Every call returns a valid, untorn snapshot without races. Catches thread-unsafe forwarding in read-only views.
- **State:** active · **Status:** ⬜

### TEST-SETTING-REG-RESULT

- **Proves:** REQ-SETTING-LOAD-WARNINGS
- **Class:** happy
- **Layer:** integration
- **Content:** Through a scoped registrar, unsigned integer `app.port` (default `8080`) is registered on a fresh manager (no persisted value) and on a manager that loaded `{"app.port": 9090}` (loaded), and the registration result's unsigned integer value is extracted. The fresh result reports no-persisted-value, default indicator true, loaded indicator false, no warning, and value `8080`; the loaded result reports success, default indicator false, loaded indicator true, no warning, and value `9090`. Catches inverted default or loaded indicators.
- **State:** active · **Status:** ⬜

### TEST-SETTING-REG-REFUSED

- **Proves:** REQ-SETTING-LOAD-WARNINGS
- **Class:** error
- **Layer:** integration
- **Content:** Through a scoped registrar after a folder load, settings are registered against persisted JSON values with wrong type (`"abc"` for boolean → type-mismatch), bad content (`"!!!"` for byte array and `"256 MB"` for limit → deserialization-error), and out-of-range value (`70000` for unsigned integer `1..65535` → out-of-range). Every registration succeeds without throwing, keeps the default value, sets both loaded indicator and default indicator to false, and populates the load warning (including the binary-unit replacement hint `"use 256 MiB"` on the limit). Catches the default indicator wrongly returning true when a damaged persisted value fell back to default, or lost unit hints on late-registered limits.
- **State:** active · **Status:** ⬜

### TEST-SETTING-WARN-KINDS

- **Proves:** REQ-SETTING-LOAD-WARNINGS
- **Class:** collection
- **Layer:** unit
- **Content:** All 12 load warning kinds are constructed as setting-scoped warnings for group `"app"`, setting `"app.port"`, and message `"bad"`, and formatted to text. Every warning formats as `[{Kind}] Setting 'app.port' (group 'app'): bad` and compares by value. Catches missing warning kinds or altered warning text layout.
- **State:** active · **Status:** ⬜

### TEST-SETTING-WARN-GROUPONLY

- **Proves:** REQ-SETTING-LOAD-WARNINGS
- **Class:** absence
- **Layer:** unit
- **Content:** A group-wide load warning (invalid group file syntax, group `"app"`, empty setting name `""`, message `"bad json"`) is formatted to text. It formats as `[InvalidGroupFileSyntax] Group 'app': bad json` without an empty `Setting ''` clause. Catches group-level warnings printing `Setting ''`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-WARN-DAMAGED

- **Proves:** REQ-SETTING-LOAD-WARNINGS
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** A folder containing corrupted, wrong-type, and out-of-range values across two group files is loaded into a settings manager with registered settings. Startup never aborts; every bad value is skipped with its matching load warning, valid neighbor keys in the same object still apply, and untouched settings retain their defaults. Catches a single bad property aborting valid sibling keys or crashing startup.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MANAGER-MODES

- **Proves:** REQ-SETTING-MANAGER
- **Class:** happy
- **Layer:** unit
- **Content:** An in-memory settings manager and a persisting settings manager pointing to an uncreated path under a temporary folder are created, groups and settings (`app.port` vs `app.Port`) are registered, a pending edit is staged on `app.port`, and both managers are disposed twice. The uncreated folder is not created at construction, `app.port` and `app.Port` coexist as distinct case-sensitive entries, dirty state flips true on staging, active loader limits match the starting values, second disposal is a no-op, and calls after disposal are refused. Catches eager folder creation in constructors, case-insensitive setting keys, or double-dispose faults.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MANAGER-REFUSED

- **Proves:** REQ-SETTING-MANAGER
- **Class:** error
- **Layer:** unit
- **Content:** Folder load, full save, merge save, and unset are called on an in-memory settings manager; manager creation is called with starting loader limit `0`; duplicate group `net`, duplicate setting `app.port` in an uncreated group `extra`, and a setting already registered in another manager are registered. All four persistence calls fail with the no-storage-path persistence failure, creation with `0` fails naming the limit range, and the three bad registrations fail without creating group `extra` or mutating existing entries. Catches partial side effects on failed registration or silent no-ops on an in-memory save.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MANAGER-DEPTH

- **Proves:** REQ-SETTING-MANAGER
- **Class:** boundary
- **Layer:** unit
- **Content:** Effective group JSON depth is read on a settings manager with `settings.maxJsonDepth` at its default `64`, at minimum `4`, and at `off`. The reported parser depth is `64`, `4`, and `1,000,000` respectively. Catches `off` reporting `0` to a JSON parser that treats `0` as `64`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MANAGER-ORDER

- **Proves:** REQ-SETTING-MANAGER
- **Class:** collection
- **Layer:** unit
- **Content:** Groups `z` and `a` and settings `z.two`, `a.one`, and `root_flag` (group `""`) are registered, snapshots of all groups, all settings, and group `z` settings are captured, and another setting is registered afterwards. Counts are `3` groups and `3` settings before the fourth registration, all snapshots preserve exact registration order (`["z", "a", ""]` and `[z.two, a.one, root_flag]`), and earlier snapshots do not grow after the fourth registration. Catches hash-order iteration or aliased live lists.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MANAGER-ABSENT

- **Proves:** REQ-SETTING-MANAGER
- **Class:** absence
- **Layer:** unit
- **Content:** Setting lookup, group lookup, and group-settings listing are called for `"unknown"` on a settings manager with zero settings, and storage path and storage layout are inspected on an in-memory manager. Setting and group lookups return absent, group-settings listing returns an empty sequence, and storage path and storage layout are absent on the in-memory manager. Catches failures on unknown group queries.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PRELOAD-APPLY

- **Proves:** REQ-SETTING-PRELOAD
- **Class:** happy
- **Layer:** integration
- **Content:** In a temporary folder, `app.json` holding `{"app.port": 8080}` is loaded before `app.port` is registered; `7000` and then `9000` are preloaded for `app.port`; `app.port` (`1..65535`, default `80`) is registered, and preloading `app.port` again after registration is checked. The second preload overwrites `7000`, registration applies `9000` to both current and pending values with success outcome (overriding the orphaned `8080`), and preloading an already registered setting leaves that registered setting at `9000`. Catches orphaned JSON overriding an explicit preload or preloads mutating already registered settings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PRELOAD-REFUSED

- **Proves:** REQ-SETTING-PRELOAD
- **Class:** error
- **Layer:** unit
- **Content:** Preloading is called with invalid name `"1bad"`, and valid preloads `"wrong"` (string) and `70000` (above `65535`) are queued for unregistered `app.port` and `app.max_port` (`1..65535`, default `80`) before registering both. Invalid name `"1bad"` is refused at preload time; both registrations succeed, keep default `80`, consume the preloads, and report type-mismatch and out-of-range outcomes respectively in their registration results. Catches bad preloads failing during component registration or reporting out-of-range for a type mismatch.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PRELOAD-LATE

- **Proves:** REQ-SETTING-PRELOAD
- **Class:** boundary
- **Layer:** unit
- **Content:** Preloading queues `9000` for `app.port`, registering `app.port` is attempted with invalid UI name `"Bad\nName"` (which fails before binding), and then `app.port` is registered with valid UI name `"Port"`. The failed registration does not consume the preload, so the subsequent valid registration receives `9000`. Catches failed registrations consuming preloaded values prematurely.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PRELOAD-LOAD

- **Proves:** REQ-SETTING-PRELOAD
- **Class:** concurrency
- **Layer:** integration
- **Content:** While a folder load is in progress on a settings manager, a component registers a setting that has a preloaded value `42`. Registration succeeds and applies `42` without hitting the load-in-progress mutation refusal. Catches preload application routing through interactive pending mutators that reject calls during load.
- **State:** active · **Status:** ⬜

### TEST-SETTING-OWNLIM-FIRST

- **Proves:** REQ-SETTING-OWN-LIMITS
- **Class:** happy
- **Layer:** integration
- **Content:** In a temporary folder containing `aaa.json` (`3,000` bytes, alphabetically before `settings.json`) and `settings.json` (`{"settings.maxFileSize": 2048}`), a settings manager opts in to own limits before loading, then loads the folder. `settings.json` is read first regardless of directory order, updating the live file-size ceiling to `2 KiB` immediately so `aaa.json` is skipped with a file-too-large warning naming `2 KiB`. Catches alphabetical directory order reading `aaa.json` under the `64 MiB` startup limit before `settings.json`.
- **State:** active · **Status:** ⬜

### TEST-SETTING-OWNLIM-REFUSED

- **Proves:** REQ-SETTING-OWN-LIMITS
- **Class:** error
- **Layer:** unit
- **Content:** Opting in to own limits is called twice on the same settings manager, called after `settings.maxFileSize` was manually registered, and called with custom defaults containing `0` for `settings.maxJsonDepth`. The first two fail with duplicate-setting refusal without altering live holders, and the `0` default fails validation naming `settings.maxJsonDepth`. Catches partial registration of the five loader limits when one key collides.
- **State:** active · **Status:** ⬜

### TEST-SETTING-OWNLIM-BASIS

- **Proves:** REQ-SETTING-OWN-LIMITS
- **Class:** boundary
- **Layer:** integration
- **Content:** In a temporary folder, a settings manager is created with starting `settings.maxFileSize = 8 MiB` (simulating a one-run command-line ceiling), opts in to own limits passing normal setting defaults (`64 MiB`), applies `16 MiB` to `settings.maxFileSize`, resets to default, and saves. Reset restores `64 MiB` (the passed basis) to both the setting and the live holder, and sparse save omits `settings.json` when all five match that basis. Catches one-run startup ceilings becoming permanent sparse-save defaults when explicit defaults were supplied.
- **State:** active · **Status:** ⬜

### TEST-SETTING-OWNLIM-WARNINGS

- **Proves:** REQ-SETTING-OWN-LIMITS
- **Class:** collection
- **Layer:** integration
- **Content:** A settings manager loads `settings.json` holding `{"settings.maxFileSize": "128 MB", "settings.maxJsonDepth": 2}` before opting in to own limits, and then opts in to own limits. The call registers all `5` settings in group `settings`, keeps their starting defaults, and returns `2` load warnings (deserialization error suggesting `128 MiB` and out-of-range for `2 < 4`). Catches lost conversion warnings when own limits are registered after load.
- **State:** active · **Status:** ⬜

### TEST-SETTING-OWNLIM-OPTIN

- **Proves:** REQ-SETTING-OWN-LIMITS
- **Class:** absence
- **Layer:** unit
- **Content:** A settings manager is created without opting in to own limits. Registered setting count is `0`, group `settings` does not exist, and looking up `settings.maxFileSize` as a setting returns absent while the manager's active loader limits snapshot still reports the `5` defaults. Catches automatic constructor registration polluting short-lived option managers with five extra settings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-OWNLIM-RACE

- **Proves:** REQ-SETTING-OWN-LIMITS
- **Class:** concurrency
- **Layer:** unit
- **Content:** Two threads race opting in to own limits on the same settings manager with different `settings.maxGroupFiles` starting values (`19` vs `73`), and on a second manager one thread races opting in to own limits against another thread registering `settings.maxTextLength` individually. In the first race exactly one call succeeds and both the manager's active limits snapshot and the setting value match the winner; in the second race either all `5` own limits register atomically (`5` settings) or the single registration wins (`1` setting) with zero partial batch leakage or stale live limits. Catches non-atomic multi-key own-limit registration publishing partial state under contention.
- **State:** active · **Status:** ⬜

### TEST-SETTING-OWNLIM-BOUND

- **Proves:** REQ-SETTING-OWN-LIMITS
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** On a settings manager with own limits registered, `settings.maxTextLength` is lowered to `8` and applied, then a `9`-character value text is parsed with the manager's active text-length limit. The live holder and active limits snapshot reflect `8` immediately, and the `9`-character text is refused with a text-too-long validation problem. Catches own-limit settings holding a separate live writer from the one the manager enforces.
- **State:** active · **Status:** ⬜

### TEST-SETTING-BULK-APPLY

- **Proves:** REQ-SETTING-BULK-OPS
- **Class:** happy
- **Layer:** unit
- **Content:** Settings `first`, `second`, and `third` are registered; `third` and `first` are given new pending values; bulk apply runs on all settings, and separately named apply runs with `["third", "first"]` on another manager. Bulk apply returns `["first", "third"]` (registration order), named apply returns `["third", "first"]` (given order), and each raises applied-settings once with that exact list. Catches unordered change lists or per-setting duplicate applied-settings notifications.
- **State:** active · **Status:** ⬜

### TEST-SETTING-BULK-UNKNOWN

- **Proves:** REQ-SETTING-BULK-OPS
- **Class:** error
- **Layer:** unit
- **Content:** With `first` dirty (pending `2`, current `1`), named apply and named reset are called with `["first", "no_such_key"]`, and bulk apply, bulk reset, and reset-all-to-defaults are called while a folder load is active. Named apply and named reset fail naming `no_such_key` while leaving `first` dirty (pending `2`, current `1`), and operations during folder load fail before changing any setting. Catches partial mutation before detecting an unknown setting name.
- **State:** active · **Status:** ⬜

### TEST-SETTING-BULK-DEDUP

- **Proves:** REQ-SETTING-BULK-OPS
- **Class:** boundary
- **Layer:** unit
- **Content:** With `first` dirty, named apply and named reset are called with `["first", "first"]`. `first` appears once in the returned changed list and raises at most one notification. Catches duplicate names firing duplicate notifications or appearing twice in the applied list.
- **State:** active · **Status:** ⬜

### TEST-SETTING-BULK-RESETS

- **Proves:** REQ-SETTING-BULK-OPS
- **Class:** collection
- **Layer:** unit
- **Content:** On settings `a` (default `1`, current `2`, pending `3`), `b` (default `1`, current `2`, pending `1`), and `c` (default `1`, current `1`, pending `1`), bulk reset-changes runs on one manager and reset-all-to-defaults runs on an identical manager. Reset-changes sets `a` pending to `2` and `b` pending to `2` (raising pending-changed for `a` and `b`); reset-all-to-defaults sets all currents and pendings to `1`, raises pending-changed ONLY for `a` (since `b` and `c` pending were already `1`), and raises zero applied-settings notifications. Catches reset-all-to-defaults firing pending-changed when pending was already default or firing applied-settings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-BULK-NOOP

- **Proves:** REQ-SETTING-BULK-OPS
- **Class:** absence
- **Layer:** unit
- **Content:** Bulk apply, named apply `[]`, bulk reset, and reset-all-to-defaults are called when every setting is clean at its default. Apply calls return an empty list, and zero applied-settings or pending-changed notifications fire. Catches empty bulk operations notifying subscribers when nothing changed.
- **State:** active · **Status:** ⬜

### TEST-SETTING-BULK-REENTER

- **Proves:** REQ-SETTING-BULK-OPS
- **Class:** concurrency
- **Layer:** unit
- **Content:** Subscribers on applied-settings and pending-changed read settings, groups, and dirty flags on the settings manager inside their callbacks during bulk apply and bulk reset, and a second pending-changed subscriber fails on the first of two reset settings. Callbacks that query the manager complete without deadlock, and when the first pending-changed subscriber fails on `a`, `b` is already reset in memory while the second notification is not sent and the failure reaches the caller. Catches locks held during bulk event delivery.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SUGGEST-TIERS

- **Proves:** REQ-SETTING-SUGGEST-NAMES
- **Class:** happy
- **Layer:** unit
- **Content:** On a settings manager with `tcp.port`, `tcp.portal`, `tcp.prot`, `udp.port`, and `http.sport_mode`, similarity search runs for `"TCP.PO"` (cap `5`), `"tcp.prto"` (cap `5`), and `"x.port"` (cap `5`). `"TCP.PO"` ranks tier-0 prefixes `["tcp.port", "tcp.portal"]` first in ordinal order; `"tcp.prto"` ranks tier-1 edit-distance matches (`"tcp.port"` distance 2, `"tcp.prot"` distance 2) in ordinal order; `"x.port"` ranks tier-2 tail `"port"` matches in ordinal order `["http.sport_mode", "tcp.port", "tcp.portal", "udp.port"]` without duplicating any name across tiers. Catches case-sensitive prefix checks, unstable tie-breaking, or duplicate candidates across tiers.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SUGGEST-BADMAX

- **Proves:** REQ-SETTING-SUGGEST-NAMES
- **Class:** error
- **Layer:** unit
- **Content:** Similarity search is called with requested maximum `0` and `-5`. Both calls are refused as out-of-range arguments. Catches non-positive maximums accepted or causing capacity underflow.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SUGGEST-DIST

- **Proves:** REQ-SETTING-SUGGEST-NAMES
- **Class:** boundary
- **Layer:** unit
- **Content:** Against registered `abcdefghijkl` (length `12`), similarity search runs for a `12`-character query at edit distance `3` (`12 / 4 == 3`, accepted in tier 1) versus edit distance `4` (rejected from tier 1), and for `"tcp."` (empty segment after the last dot). Distance `3` matches tier 1 while distance `4` does not, and `"tcp."` matches `tcp.*` via tier 0/1 without matching every setting in the manager via an empty tier-2 tail substring. Catches wrong `max(2, len / 4)` boundary or empty tail matching everything in tier 2.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SUGGEST-CAP

- **Proves:** REQ-SETTING-SUGGEST-NAMES
- **Class:** collection
- **Layer:** unit
- **Content:** On a settings manager with `a.p3`, `a.p1`, `a.p2`, and `a.p4`, similarity search runs for `"a.p"` with cap `2` and on an empty manager with cap `5`. The first returns `["a.p1", "a.p2"]` (capped at `2` after ordinal sort) and the empty manager returns `[]`. Catches capping before sorting instead of after sorting.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SUGGEST-NONE

- **Proves:** REQ-SETTING-SUGGEST-NAMES
- **Class:** absence
- **Layer:** unit
- **Content:** On a settings manager with `tcp.port` and `udp.timeout`, similarity search runs for `"completely.unrelated_key"` with cap `5`. It returns an empty list `[]`. Catches distant candidates leaking past the row-minimum early exit.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOAD-GROUPS

- **Proves:** REQ-SETTING-LOAD
- **Class:** happy
- **Layer:** integration
- **Content:** In a temporary folder holding `default.json` (`{"root_flag": true}`) and `net.json` (`{"net.port": 9090, "future.key": [1, 2]}`), a settings manager with `root_flag` (group `""`) and `net.port` (group `"net"`, with an unapplied pending edit `7777`) loads the folder while another reader handle holds `net.json` open for shared reading. `root_flag` becomes `true`, `net.port` sets both current and pending values to `9090` (clearing dirty and discarding `7777`) with zero pending-changed and zero applied-settings notifications, `future.key` is kept as an orphan in `"net"`, loaded-key queries report `("", "root_flag")`, `("net", "net.port")`, and `("net", "future.key")` as loaded (and `("net", "missing")` as not loaded), and zero warnings are returned. Catches wrong `default.json` → `""` mapping, exclusive read locks blocking concurrent readers, loaded values leaving stale pending edits or firing change notifications, or missing loaded-key tracking.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOAD-IOFAIL

- **Proves:** REQ-SETTING-LOAD
- **Class:** error
- **Layer:** integration
- **Content:** Folder load is called while an exclusively locked group file sits in the temporary folder, and a second concurrent folder load is called while a first load is active. The locked-file load aborts with an I/O persistence failure (still recording any files read before the error), and the overlapping load is refused without clearing the first load's state. Catches overlapping loads corrupting loaded-key records or real I/O errors swallowed as syntax warnings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOAD-NULLKEY

- **Proves:** REQ-SETTING-LOAD
- **Class:** boundary
- **Layer:** integration
- **Content:** In a temporary folder, `app.json` holds `{"app.greeting": null, "orphan.null": null}` where `app.greeting` is registered (string, default `"Hello"`) and `orphan.null` is unregistered; folder load runs twice (the second time after removing `orphan.null` from `app.json`). On the first load `app.greeting` stays `"Hello"` with zero warnings, `("app", "app.greeting")` and `("app", "orphan.null")` both report as loaded, and `orphan.null` is preserved as an orphan with a `null` JSON payload; on the second load `("app", "orphan.null")` is cleared from loaded keys. Catches explicit JSON `null` on a registered setting raising type-mismatch or stale loaded keys surviving across loads.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOAD-SIBLINGS

- **Proves:** REQ-SETTING-LOAD
- **Class:** collection
- **Layer:** integration
- **Content:** In a temporary folder, `app.json` holds valid `"app.ok": 42`, wrong-type `"app.bad_type": "no"`, bad-base64 `"app.bad_bytes": "!!!"`, out-of-range `"app.bad_range": -1`, and `"net.misplaced": 1` (registered in group `"net"` instead of `"app"`), while `net.json` holds `"net.misplaced": 9`. Folder load applies `app.ok = 42` and `net.misplaced = 9` from `net.json` regardless of file enumeration order, leaves the three invalid `app.*` keys at their defaults, keeps `app.json`'s `"net.misplaced": 1` as an orphan of `"app"` so a later save does not lose it, and returns `4` load warnings (type-mismatch, deserialization-error, out-of-range, wrong-group-file). Catches wrong-group keys overwriting the right group file or being dropped on save.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOAD-MISSING

- **Proves:** REQ-SETTING-LOAD
- **Class:** absence
- **Layer:** integration
- **Content:** Folder load runs on a temporary folder path that does not exist yet, and on an existing temporary folder with zero `.json` files. Both calls succeed without creating the folder and return `0` warnings. Catches first-run startup failing when the settings directory has not been created yet.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOAD-LATE

- **Proves:** REQ-SETTING-LOAD
- **Class:** concurrency
- **Layer:** integration
- **Content:** While folder load is converting a large `app.json` outside the registry lock, a concurrent thread registers unsigned integer `app.late_port` in group `"app"`. Once the load finishes, `app.late_port` holds its stored value from `app.json` (not the default) and no duplicate orphan remains for `app.late_port`. Catches the window between key resolution and value commit dropping stored values for concurrently registered settings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOAD-NOLOCK

- **Proves:** REQ-SETTING-LOAD
- **Class:** concurrency
- **Layer:** integration
- **Content:** In a temporary folder containing `g.json` (`{"g.x": 4}`), another handle holds `.settings.lock` open with an exclusive lock while a settings manager runs folder load. Folder load completes immediately without waiting or failing, returns zero warnings, and loads `g.x == 4`. Catches folder load acquiring the writer folder lock and blocking or timing out behind concurrent writers.
- **State:** active · **Status:** ⬜

### TEST-SETTING-LOAD-FAULTS

- **Proves:** REQ-SETTING-LOAD
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** A temporary folder contains `BadUpper.json` (invalid group name), `default.json` containing `[1, 2, 3]` (invalid group file shape), `syntax.json` containing `{bad` (invalid JSON syntax), `dup.json` containing `{"dup.a": 1, "dup.a": 2}` (duplicate property syntax error), `lone.json` containing `{"\ud800": true}` (undecodable lone-surrogate property name), and `good.json` containing `{"good.v": 7}`. Folder load skips all five bad files with their exact warning kinds and safe file labels (never full host paths) and still loads `good.v == 7`. Catches duplicate JSON keys, undecodable property names, or non-object JSON roots aborting healthy group files.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-SPARSE

- **Proves:** REQ-SETTING-SAVE
- **Class:** happy
- **Layer:** integration
- **Content:** In a temporary folder, a settings manager registers `root_k` (group `""`, default `"a"`), `app.k1` (default `1`), and `app.k2` (default `2`), changes `root_k` to `"b"` and `app.k1` to `9`, loads an unregistered orphan in `plugin.json`, and saves. `default.json` holds indented UTF-8 JSON without BOM containing only `"root_k": "b"`, `app.json` contains only `"app.k1": 9` (omitting default `app.k2`), `plugin.json` keeps the orphan, `.settings-owned` lists `default.json`, `app.json`, and `plugin.json`, and `.settings.lock` stays in the folder. Catches BOM emission, unindented JSON, default values written to sparse files, or deleted lock files.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-PREFLIGHT

- **Proves:** REQ-SETTING-SAVE
- **Class:** error
- **Layer:** integration
- **Content:** After a valid save of `app.json` and `old.json`, `old.json` (now stale because its setting returned to default) or `app.json` (about to be replaced) is replaced on disk with malformed JSON `{broken`, an oversized file above `settings.maxFileSize`, an oversized `.settings-owned` manifest, or an exclusively locked unreadable `.settings-owned` manifest, and full save runs. Every save fails closed with a persistence failure before modifying, writing, or deleting any group file on disk, leaving the user's damaged file intact for recovery. Catches full save blindly overwriting or deleting a hand-edited file that had a syntax error or hit a loader limit, or writing groups when the manifest cannot be read.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-PARTIAL

- **Proves:** REQ-SETTING-SAVE
- **Class:** boundary
- **Layer:** integration
- **Content:** A temporary folder holds `a.json`, `b.json`, and `c.json`; a settings manager with `settings.maxGroupFiles = 2` loads the folder (producing a too-many-group-files warning and leaving one group unread), modifies a setting in the unread group, and calls full save; separately, a manager that previously loaded `features.json` under `settings.maxGroupFiles = 2` reloads after `settings.maxGroupFiles` drops to `1` (so `features.json` is skipped on reload) and calls full save. In both cases full save refuses with a persistence failure naming the unread file and `settings.maxGroupFiles` without overwriting the unread group file, whereas merging that single key still succeeds safely and preserves untouched keys. Catches full save destroying unread group files after a `settings.maxGroupFiles` truncation on first load or reload.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-NEWGROUP

- **Proves:** REQ-SETTING-SAVE
- **Class:** boundary
- **Layer:** integration
- **Content:** In a temporary folder holding `settings.json` (`{"settings.maxGroupFiles": 1}`) and `skip.json` (`{"sibling": null}`), a settings manager opts in to own limits, registers a setting in a brand-new group `features`, loads (hitting the cutoff so `skip.json` stays unread), sets `features` to `1` and calls full save, then updates `features` to `2` and calls full save again. Both full saves succeed, writing `features.json` with `1` then `2`, while `skip.json` remains byte-for-byte untouched on disk. Catches incomplete-load protection blocking full saves of newly created groups or forgetting newly saved groups on the second save.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-STALE

- **Proves:** REQ-SETTING-SAVE
- **Class:** collection
- **Layer:** integration
- **Content:** Manager A saves `app.json` and `net.json`, then Process B creates `other.json` and adds `other.json` to `.settings-owned` after Manager A's load; Manager A resets `app` to defaults and saves; separately, a refused orphan in `app.json` whose setting was later registered and fixed by the user is saved, and a fresh Manager C that never called folder load saves another group in a folder containing owned `app.json` and unlisted `sidecar.json`. Manager A deletes stale `app.json` (listed in `.settings-owned` and seen by Manager A), keeps `net.json`, does NOT delete `other.json` (unseen by Manager A) and preserves `other.json` in `.settings-owned`, writes the user's fixed setting value rather than the stale refused orphan, and Manager C deletes owned `app.json` while leaving unlisted `sidecar.json` intact. Catches deleting another process's newly created group file, resurrected refused orphans overwriting corrected values, or never-loaded managers leaving stale owned files behind.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-EMPTYGRP

- **Proves:** REQ-SETTING-SAVE
- **Class:** absence
- **Layer:** integration
- **Content:** A settings manager with all registered settings at their defaults and zero orphans saves to a fresh temporary folder. The folder, `.settings.lock`, and an empty `.settings-owned` exist, and zero `*.json` group files are written. Catches empty `{}` group files written when every setting has its default value.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-ATOMIC

- **Proves:** REQ-SETTING-SAVE
- **Class:** concurrency
- **Layer:** integration
- **Content:** While one reader holds `app.json` open with shared read and delete access in a temporary folder, four writer threads repeatedly modify and save `app.json` across two settings managers sharing the folder. Every save succeeds without access-denied failures (even on Windows while the reader handle is open), every concurrent folder load sees either the complete old JSON or complete new JSON (never a half-written file), and zero `*.tmp` files remain afterwards. Catches file replacement failing on Windows against open shared-delete readers or non-atomic direct writes.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-LOAD

- **Proves:** REQ-SETTING-SAVE
- **Class:** concurrency
- **Layer:** integration
- **Content:** While a folder load is active on a settings manager over a temporary folder containing `app.json`, another thread calls full save on the same manager. Full save is refused before writing or deleting any group file, and `app.json` on disk stays unchanged. Catches full save snapshotting half-loaded settings or clobbering files mid-load.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-SNAPSHOT

- **Proves:** REQ-SETTING-SAVE, REQ-SETTING-CONCURRENCY
- **Class:** concurrency
- **Layer:** integration
- **Content:** In a temporary folder, a settings manager registers `app.left` and `app.right` in group `pair` (default `-1`); one thread continuously toggles both pending values together between `0` and `1` and calls bulk apply while another thread calls full save `40` times and reads `pair.json` after each save. Every saved `pair.json` records `app.left == app.right`, never splitting a single bulk apply across two values. Catches full save snapshotting setting values without synchronizing against bulk apply.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SAVE-FOREIGN

- **Proves:** REQ-SETTING-SAVE
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** A temporary folder contains foreign `notes.json` (not in `.settings-owned`), foreign `notes.json.tmp`, an interrupted-save leftover `app.json.0123456789abcdef0123456789abcdef.tmp`, an uppercase `app.json.0123456789ABCDEF0123456789ABCDEF.tmp`, and a tampered `.settings-owned` containing `../outside.json` and `sub/nested.json`; full save runs. `app.json.<32-lower-hex>.tmp` is deleted, while `notes.json`, `notes.json.tmp`, the uppercase `.tmp`, and `../outside.json` all survive untouched. Catches manifest path-traversal deletion outside the folder or wildcard `*.json`/`*.tmp` cleanup destroying user files.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MERGE-KEYS

- **Proves:** REQ-SETTING-MERGE-SAVE
- **Class:** happy
- **Layer:** integration
- **Content:** Manager A and Manager B open the same temporary folder; Manager A stages, applies, and merges `["app.alpha"]` while Manager B stages, applies, and merges `["app.beta"]`, and Manager A also updates an orphan `"app.orphan"` and merges it. `app.json` on disk holds all three keys (`app.alpha`, `app.beta`, `app.orphan`), and `.settings-owned` lists `app.json`. Catches merge save overwriting keys written by another process since load.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MERGE-REFUSED

- **Proves:** REQ-SETTING-MERGE-SAVE
- **Class:** error
- **Layer:** integration
- **Content:** Merge save is called with `["app.alpha", "neither_registered_nor_orphan"]` on a temporary folder, on a folder whose lock open fails with a non-contention I/O error (invalid path or directory occupying the lock file path), and on a folder where a directory occupies the target group file `app.json` (testing both full save and merge save). The unknown-name call fails before creating the folder or touching any file, the non-contention I/O error fails immediately without waiting for `settings.folderLockTimeout`, and saving onto an occupied group directory fails with a persistence failure while cleaning up any temporary file so zero `*.tmp` files remain. Catches partial writes before name validation, retrying permanent disk or path errors until timeout, or orphaned `.tmp` files after a failed replace.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MERGE-EMPTY

- **Proves:** REQ-SETTING-MERGE-SAVE
- **Class:** boundary
- **Layer:** integration
- **Content:** `app.json` holds only `"app.alpha": 99`; `app.alpha` is reset to its default `0` and merge save runs for `["app.alpha"]`. `app.alpha` is removed from `app.json`, leaving the object empty, so `app.json` itself is deleted from disk and removed from `.settings-owned`. Catches empty `{}` files stranded on disk after merging a reset setting.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MERGE-MULTI

- **Proves:** REQ-SETTING-MERGE-SAVE
- **Class:** collection
- **Layer:** integration
- **Content:** Merge save runs for `["a.k", "a.k", "b.k"]` where `a.json` is valid and `b.json` on disk contains malformed JSON `{bad`. Duplicate `"a.k"` is processed once, `a.json` is merged and recorded in `.settings-owned` and known files, and the call stops at `b.json` with a JSON persistence failure while leaving `b.json` untouched on disk. Catches lost ownership tracking for groups committed before a multi-group merge error.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MERGE-NOOP

- **Proves:** REQ-SETTING-MERGE-SAVE
- **Class:** absence
- **Layer:** integration
- **Content:** On an uncreated temporary folder path (and on an existing folder where `app.json` does not contain `app.alpha`), synchronous and asynchronous merge saves are called for `["app.alpha"]` while `app.alpha` is at its non-explicit default. Both return cleanly without creating the folder, `.settings.lock`, or `.settings-owned`. Catches no-op default removals creating empty settings folders and lock files as a side effect.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MERGE-CANCEL

- **Proves:** REQ-SETTING-MERGE-SAVE
- **Class:** concurrency
- **Layer:** integration
- **Content:** While an exclusive holder keeps `.settings.lock` open in a temporary folder, an asynchronous merge save is started with cancellation triggered after `30 ms` (well below the `2 s` timeout); separately, without cancellation, the setting value is mutated in memory while an asynchronous merge save waits `40 ms` for the lock. The canceled call aborts with cancellation and writes nothing; the uncanceled call writes the snapshot value captured when the merge save started rather than the later concurrent edit. Catches blocking thread waits ignoring cancellation or inconsistent mid-wait value snapshots.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MERGE-PARALLEL

- **Proves:** REQ-SETTING-MERGE-SAVE, REQ-SETTING-SAVE
- **Class:** concurrency
- **Layer:** integration
- **Content:** Eight independent settings managers on eight threads concurrently merge `10` rounds of disjoint keys `g.k0`..`g.k7` into `g.json` under the folder lock, and on a second folder one manager runs eight parallel merge saves across eight distinct groups `g0`..`g7` followed by resetting all eight to default and calling full save. In the first folder `g.json` retains all `8` final keys with zero `.tmp` leftovers; in the second folder full save removes all `8` group files because every parallel merge save recorded its group as known. Catches lost updates under multi-writer lock contention or lost known-file records during concurrent merge saves.
- **State:** active · **Status:** ⬜

### TEST-SETTING-MERGE-BADFILE

- **Proves:** REQ-SETTING-MERGE-SAVE
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** `app.json` on disk has duplicate keys `{"a": 1, "a": 2}`, a non-object root `[1]`, or nesting above `settings.maxJsonDepth`, or `.settings-owned` exceeds `settings.maxFileSize` or is exclusively locked and unreadable, and merge save runs for `["app.ok"]`. Every call fails closed with a persistence failure (naming `settings.maxJsonDepth` on the deep file and `settings.maxFileSize` on the oversized manifest) before writing any group file and leaves `app.json` byte-for-byte unchanged. Catches merge clobbering damaged or limit-exceeding files or ignoring an unreadable ownership manifest.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ORPHAN-SORTED

- **Proves:** REQ-SETTING-ORPHAN-EDIT
- **Class:** happy
- **Layer:** integration
- **Content:** Orphans `"z.b"`, `"z.a"` in `z.json` and `"b_root"`, `"a_root"` in `default.json` are loaded, orphaned entries are read, and `"z.a"` is updated to `{"k": 2}` followed by merging `["z.a"]`. Orphaned entries return `[("", "a_root"), ("", "b_root"), ("z", "z.a"), ("z", "z.b")]` in exact ordinal `(group, name)` order, and updating returns success and persists `{"k": 2}` on merge. Catches unsorted hash-order orphan snapshots.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ORPHAN-REFUSED

- **Proves:** REQ-SETTING-ORPHAN-EDIT
- **Class:** error
- **Layer:** unit
- **Content:** Orphan-value replacement is called for a registered setting name, an unknown name, and an undefined JSON value. All three report no change without adding or modifying any orphan or setting. Catches orphan replacement fabricating new orphans or mutating registered settings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ORPHAN-DEPTH

- **Proves:** REQ-SETTING-ORPHAN-EDIT
- **Class:** boundary
- **Layer:** integration
- **Content:** With `settings.maxJsonDepth = 4`, an existing orphan is updated with an array nested `3` levels deep (`settings.maxJsonDepth - 1`) versus `4` levels deep (`settings.maxJsonDepth`). Depth `3` succeeds (so the enclosing group object reaches total depth `4` on disk), whereas depth `4` is refused leaving the previous orphan untouched. Catches allowing an orphan value at `settings.maxJsonDepth` whose saved group file (`depth + 1`) later fails load and save.
- **State:** active · **Status:** ⬜

### TEST-SETTING-ORPHAN-NULLVAL

- **Proves:** REQ-SETTING-ORPHAN-EDIT
- **Class:** absence
- **Layer:** integration
- **Content:** An existing orphan is updated to explicit JSON `null`, read through orphaned entries, and written with merge save. Updating succeeds, orphaned entries report a cloned JSON `null` payload, and merge save keeps `"orphan.key": null` in the group file (distinct from key removal). Catches explicit JSON `null` treated as orphan deletion.
- **State:** active · **Status:** ⬜

### TEST-SETTING-UNSET-APPLIED

- **Proves:** REQ-SETTING-UNSET
- **Class:** happy
- **Layer:** integration
- **Content:** In a temporary folder, `app.port` (default `80`) has applied `8080` and pending `9090`, and `app.json` holds `{"app.port": 8080}`; unsetting `"app.port"` runs. Unset reports removal, `app.json` is deleted on disk (since it became empty), `app.port` returns to current `80` and pending `80`, and applied-settings `["app.port"]` fires before pending-changed `"app.port"`. Catches unset leaving pending values dirty, firing events in reverse order, or skipping applied-settings on an explicit inherited default.
- **State:** active · **Status:** ⬜

### TEST-SETTING-UNSET-FAILS

- **Proves:** REQ-SETTING-UNSET
- **Class:** error
- **Layer:** integration
- **Content:** Unsetting `"app.port"` is called on an in-memory settings manager, while a folder load is active, and when `app.json` on disk is locked or malformed while `app.port` holds `8080` in memory. All calls fail (no-storage-path, load-in-progress, or persistence failure), and on the disk failure `app.port` in memory remains `8080` (because disk is updated before memory). Catches unset resetting in-memory state before a failed disk write.
- **State:** active · **Status:** ⬜

### TEST-SETTING-UNSET-ORPHAN

- **Proves:** REQ-SETTING-UNSET
- **Class:** boundary
- **Layer:** integration
- **Content:** `plugin.json` holds `{"plugin.a": 1, "plugin.b": 2}` loaded as two orphans; unsetting `"plugin.a"` runs. Unset reports removal, `plugin.json` keeps `"plugin.b": 2` without `"plugin.a"`, orphan count drops to `1`, and zero applied-settings or pending-changed notifications fire. Catches unset failing on unregistered orphans.
- **State:** active · **Status:** ⬜

### TEST-SETTING-UNSET-GROUP

- **Proves:** REQ-SETTING-UNSET
- **Class:** boundary
- **Layer:** integration
- **Content:** In a temporary folder containing an imported `features.json` (`{"app.enabled": true}`) and no ownership manifest, a settings manager registers `"app.enabled"` with explicit group `"features"` (differing from its `"app."` name prefix), loads `features.json`, and calls unset on `"app.enabled"`. Load reads `true` without creating a manifest, and unset returns removal and deletes `features.json` because the explicit group determines the target file even without a prior manifest. Catches deriving the unset target file from the setting-name prefix or failing to delete an emptied imported group file.
- **State:** active · **Status:** ⬜

### TEST-SETTING-UNSET-MISSING

- **Proves:** REQ-SETTING-UNSET
- **Class:** absence
- **Layer:** integration
- **Content:** On an uncreated temporary folder path, unsetting `"unknown.key"` is called on a settings manager that has neither registered nor orphaned `"unknown.key"`. It reports that nothing existed without creating the folder, `.settings.lock`, or `.settings-owned`. Catches unset throwing on unknown keys or creating empty folders.
- **State:** active · **Status:** ⬜

### TEST-SETTING-UNSET-DEFAULT

- **Proves:** REQ-SETTING-UNSET
- **Class:** absence
- **Layer:** integration
- **Content:** In a temporary folder containing only `other.json` (`{"other.x": 1}`), a settings manager registers `"g.x"` (default `1`, clean and unstored on disk) and calls unset on `"g.x"`. Unset reports success (the setting is registered), raises zero applied-settings and zero pending-changed notifications, and creates neither `.settings.lock` nor `.settings-owned`. Catches unsetting an unstored default setting emitting spurious applied notifications or creating bookkeeping files.
- **State:** active · **Status:** ⬜

### TEST-SETTING-CONCUR-STRESS

- **Proves:** REQ-SETTING-CONCURRENCY
- **Class:** happy
- **Layer:** integration
- **Content:** Across 200 iterations on a temporary folder, 8 threads concurrently register new settings, look up settings, list groups, run similarity searches, stage pending values, apply changes, and reset pending changes, while a persistence thread alternates merge saves and folder loads (catching expected load-in-progress refusals on concurrent mutators). Zero deadlocks, panics, corrupt JSON files, or torn setting snapshots occur. Catches lock-order inversions between the registry lock, per-setting write lock, and folder lock.
- **State:** active · **Status:** ⬜

### TEST-SETTING-CONCUR-CALLBACK

- **Proves:** REQ-SETTING-CONCURRENCY
- **Class:** concurrency
- **Layer:** unit
- **Content:** Handlers subscribed to applied-settings and pending-changed coordinate with another thread that reads and registers settings on the same settings manager during bulk apply, reset-all-to-defaults, and unset. Every cross-thread callback completes without blocking on the manager registry lock. Catches holding the registry lock across event notifications (which deadlocks non-reentrant locks and cross-thread joins).
- **State:** active · **Status:** ⬜

### TEST-SETTING-CONCUR-CALLER

- **Proves:** REQ-SETTING-CONCURRENCY
- **Class:** concurrency
- **Layer:** integration
- **Content:** On a settings manager, a slow caller-supplied name sequence pauses mid-iteration during named bulk apply, named bulk reset, and merge save, and on a second manager a late limit registration decodes an orphaned JSON value using a custom limit unit that pauses during parsing while another thread reads settings from the manager. In all four operations concurrent registry lookups complete immediately without blocking on the paused caller code. Catches holding the manager registry lock while iterating caller collections or invoking custom unit parsers.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FACTORY-RESOLVE

- **Proves:** REQ-SETTING-FACTORY-PATH
- **Class:** happy
- **Layer:** unit
- **Content:** Using a storage layout for `Alpha` reserving `logs`, storage paths and persisting managers are created with explicit relative base `"rel/base"` and no profile, with `"rel/base"` and profile `"application"`, with `"rel/base"` and a `130`-character profile name (`"Profile_"` followed by `122` `'a'` characters), and with custom starting loader limits. They resolve `"rel/base"` (kept relative, not forced absolute), `"rel/base/application"` (syntax-only check allows `"application"`), and `"rel/base/<100-lower>~<16-lower-hex>"`, and the created manager carries the resolved path, storage layout, and custom loader limits. Catches path resolution rejecting `"application"`, failing to map long profile names, or forcing relative test paths to the current working directory.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FACTORY-REFUSED

- **Proves:** REQ-SETTING-FACTORY-PATH
- **Class:** error
- **Layer:** unit
- **Content:** Path resolution and factory creation are called with profile names `" leading"`, `"trailing."`, `"CON"`, a `257`-character name, and starting loader limits containing `0`. Profile syntax failures are refused with `"Profile name '...': <rule>."` (including `"Profile name 'CON': CON is reserved by the operating system."`) and the `0` limit fails validation. Catches unvalidated or OS-reserved device profile names reaching path joining.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FACTORY-DEFAULTS

- **Proves:** REQ-SETTING-FACTORY-PATH
- **Class:** absence
- **Layer:** unit
- **Content:** Path resolution and factory creation are called for storage layout `Alpha` while omitting the explicit base path, omitting the profile name (or passing `""`), and omitting starting loader limits. The resolved path is the platform application-data folder plus `Alpha` (absolute, with no trailing profile segment when profile name is omitted or empty) and the manager starts with the `5` default loader limits. Catches empty profile names failing validation or wrong platform default base folder.
- **State:** active · **Status:** ⬜

### TEST-SETTING-FACTORY-TRAVERSE

- **Proves:** REQ-SETTING-FACTORY-PATH
- **Class:** trust-boundary
- **Layer:** unit
- **Content:** Path resolution is called with explicit base `"/safe/base"` and hostile profile names `".."`, `"../escape"`, `"..\\escape"`, `"/abs"`, and `"nul\0"`. Every call is refused before returning a path. Catches path-traversal escapes out of the settings base folder through profile names.
- **State:** active · **Status:** ⬜

### TEST-SETTING-REFCONFIG-LOAD

- **Proves:** REQ-SETTING-REFERENCED-CONFIG
- **Class:** happy
- **Layer:** integration
- **Content:** On both a mutable settings manager and its read-only view over a temporary storage folder containing `sub/signals.json`, string setting `"can.config_file"` is set to `"sub/signals.json"` and referenced-configuration loading runs. Both calls succeed with the deserialized configuration object and zero warnings. Catches referenced-configuration loading failing on read-only manager views or relative paths inside the storage folder.
- **State:** active · **Status:** ⬜

### TEST-SETTING-REFCONFIG-WARN

- **Proves:** REQ-SETTING-REFERENCED-CONFIG
- **Class:** error
- **Layer:** integration
- **Content:** On a settings manager over a temporary folder, `"can.sub.config_file"` points successively to `"missing.json"`, a file containing `null`, a file containing `{bad`, and a file exceeding the manager's live `settings.maxFileSize`. Every call returns absent without throwing and returns an external-config-unavailable load warning with group `"can.sub"` and setting `"can.sub.config_file"` whose message names only `"missing.json"` or the safe file label (and `settings.maxFileSize` on the oversized file). Catches bad external config paths crashing component registration or attributing multi-dot setting names to the wrong group.
- **State:** active · **Status:** ⬜

### TEST-SETTING-REFCONFIG-GROUP

- **Proves:** REQ-SETTING-REFERENCED-CONFIG
- **Class:** boundary
- **Layer:** integration
- **Content:** Referenced-configuration loading fails on a top-level setting `"config_file"` (no dot in name) pointing to `"missing.json"` on an in-memory settings manager (which resolves relative to the application base directory). It returns absent with an external-config-unavailable warning whose group falls back to `"config_file"` and setting is `"config_file"`. Catches index-out-of-range when deriving group name from a dotless setting key or failing on an in-memory manager.
- **State:** active · **Status:** ⬜

### TEST-SETTING-REFCONFIG-EMPTY

- **Proves:** REQ-SETTING-REFERENCED-CONFIG
- **Class:** absence
- **Layer:** unit
- **Content:** Referenced-configuration loading is called for `"can.config_file"` when its value is `""`, when its value is `"   \t "` (whitespace), when `"can.config_file"` is unregistered, and when `"can.config_file"` is registered as unsigned integer instead of string. Every call returns absent with zero warnings (silent absence, not a warning). Catches unconfigured empty string settings emitting spurious startup warnings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-REFCONFIG-ESCAPE

- **Proves:** REQ-SETTING-REFERENCED-CONFIG
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** `"can.config_file"` is set by untrusted user input to `"../secret.json"` and to an absolute path outside the temporary storage folder, and referenced-configuration loading runs. Both calls return absent before opening the target file and emit an external-config-unavailable warning naming only `"secret.json"` without echoing the host base path. Catches arbitrary file reads via user-editable configuration-file settings.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILES-LIFECYCLE

- **Proves:** REQ-SETTING-PROFILES
- **Class:** happy
- **Layer:** integration
- **Content:** In a fresh temporary base folder with a storage layout reserving `logs` (and lock `.alpha.lock`), the default profile `"default"` is created, populated with `app.json` and `sub/extra.json` while `.alpha.lock` is held open exclusively, copied from `"DEFAULT"` to `"Work"`, created as a `130`-character mapped profile `"LongProfile_"` + `118` `'a'` characters, renamed `"Work"` → `"work"` (case-only direct rename), renamed `"LongProfile_..."` → `"longprofile_..."` (case-only mapped rename keeping the same storage folder while updating its `.name` sidecar), and `"work"` → `"Team A"`, and then `"default"` is deleted. Existence checks match ignoring case, copying `"DEFAULT"` while `.alpha.lock` is locked succeeds and copies `app.json` and `sub/extra.json` while omitting `.alpha.lock`, both case-only renames update the listed spelling on case-insensitive and case-sensitive filesystems, `"Team A"` moves cleanly, and deleting `"default"` removes its folder and any `.name` sidecar. Catches lock-file copy failures on active profiles or broken case-only renames on Windows or macOS.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILES-REFUSED

- **Proves:** REQ-SETTING-PROFILES
- **Class:** error
- **Layer:** integration
- **Content:** Against a temporary base folder with existing profiles `"Alpha"` and `"Beta"`, profile creation is called with invalid `"bad/name"`, reserved `"application"`, missing copy source `"Ghost"`, and duplicate `"ALPHA"`; profile rename is called on missing `"Ghost"` and from `"Alpha"` to existing `"Beta"`; existence check is called with `"bad/name"`. Existence check returns absent without throwing, and every invalid mutation is refused with the exact reference message (`"Profile name 'bad/name': ..."`, `"Profile name 'application': application is reserved."`, `"Profile 'Ghost' does not exist."`, `"Profile 'ALPHA' already exists."`, `"Profile 'Beta' already exists."`). Catches case-only duplicates slipping past creation or altered refusal wording.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILES-LAST

- **Proves:** REQ-SETTING-PROFILES
- **Class:** boundary
- **Layer:** integration
- **Content:** In a temporary base folder containing only one listable profile `"Alpha"` (plus reserved folder `"application"` and hidden folder `".git"`), deleting `"alpha"` runs. It is refused with `"Profile 'Alpha' is the last profile and cannot be deleted."` (using the profile's stored spelling), `"Alpha"` remains listed with its files intact, and zero `.work-*` folders remain. Catches reserved or hidden folders miscounted as listable profiles allowing the last real profile to be deleted.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILES-LIST

- **Proves:** REQ-SETTING-PROFILES
- **Class:** collection
- **Layer:** integration
- **Content:** In a temporary base folder, profiles `"zeta"`, `"Alpha"`, `"beta"`, and a `150`-character mapped profile starting with `"gamma"` are created externally and via profile creation, and listing runs before and after removing `"beta"` on disk. Listing reflects external disk changes immediately (no stale cache) and returns `["Alpha", "beta", "gamma…", "zeta"]` sorted case-insensitively with deterministic ordinal tie-break. Catches cached profile lists or locale-dependent sorting.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILES-NOBASE

- **Proves:** REQ-SETTING-PROFILES
- **Class:** absence
- **Layer:** integration
- **Content:** On an uncreated temporary base folder path, profile listing, checking existence of `"default"`, renaming `"a"` to `"b"`, deleting `"a"`, and creating `"a"` copied from `"b"` run before creating empty `"default"`. Before creation listing returns `[]`, existence returns absent, and rename, delete, and copy-create all fail (`"Profile '...' does not exist."`) without creating the base folder or `.profiles.lock`; creating empty `"default"` then creates the base folder, `.profiles.lock`, and `default/`. Catches read, delete, or rename calls creating empty settings directories.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILES-RACE

- **Proves:** REQ-SETTING-PROFILES
- **Class:** concurrency
- **Layer:** integration
- **Content:** In a temporary base folder holding exactly two profiles `"P1"` and `"P2"`, two threads concurrently delete `"P1"` and `"P2"`, while in a second folder four threads concurrently create empty `"Shared"`. At most one delete succeeds so at least one profile (`"P1"` or `"P2"`) survives in profile listing, and exactly one create of `"Shared"` succeeds while the other three fail with `"Profile 'Shared' already exists."` with zero `.work-*` folders left behind. Catches TOCTOU deletion of both last profiles or half-created profile races.
- **State:** active · **Status:** ⬜

### TEST-SETTING-PROFILES-FOREIGN

- **Proves:** REQ-SETTING-PROFILES
- **Class:** trust-boundary
- **Layer:** integration
- **Content:** A temporary base folder contains valid profile `"default"`, reserved `"application"`, reserved `"LOGS"`, hidden `".work-leftover"`, hidden `".git"`, invalid-syntax folder `"bad$folder"`, and a mapped folder `"con~88fb5d505f2c5b63"` whose `.name` sidecar is missing or tampered to say `"Other"`. Profile listing returns ONLY `["default"]`, ignoring hidden, reserved, invalid-syntax, and unverified mapped folders. Catches sidecar-less or spoofed mapped folders or `.work-` leftovers appearing as user profiles.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SCENARIO-LAYOUT

- **Proves:** REQ-SETTING-LAYOUT, REQ-SETTING-FACTORY-PATH, REQ-SETTING-MANAGER
- **Class:** happy
- **Layer:** integration
- **Content:** Following Usage scenario 1, an application builds one storage layout (`"Alpha"`, `["logs", "cache"]`, `".alpha.lock"`, `".alpha-owned"`), resolves both the `"application"` scope path and the `"default"` profile path under a temporary base folder, opens settings managers on both, and verifies that invalid bookkeeping names (`"alpha.lock"`, `".alpha.json"`) and path-traversal profile names (`"../x"`) are refused at the boundary. Both valid managers open cleanly with their expected paths and layout, and every misuse is rejected before touching disk. Catches a broken end-to-end startup path setup.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SCENARIO-QUICKSTART

- **Proves:** REQ-SETTING-STANDALONE, REQ-SETTING-DECLARE, REQ-SETTING-TEXT-CODEC, REQ-SETTING-BULK-OPS, REQ-SETTING-SAVE, REQ-SETTING-LOAD
- **Class:** happy
- **Layer:** integration
- **Content:** Following Usage scenario 2 (the package Quickstart), a first settings manager in a temporary folder with layout `"Alpha"` registers `"app.greeting"` (`"Hello"`) and limit `"app.maxEntrySize"` (`128 MiB`), loads, stages `"Hi"` and parsed `"256 MiB"`, applies, saves, and disposes; a second manager registers the same definitions, loads, and prints the greeting, formatted limit, live ceiling, and sorted folder file names. Output is `"Hi"`, `"256 MiB"`, `268,435,456`, and files `[".alpha-owned", ".alpha.lock", "app.json"]`. Catches any end-to-end regression in the documented Quickstart workflow.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SCENARIO-HOTLOOP

- **Proves:** REQ-SETTING-LIVE-HOLDER, REQ-SETTING-OWN-LIMITS, REQ-SETTING-READONLY-SURFACE
- **Class:** happy
- **Layer:** integration
- **Content:** Following Usage scenario 3, enforcing code obtains a live limit handle through the read-only manager view before running a `10,000`-iteration check loop (`0` heap allocations), while an operator stages a new limit value (ceiling unchanged while pending), applies it (same handle reflects new ceiling immediately), and resets to default (same handle restores default ceiling). Every state transition is observed through the original handle with zero per-iteration allocations. Catches stale cached handles or hot-loop allocations.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SCENARIO-MERGE

- **Proves:** REQ-SETTING-MERGE-SAVE, REQ-SETTING-UNSET, REQ-SETTING-ORPHANS, REQ-SETTING-ORPHAN-EDIT
- **Class:** concurrency
- **Layer:** integration
- **Content:** Following Usage scenario 4, Manager 1 (knowing `"app.a"` and `"app.b"`) and Manager 2 (knowing `"app.b"` and `"app.c"`, keeping `"app.a"` as an orphan) load the same temporary folder, concurrently merge disjoint edits (`"app.a"` on Manager 1, `"app.c"` via asynchronous merge on Manager 2), and Manager 1 unsets `"app.b"`. Reloading into a fresh manager having all three settings yields Manager 1's `"app.a"`, default `"app.b"`, and Manager 2's `"app.c"`. Catches cross-manager lost updates during partial key saves.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SCENARIO-PROFILES

- **Proves:** REQ-SETTING-PROFILES, REQ-SETTING-PROFILE-NAMES, REQ-SETTING-STORAGE-NAMES
- **Class:** happy
- **Layer:** integration
- **Content:** Following Usage scenario 5, a front end validates user profile names, creates `"default"`, saves settings inside `"default"`, copies `"default"` to a `140`-character profile name, renames it by case, opens a settings manager on the copied profile via factory path resolution to verify the copied settings load, deletes `"default"`, and verifies deleting the copied profile is refused because it is now the last profile. All steps succeed and the copied profile's settings remain intact. Catches incompatibilities between profile management, storage-name mapping, and path resolution.
- **State:** active · **Status:** ⬜

### TEST-SETTING-SCENARIO-EXTCONFIG

- **Proves:** REQ-SETTING-EXTERNAL-JSON, REQ-SETTING-REFERENCED-CONFIG, REQ-SETTING-LIMIT-FILE-SIZE, REQ-SETTING-LIMIT-JSON-DEPTH
- **Class:** happy
- **Layer:** integration
- **Content:** Following Usage scenario 6, a component registers string setting `"proto.config_path"` (default `""`), checks referenced-configuration loading on first run (absent, `0` warnings), then loads after `"proto.config_path"` is set to `"configs/map.json"` inside the profile folder (deserializes the map), and also loads from an in-memory caller stream under the manager's active loader limits without closing the stream. All three modes behave as specified and enforce the manager's file-size and JSON-depth limits. Catches mismatches between manager-referenced configuration loading and stream configuration loading.
- **State:** active · **Status:** ⬜
