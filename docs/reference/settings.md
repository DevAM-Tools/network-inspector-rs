<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Settings — reference

Exact grammars, constants, layouts, types, labels, and failure forms of the settings library. Cited by
[setting](../../spec/requirements/setting.md).

## Name grammars

| Kind | Grammar | Refused examples |
|------|---------|------------------|
| Setting name | Non-empty ASCII C-style identifier segments separated by single `.`: each segment starts with `[A-Za-z_]` and continues with `[A-Za-z0-9_]*`; single-pass, culture-independent | `""`, `.a`, `a.`, `a..b`, `1a`, `a.1b`, `a-b`, `ä` |
| Group name | Either `""` (the default group, stored in `default.json`) or a setting name with no upper-case ASCII letter (`[a-z_][a-z0-9_]*` per segment) and not equal to `default` | `default`, `App`, `net.Tls`, `.net`, `net.` |
| UI name | Non-empty Unicode text containing no Unicode control character (`U+0000`–`U+001F`, `U+007F`–`U+009F`), including `\t`, `\r`, `\n` (identical to Core display-name grammar) | `""`, `"Line\n2"`, `"Tab\there"`, `"\u0085"` |
| Description | UI/tooltip-safe prose of any length (no formal length cap; empty allowed when present) allowing line breaks (`\n`, `\r`), `%`, `&`, punctuation, and Unicode text, while refusing all other Unicode control characters (category `Cc` excluding `\n` and `\r`, e.g. `\0`, `\t`, `\x07`, `\x1B`, `U+007F`, `U+0080`–`U+009F`; identical to Core description grammar) | `"a\0b"`, `"a\x1Bb"`, `"a\tb"`, `"a\u0085b"` |
| Device name | Stem before the first `.` (or the whole name when there is no `.`) equals `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, or `LPT1`–`LPT9`, ignoring ASCII letter case | `CON`, `con.json`, `Aux.txt`, `lpt9`, `COM1.bak` (`COM0`, `COM10`, `CONSOLE` are not device names) |

Profile name validation (syntax check and layout-aware check, in this exact order):

| Check order | Condition | Exact refusal string (`error`) |
|-------------|-----------|--------------------------------|
| 1 | Empty | `a profile name is needed` |
| 2 | Length > 256 characters | `at most 256 characters` |
| 3 | Any character outside ASCII `[A-Za-z0-9 ._-]` | `letters, digits, space, dot, dash, and underscore only` |
| 4 | First or last character is `' '` or `'.'` | `must not start or end with a space or a dot` |
| 5 | Matches OS device name | `{name} is reserved by the operating system` |
| 6 (layout-aware check only) | Equals any entry of `layout.reserved_folder_names` ignoring ASCII case | `{name} is reserved` |

## Storage layout rules

| Part | Constant / default | Validation rules |
|------|--------------------|------------------|
| Always-reserved folder | `"application"` | Always present in `reserved_folder_names` at index `0` in canonical lower case (supplying `"application"` in any case at any position is accepted once without duplicating or moving it; supplying it twice ignoring case is refused) |
| `application_name` | required | Non-empty, not whitespace-only, at most `120` characters, plain file name: no `/`, `\`, `:`, `*`, `?`, `"`, `<`, `>`, `|`, no `..`, no control character, does not end in `' '` or `'.'`, not a device name |
| `reserved_folder_names` | required list | Every entry satisfies profile-name syntax; no two entries equal ignoring case |
| `lock_file_name` | default `".settings.lock"` | Non-empty, starts with `.`, does not end with `.json` (ignoring case), plain file name (at most `120` characters, same forbidden characters and trailing/device rules), differs from `owned_manifest_file_name` ignoring case |
| `owned_manifest_file_name` | default `".settings-owned"` | Same rules as `lock_file_name`; differs from `lock_file_name` ignoring case |

Layout equality (`Eq`): ordinal equality on `application_name`, `lock_file_name`, `owned_manifest_file_name`, and ordinal sequence equality on `reserved_folder_names`.

## Storage name mapping

| Constant | Value | Meaning |
|----------|-------|---------|
| Max logical name length | `256` | Maximum input length in UTF-16 code units |
| Max direct name length | `120` | Maximum length in UTF-16 code units kept unchanged when not a device name |
| Sidecar extension | `".name"` | Sidecar file `<storage_name>.name` |
| Mapped prefix length | `100` | Leading UTF-16 code units lower-cased (locale-independent) and trimmed of trailing `' '` and `'.'` |
| Max sidecar bytes | `1024` | Maximum UTF-8 byte length of a valid sidecar file |

Exact mapping rule (`to_storage_name(name)`):

1. Refuse empty or `> 256` UTF-16 code units.
2. When length `<= 120` UTF-16 code units and not a device name, return `name` unchanged (direct name; `is_mapped` is false).
3. Otherwise (mapped name):
   - `prefix` = first `min(len, 100)` UTF-16 code units converted with locale-independent lower-case and trimmed at the end of `' '` and `'.'`.
   - `hash` = 64-bit FNV-1a (`offset = 14695981039346656037`, `prime = 1099511628211`, wrapping 64-bit multiplication) over every UTF-16 code unit `c` of `name` converted with locale-independent upper-case, feeding low byte `(c & 0xFF)` then high byte `(c >> 8)`.
   - Result = `{prefix}~{hash:016x}` (16 lower-case hex digits). `is_mapped` recognizes any text ending in `~` followed by 16 lower-case ASCII hex digits (`0-9`, `a-f`).
4. Sidecar rules (`<parent>/<storage_name>.name`):
   - Direct names write no sidecar and succeed immediately.
   - Sidecar read: reads up to `1,025` bytes with shared read/write/delete access; rejects `0` or `> 1,024` bytes, invalid UTF-8 (no BOM stripping), `> 256` UTF-16 code units, or content where `to_storage_name(content) != storage_name` (ordinal).
   - Sidecar write: if a valid sidecar already exists and its name differs from `name` ignoring case, refuses with `The name '{name}' collides with the existing name '{existing}' (same storage name '{storage_name}').`; if it differs only in case, overwrites on rename (`overwrite_case_only_difference = true`) and leaves the winner's spelling on create (`false`); writes UTF-8 without BOM to `<path>.<32-hex-id>.tmp` and moves atomically.

## Setting types and activation modes

| `SettingType` | Numeric tag | Payload | Equality & hash |
|---------------|-------------|---------|-----------------|
| `Bool` | `0` | `bool` (default `SettingValue` is `Bool(false)`) | boolean value |
| `String` | `1` | UTF-8 text | ordinal character sequence |
| `F64` | `2` | 64-bit IEEE 754 float | 64-bit IEEE bit pattern (`NaN` with equal bits equals itself; `+0.0 != -0.0`) |
| `U64` | `3` | `u64` | integer value |
| `I64` | `4` | `i64` | integer value |
| `Bytes` | `5` | isolated byte sequence | byte-for-byte equality |
| `Enum` | `6` | `(name, u64)` | ordinal `name` AND `u64` number |
| `BoolArray` | `7` | isolated `bool` sequence | element-wise |
| `StringArray` | `8` | isolated sequence of non-null texts | element-wise ordinal |
| `F64Array` | `9` | isolated `f64` sequence | element-wise 64-bit IEEE bit pattern |
| `U64Array` | `10` | isolated `u64` sequence | element-wise |
| `I64Array` | `11` | isolated `i64` sequence | element-wise |
| `Limit` | `12` | `LimitValue` (`off` or non-negative `i64` base-unit count) | `off == off`, else count equality |

Activation modes (`SettingActivation`): `Immediate = 0` (default), `SessionReset = 1`, `Restart = 2`.

## Display labels

Display labels are for logs and UI summaries (distinct from `SettingValueText` and `SettingValueJson`).

| `SettingType` | Display label | Formatted length hint (empty format) |
|---------------|---------------|-----------------------------------|
| `Bool` | `True` or `False` (capitalized) | exact (`4` or `5`) |
| `String` | stored text verbatim | exact (character length) |
| `F64` | invariant shortest round-trip float text | `false` (`size = 0`; formatted via 32-char stack buffer) |
| `U64` | invariant decimal digits | exact (`1`–`20`; `false` when format non-empty) |
| `I64` | invariant decimal digits with `-` when negative | exact (`1`–`20`; `false` when format non-empty) |
| `Limit` | `off` when off, else invariant decimal base-unit count | exact (`3` or `1`–`19`; `false` when format non-empty) |
| `Bytes` | `[{count} bytes]` | exact |
| `Enum` | `{Name} ({NumericValue})` | exact |
| `BoolArray` | `[{count} bool]` | exact |
| `StringArray` | `[{count} string]` | exact |
| `F64Array` | `[{count} f64]` | exact |
| `U64Array` | `[{count} u64]` | exact |
| `I64Array` | `[{count} i64]` | exact |

## Failure forms

| Failure kind | Structured data | Message pattern |
|--------------|-----------------|-----------------|
| Duplicate group | `Name` | `Group '{name}' already exists` |
| Duplicate setting | `Name` | `Setting '{name}' already exists` |
| Invalid machine name | `Name` | `Invalid name: {name}` |
| Invalid UI name | `ui_name` | `Invalid UI name: '{ui_name}'. A UI name is non-empty text without control characters.` |
| Invalid description | `Description` | `Invalid description: '{description}'. A description must not contain control characters other than line breaks.` |
| Type mismatch | `ExpectedType`, `ActualType` | `Type mismatch: expected {expected}, got {actual}` |
| Validation failure | constraint text | `Validation error: {message}` |
| Persistence: no storage path | — | `No storage path configured` |
| Persistence: I/O, access, invalid path, JSON | underlying cause | `I/O error: …` · `Access denied: …` · `Invalid storage path: …` · `JSON error: …` |
| Persistence: folder locked | folder path, `LimitValue` | `settings.folderLockTimeout` hit sentence (`"The settings folder '{storage_path}' is in use by another process and was not free in time"`) |

## Loader limits

Group: `"settings"` (file `settings.json`). `allow_off = true` and `read_only = false` on all five.
Library change hint: `Change the setting {key}, or the value the application passes when it creates the settings manager.`

| Key | Unit | Default | Range | Title |
|-----|------|---------|-------|-------|
| `settings.maxFileSize` | `Bytes` | `64 MiB` (`67,108,864`) | `1 KiB` – `1 TiB` (`1,024` – `1,099,511,627,776`) | `Largest settings file` |
| `settings.maxJsonDepth` | `Count` | `64` | `4` – `1,024` | `Deepest settings nesting` |
| `settings.folderLockTimeout` | `Duration` | `2 s` (`2,000` ms) | `100 ms` – `1 h` (`100` – `3,600,000` ms) | `Settings folder lock wait` |
| `settings.maxGroupFiles` | `Count` | `1,024` | `1` – `1,000,000` | `Most settings files` |
| `settings.maxTextLength` | `Count` | `1,048,576` | `1` – `1,073,741,824` (`2^30`) | `Longest value text` |

Exact seven `LimitTexts` per declaration:

- **`settings.maxFileSize`** — Title: `Largest settings file` · Description: `The largest size of one settings file, or of one configuration file that a setting refers to, that is read.` · Reason: `A settings file is parsed into a complete in-memory document, so a hostile or runaway file could use all memory.` · Benefit: `A damaged or hostile file is skipped with a clear message and the application still starts.` · SmallerValues: `Files above the value are skipped: 1 MiB skips a 2 MiB file.` · LargerValues: `More memory may be used per file: 256 MiB lets a 200 MiB file load but needs several times that memory while it is parsed.` · OffEffect: `Every file is read whatever its size and a hostile file can use all memory.`
- **`settings.maxJsonDepth`** — Title: `Deepest settings nesting` · Description: `The deepest nesting of arrays and objects in a settings file or in a configuration file that a setting refers to.` · Reason: `Deeply nested JSON costs the parser time and stack, and a recursive walk over the parsed tree could run out of stack.` · Benefit: `A hostile file is skipped with a clear message instead of ending the process.` · SmallerValues: `Deeper files are skipped: 8 skips a file that nests 9 levels.` · LargerValues: `Deeper files load: 512 accepts nesting of 512 levels but a recursive walk then needs more stack.` · OffEffect: `Any nesting is accepted and a hostile file can end the process by exhausting the stack.`
- **`settings.folderLockTimeout`** — Title: `Settings folder lock wait` · Description: `The longest time a save waits for the lock of the settings folder while another process holds it.` · Reason: `A process that hangs while it holds the lock would otherwise block every other save without end.` · Benefit: `A save fails with a clear message and changes nothing instead of hanging.` · SmallerValues: `A save gives up earlier: 200 ms fails whenever another process saves at the same time for longer.` · LargerValues: `A save waits longer: 1 min lets a slow disk finish but a hung process blocks the save for a minute.` · OffEffect: `A save waits for the lock without end and a hung process blocks every other save.`
- **`settings.maxGroupFiles`** — Title: `Most settings files` · Description: `The most settings files that are read from one settings folder.` · Reason: `Many files, each below the size limit, could together use all memory.` · Benefit: `A runaway folder is reported and the application still starts.` · SmallerValues: `Further files are not read: 10 leaves the eleventh file unread.` · LargerValues: `More files are read: 5000 allows a folder of 5000 groups and needs memory for all of them.` · OffEffect: `Every file of the folder is read and a runaway folder can use all memory.`
- **`settings.maxTextLength`** — Title: `Longest value text` · Description: `The most characters of the text of one setting value that is parsed, for example from a command line or a text box.` · Reason: `A very long text makes an array or bytes setting allocate memory in proportion to the text.` · Benefit: `An oversized text is refused with a clear message before anything is allocated for it.` · SmallerValues: `Longer texts are refused: 1000 refuses a list of paths with 1001 characters.` · LargerValues: `Longer texts are parsed: 100000000 accepts a text of 100 million characters but needs memory in proportion to it.` · OffEffect: `A text of any length is parsed and a hostile text can use all memory.`

## Validation problems

`Display` on `SettingProblem` formats `{setting}: {message}`. Array element failures prefix `element {1-based index}: ` to `message`.

| `SettingProblemKind` | Condition | `message` pattern |
|----------------------|-----------|-------------------|
| `WrongType` | Value `SettingType` ≠ setting `Type`; bad text/JSON shape; `off` on a limit with `allow_off = false`; missing limit definition | `expected {expected}, got {actual}` (or codec shape message below) |
| `BelowMinimum` | Scalar/element `< min` (or whole-number text `< type min`) | `allowed {min} – {max}` (spaced en dash `U+2013`; missing bound uses `0`, `-9223372036854775808`, or `-1.7976931348623157E+308`; limits use limit range text) |
| `AboveMaximum` | Scalar/element `> max` (or whole-number text `> type max`) | `allowed {min} – {max}` (missing bound uses `18446744073709551615`, `9223372036854775807`, or `1.7976931348623157E+308`) |
| `NotFinite` | `F64` or `F64Array` element is `NaN` or `±Infinity` (or text overflows `f64`) | `'{value_or_quote}' is not a finite number` |
| `UnknownEnum` | Enum number/name not in `EnumMetadata` | `allowed: {Name1}, {Name2}, …` (or `the setting has no allowed values` when metadata is absent in text parse) |
| `ReadOnly` | Limit with `read_only = true` given a value `!= default_value` (checked before range) | `the limit is read-only` |
| `TextTooLong` | Text-codec input length `> max_text_length.ceiling()` | `settings.maxTextLength` hit sentence (`"The text has {len} characters"`) |

## Text form

| `SettingType` | Accepted input (parse) | Formatted output (format) | Shape refusal (`message`) |
|---------------|------------------------|---------------------------|---------------------------|
| `Bool` | `true` or `false` (any ASCII case, surrounding whitespace allowed) | `"true"` or `"false"` | `'{quote}' is not true or false` |
| `String` | Any string verbatim (no trim) | Stored string verbatim | — |
| `U64` / `I64` | Invariant decimal digits with optional surrounding ASCII whitespace (` \t\n\v\f\r`) and optional `+`/`-` | Invariant decimal | Digit overflow → `BelowMinimum`/`AboveMaximum`; else `'{quote}' is not a whole number; example: {sample}` |
| `F64` | Invariant float style (finite only) | Invariant shortest round-trip | Non-finite → `NotFinite`; else `'{quote}' is not a number; example: {sample}` |
| `Bytes` | Trimmed hex pairs with optional `0x`/`0X` (`""` → empty) | Upper-case hex without prefix | `'{quote}' is not hex bytes; example: 0A1B` |
| `Enum` | Exact `name` in metadata, else trimmed `name` (ordinal ignore-case), else invariant `u64` in metadata | Canonical `name` from metadata for numeric value (fallback: stored `name`) | `allowed: {names}` (`UnknownEnum`) |
| `Limit` | Limit shape parse (whole number + unit word, or `off`) + range/read-only check | `LimitDefinition::format(value)` | Unit grammar refusal (`WrongType`), `ReadOnly`, or range |
| `*Array` | Trimmed `""` → `[]`; leading `[` → JSON array (max depth `64`; `StringArray` requires JSON string elements, reporting `element {i}: {quote} is not a JSON string`; numeric/bool arrays accept JSON primitives or strings); else `,`-split with trimmed elements | Compact JSON array without HTML-escaping `<`, `>`, `&`, `'` | Bad `[...` → `'{quote}' is not a valid JSON array`; bad element → `element {i}: {scalar_message}` |

Sample rule: formatted `default_value` (or first element of a non-empty numeric array default) when non-empty; else `"1.5"` (`F64`/`F64Array`), `"0A1B"` (`Bytes`), `"true"` (`Bool`/`BoolArray`), `"1"` (integer types).

## JSON form

| `SettingType` | Written JSON (write / save) | Accepted JSON (read / load) |
|---------------|-----------------------------|-----------------------------|
| `Bool` | JSON `true` / `false` | JSON `true` / `false` |
| `String` | JSON string | JSON string (JSON `null` is `TypeMismatch`) |
| `F64` | Finite JSON number (non-finite is a broken-invariant bug) | Finite JSON number |
| `U64` / `I64` | JSON integer | JSON integer in range, or JSON string matching invariant integer |
| `Bytes` | Base64 JSON string | Base64 JSON string (non-string → `TypeMismatch`; bad base64 → `DeserializationError`) |
| `Enum` | `{"name": "<Name>", "value": <u64>}` | File/node: `{"name": string, "value": u64\|numeric-string}`, looked up by authoritative `value` and canonicalized (`EnumNameMismatch` warning if stored `name` differs ignoring ordinal case). Direct JSON read also accepts bare JSON string (name) or bare JSON `u64` |
| `Limit` | Non-negative base-unit integer or `"off"` | Non-negative base-unit integer (`< 0` → `a negative number is not a limit; write a whole number or "off"`; fraction or `> 9223372036854775807` → `a limit is a whole number up to 9223372036854775807 or "off"`), `"off"`, or unit string via limit shape parse |
| `*Array` | JSON array of element forms | JSON array of element forms (`U64Array`/`I64Array` elements also accept numeric strings; no `null` elements) |

External JSON config path & stream messages:
- Empty/whitespace path: `Configuration file path is empty.`
- Empty/whitespace `base_directory`: `A base directory is required to load configuration files.`
- Invalid OS path characters (e.g. `\0`): `Configuration file path is not a valid path.`
- Escapes `base_directory`: `Configuration file path '{safe_label}' resolves outside the allowed base directory.`
- Unreadable stream: `Configuration stream is not readable.`
- Missing file/folder: `Configuration file not found: {safe_label}`
- Access denied / I/O: `Access denied reading '{safe_label}'.` · `Failed to read '{safe_label}'.`
- Null root JSON: `Deserializing '{label}' produced a null result. Expected a JSON object.`
- Parse error: `Failed to parse JSON in '{quote(label)}': {quote200(parse_error)}`
- Size / depth exceeded: `settings.maxFileSize` hit sentence (`"Configuration file '{quote(label)}' is larger than allowed"`) and `settings.maxJsonDepth` hit sentence (`"Configuration file '{quote(label)}' nests deeper than allowed"`).

## Setting declaration constraints

- Default group constants: name `""`, UI name `"General"`.
- `Display` on `Setting` formats `{name} ({type}: {value})`.
- Validation failures (prefixed with `Validation error: `):
  - Non-finite `F64` / `F64Array` default or bound: `default f64 value must be finite, got {v}` · `min f64 value must be finite, got {v}` · `max f64 value must be finite, got {v}`.
  - Reversed bounds (`F64`, `U64`, `I64` and arrays): `min ({min}) must be <= max ({max})`.
  - Default outside bounds: `default ({v}) must be >= min ({min})` · `default ({v}) must be <= max ({max})`.
  - Empty enum metadata: `Enum setting requires at least one allowed value`.
  - Disallowed enum default: `Default value ({default_value}) must be one of the allowed enum values`.
- Concurrent mutation while `SettingsManager::load` is active:
  - Per-setting mutators: `"Cannot modify a setting while SettingsManager::load is in progress. Load requires exclusive access to apply persisted values."`.
  - Manager-level mutators (`reset_changes`, `reset_all_to_defaults`, `save`, `unset`): `"Cannot change settings while load is in progress."`.
  - Overlapping `load`: `"Load is already in progress."`.

## Load warnings and registration results

`SettingLoadResult` values:
- `NoPersistedValue = 0` (`was_loaded = false`, `is_default = true`, `warning = None`; also returned when an orphaned entry holds explicit JSON `null`, which is dropped)
- `Success = 1` (`was_loaded = true`, `is_default = false`; `warning` is `None` except when a late-registered enum setting canonicalizes a mismatched stored name and emits `EnumNameMismatch`)
- `TypeMismatch = 2` (`was_loaded = false`, `is_default = false`, default kept; `warning` is `Some` for persisted orphans, `None` for incompatible preloads)
- `DeserializationError = 3` (`was_loaded = false`, `is_default = false`, default kept; `warning` is `Some`)
- `OutOfRange = 4` (`was_loaded = false`, `is_default = false`, default kept; `warning` is `Some` for persisted orphans, `None` for out-of-range preloads)

`Display` on `SettingsLoadWarning`:
- When `setting_name` is empty: `[{kind}] Group '{group_name}': {message}`
- When `setting_name` is non-empty: `[{kind}] Setting '{setting_name}' (group '{group_name}'): {message}`

| `SettingsLoadWarningKind` | Scope (`SettingName`) | Meaning and effect |
|---------------------------|-----------------------|--------------------|
| `InvalidGroupName` | `""` | File stem is not a valid group name (and not `default`); file skipped |
| `TypeMismatch` | key | Stored JSON type incompatible with setting `Type` (includes non-finite `F64` or disallowed enum number); value ignored, default kept |
| `OutOfRange` | key | Stored value failed range or `ReadOnly` validation; value ignored, default kept |
| `DeserializationError` | key | Right JSON shape but content invalid (bad base64, bad limit unit text, duplicate enum object property); value ignored, default kept |
| `InvalidGroupFileShape` | `""` | Root JSON value of `<group>.json` is not an object; file skipped |
| `InvalidGroupFileSyntax` | `""` | Invalid JSON syntax or duplicate property name in `<group>.json`; file skipped |
| `EnumNameMismatch` | key | Allowed enum number paired with non-canonical `name` (ordinal ignore-case); canonical name applied |
| `ExternalConfigUnavailable` | key | Referenced external JSON file/stream missing, unreadable, outside base, or invalid |
| `FileTooLarge` | `""` | `<group>.json` exceeds `settings.maxFileSize`; hit sentence; file skipped |
| `JsonTooDeep` | `""` | `<group>.json` exceeds `settings.maxJsonDepth`; hit sentence; file skipped |
| `TooManyGroupFiles` | `""` | Folder has more group files than `settings.maxGroupFiles`; hit sentence; remaining files not read |
| `WrongGroupFile` | key | Registered setting's key stands in another group's file; not applied, kept as orphan of that file |

Exact file-load and file-save diagnostic templates:
- Safe file label: bare file name component of `path`, or `"configuration file"` when empty.
- `InvalidGroupName`: `Group name '{quote(group_name)}' (from file '{quote(file_label)}') is not a valid group name. Group names must be lowercase dot-separated identifiers (e.g. 'my.group'). The file is skipped.`
- `FileTooLarge`: `settings.maxFileSize` hit sentence (`"Settings file '{quote(file_label)}' is larger than allowed"`) + `" The file is skipped."` (on save/merge preflight or manifest read: without `" The file is skipped."`).
- `JsonTooDeep`: `settings.maxJsonDepth` hit sentence (`"Settings file '{quote(file_label)}' nests deeper than allowed"`) + `" The file is skipped."` (on save/merge preflight: without `" The file is skipped."`).
- `TooManyGroupFiles`: `settings.maxGroupFiles` hit sentence (`"The settings folder holds more files than allowed"`) + `" The remaining files are not read."`
- `InvalidGroupFileShape`: `Settings file '{quote(file_label)}' does not contain a JSON object at the root. Expected an object with setting name/value pairs. The file is skipped.` (on save/merge preflight: `Settings file '{quote(label)}' does not contain a JSON object.`).
- `InvalidGroupFileSyntax`: `Settings file '{quote(file_label)}' contains invalid JSON: {quote200(parser_message)} The file is skipped.` — or for duplicate/undecodable property names: `Settings file '{quote(file_label)}' contains invalid JSON: a property name occurs twice or cannot be decoded. The file is skipped.` (on save/merge preflight: without `" The file is skipped."`).
- `WrongGroupFile`: `Persisted value for '{quote(key)}' is in the file of another group and is ignored.`
- `DeserializationError`: `Persisted value for '{quote(key)}' could not be decoded for setting type '{type}' (content format error, e.g. invalid base64 for a Bytes setting). The value is ignored.` — or for invalid limit text/number: `Persisted value for '{quote(key)}' is not a valid limit: {limit_problem}. The value is ignored.`
- `EnumNameMismatch`: `Persisted enum name '{quote(persisted_name)}' for '{quote(key)}' does not match the canonical name '{canonical_name}' for numeric value {numeric_value}. The canonical name is applied.`
- `TypeMismatch`: `Persisted value for '{quote(key)}' has an incompatible type for setting type '{type}'. The value is ignored.`
- `OutOfRange`: `Persisted value for '{name}' failed validation: {validation_message} The value is ignored.`
- Incomplete-load full-save guard: `Cannot replace '{file_name}': the last load did not read this group. Check load errors and settings.maxGroupFiles.`

## Folder storage, manifest, temporary files, and lock

| Artifact | On-disk rule | Safety / compatibility invariant |
|----------|--------------|----------------------------------|
| Group file (`<stem>.json`) | Stem is `"default"` for group `""`, else `<group_name>`; indented UTF-8 JSON object without byte-order mark; non-ASCII escaped or valid UTF-8 | Opened for read with shared read + delete access on Windows so a concurrent atomic replace never fails with access denied |
| Temporary file | `<target_path>.<32-lower-case-hex>.tmp` in the same folder | Temp-file matcher accepts `<stem>.json.<32-lower-hex>.tmp` (case-insensitive `.json`, exact lower-case 32 hex digits + `.tmp`), so interrupted-save cleanup never deletes foreign `notes.json.tmp` |
| Ownership manifest | `<folder>/<layout.owned_manifest_file_name>` (default `.settings-owned`), one `*.json` file name per line (UTF-8; reader accepts UTF-8 with or without BOM) | Missing manifest yields empty set; size > `settings.maxFileSize` fails save closed; blank lines, non-`.json` lines, and path-like lines (`file_name != trimmed_line`) are ignored so tampered entries cannot delete outside `<folder>` |
| Folder lock | `<folder>/<layout.lock_file_name>` (default `.settings.lock`), held open with exclusive OS lock; never deleted on release | Retries with exponential backoff `1, 2, 4, 8, 16, 32, 64 ms` up to `settings.folderLockTimeout` (`off` waits without end) **only** on lock contention (Windows `32`/`33`, Linux `11`, macOS `35`); full disk or bad path fails immediately |
| Unbounded depth constant | `1_000_000` | Passed to the JSON parser when `settings.maxJsonDepth` is `off` |

## Similarity ranking

Each registered setting name is evaluated once and placed in the first matching tier; matches sort by `(tier, distance, ordinal_name)` and return at most `max` (`>= 1`) names:

| Tier | Match rule | `distance` sort key |
|------|------------|---------------------|
| `0` | Candidate starts with `query` (ordinal case-insensitive) | `0` |
| `1` | Case-insensitive Levenshtein distance `d <= max(2, query.len() / 4)` (locale-independent per-char lower-case) | `d` (`0..=allowed_distance`) |
| `2` | `last_segment(query)` (text after last `.`, or whole `query` when no `.`) is non-empty and contained in `last_segment(candidate)` (ordinal case-insensitive) | `0` |

## Path resolution, referenced configuration, and profiles

- **Path resolution (`resolve_path` / factory creation):**
  1. Base folder: `settings_path` verbatim (not made absolute) when provided; else the platform user configuration directory plus `layout.application_name` (`%AppData%\{app}` on Windows, `~/.config/{app}` on Linux/POSIX, `~/Library/Application Support/{app}` on macOS).
  2. Profile subfolder: when `profile_name` is absent or empty, returns the base folder; else validates `profile_name` syntax (allowing layout-reserved names such as `"application"`, refusing invalid syntax with `Profile name '{profile_name}': {error}.`) and appends `to_storage_name(profile_name)`.
- **Referenced external JSON configuration:**
  1. Looks up `string_setting_name`; when absent, empty, or whitespace-only, returns absent with no warning (not an error).
  2. Resolves relative paths under `settings.storage_path` or the executable's base directory (if neither is available, returns `ExternalConfigUnavailable` with `"Cannot load an external configuration file because no storage path or application base directory is available."`).
  3. Group name on warning: substring before the last `.` when a dot exists past index `0`, else the full `string_setting_name`.
- **Profiles (`SettingsProfiles`):**
  - Default profile constant: `"default"`.
  - Listing (`list`): scans directories of `settings_base` without caching (empty when `settings_base` does not exist; partial entries returned if enumeration hits an I/O/access error); skips folders starting with `.` and `layout.reserved_folder_names` (ignoring case); includes mapped folders (`~<16-lower-hex>`) only when sidecar reading succeeds and direct folders only when profile-name syntax succeeds; sorts case-insensitively with ordinal tie-break.
  - Mutation lock: `<settings_base>/.profiles.lock` acquired via `FolderLock` with timeout equal to the `settings.folderLockTimeout` default (`2 s`); `create` creates `settings_base` first, while `rename` and `delete` return `"Profile '{name}' does not exist."` when `settings_base` does not exist.
  - Work staging: hidden folder `<settings_base>/.work-<32-lower-hex>` (prefix `".work-"`).
  - `create`: validates `name` against layout rules; copies every subfolder and file of `copy_from` except `layout.lock_file_name` (ordinal file-name match); writes `.name` sidecar (`overwrite_case_only_difference = false`) before moving `.work-<id>` to `<storage_name>`; deletes work folder and newly created sidecar on failure.
  - `rename`: allows case-only rename of the same profile; writes `.name` sidecar (`overwrite_case_only_difference = true`) first; when `old_storage != new_storage`, moves `old_path → .work-<id> → new_path` and deletes the old sidecar; rolls back on I/O failure.
  - `delete`: refuses when `<= 1` listable profile exists; moves target folder to `.work-<id>` first and recounts listable profiles so concurrent deletes of the last two profiles cannot delete both; deletes folder recursively before `.name` sidecar; restores from `.work-<id>` on recount `0` or mid-delete I/O error.

Exact `SettingsProfiles` error messages:

| Operation / condition | Exact `error` string |
|-----------------------|----------------------|
| Invalid target name (`create`, `rename`) | `Profile name '{name}': {rule}.` |
| Missing `copy_from`, `old_name`, or `name` | `Profile '{name}' does not exist.` |
| Existing target (`create`, `rename` to another profile) | `Profile '{name}' already exists.` |
| Deleting the last remaining profile | `Profile '{existing_name}' is the last profile and cannot be deleted.{restore_note}` |
| Sidecar collision (`create`, `rename`) | Verbatim sidecar refusal (`The name '{name}' collides with the existing name '{existing}' (same storage name '{storage_name}').`) |
| Lock or I/O failure on `create` | `Profile '{name}' cannot be created: {cause}` |
| Lock or I/O failure on `rename` | `Profile '{old_name}' cannot be renamed: {cause}{restore_note}` |
| Lock or I/O failure on `delete` | `Profile '{name}' cannot be deleted: {lock_error}` (lock failure before lookup) · `Profile '{existing_name}' cannot be deleted: {cause}{stuck_note}` (I/O failure after lookup) |
| `restore_note` (`rename` / last-profile `delete` undo failed) | ` The profile folder could not be put back; it is kept, hidden, as '{work_folder_name}'.` |
| `stuck_note` (`delete` recursive-delete undo failed) | ` The remains are kept, hidden, as '{work_folder_name}'.` |
