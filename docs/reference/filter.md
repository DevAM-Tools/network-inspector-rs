<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Reference — Filter

Exact names, closed vocabularies, limits, defaults, grammar tables, and operator rules of the filter library.

## Error kinds

| Kind | Code | Phase | Position | Canonical message / rule |
|------|------------|-------|----------|--------------------------|
| `LexerError` | `0` | Front-end | Yes | Unexpected character or malformed token |
| `SyntaxError` | `1` | Front-end | Yes | Malformed expression or unexpected token |
| `InvalidValue` | `2` | Front-end / Completion | Yes (or none for invalid completion caret) | Malformed literal, backtracking/invalid regex, out-of-range value, exceeded expression length, or invalid completion caret |
| `UnsupportedFeature` | `3` | Front-end | Yes | `'<feature>' was removed from the filter language in v1` (`seq`, `stream`, `window`, `let`, `where`, `step`, `nav`) |
| `UnknownField` | `4` (`5` retired gap) | Binding | Yes | `Unknown field or protocol '<name>'` or `Unknown field or protocol '<name>'. Did you mean '<suggestion>'?` |
| `TypeMismatch` | `6` | Binding | Yes | Operator applied to incompatible operand kinds |
| `StackRequired` | `7` | Binding | No (`-1`) | `A non-empty filter expression requires a protocol stack. Use Filter::compile(expression, stack).` |
| `CompilerError` | `8` | Back-end | No (`-1`) | Internal compilation failure (or uninitialized result guard) |
| `CallbackFailed` | `9` | Front-end | No (`-1`) | `Filter compile callback failed: <message>` |
| `RuntimeError` | `10` | Runtime | No (`-1`) | Packet evaluation error (deferred-text formatter failure, foreign-stack packet, incomplete observer observation; linear-time regex never times out) |
| `OutOfOrder` | `11` | Runtime | No (`-1`) | `Stateful filter requires ascending packet order: packet <id> follows <highest>. Call reset_state() before replaying earlier packets.` |
| `NoFieldTree` | `12` | Runtime | No (`-1`) | `Filter evaluation requires a packet parsed with FieldTreeMode::Build.` |
| `NeedsFieldTree` | `13` | Observer compile | No (`-1`) | `This expression selects a subtree and needs a field tree.` (single canonical message for both subtree scopes and containerless protocol presence) |

Error text formatting (`Display` on `FilterError`) — spans use UTF-8 byte offsets on valid UTF-8 character boundaries:
- Positioned (`span: Some`): `[<Kind>] at <start> (length <len>): <message>`
- Unpositioned (`span: None`): `[<Kind>]: <message>`

## Name-span kinds

| Kind | Code | Meaning |
|------|------------|---------|
| `FieldPath` | `0` | Name used as a value operand (comparison, set, range, string predicate, slice, `len(...)`) or `flank` target (for example `udp.port`) |
| `ProtocolName` | `1` | Bare name used as a presence test (protocol or bare field path, for example `tcp` or `tcp.flags`; the stack-agnostic parser does not distinguish them yet) |
| `ScopeAnchor` | `2` | Scope anchor name following `$` |
| `Incomplete` | `3` | Trailing incomplete name reported during partial parsing so editors can offer completions mid-edit |

## Compile options

| Option | Default | Allowed / behavior |
|--------|---------|--------------------|
| `OnFieldNameSpan` | absent (`None`) | Optional callback `(expression, startInclusive, length, kind)` using UTF-8 byte offsets; invoked even if later stages fail; failure aborts compile with `CallbackFailed` |
| `EnableMatchCache` | `true` | Enables per-packet evaluated/matched bitmap cache for stateless filters; ignored (always on) for stateful filters (`flank`) |

## Filter limit catalog

| Key | Unit | Default | Hard range | `off` | Posture | Seven texts (Title · Description · Reason · Benefit · Smaller · Larger · OffEffect) |
|-----|------|---------|------------|-------|---------|-------------------------------------------------------------------------------------|
| `filter.maxExpressionLength` | `Count` (UTF-8 bytes) | `65,536` | `1` – `2,147,483,647` | Yes | Secure by default | **Title:** Longest filter expression · **Description:** The length of the complete filter text in UTF-8 bytes, including spaces and literal values. · **Reason:** Tokenizing long expressions consumes memory before the parser can count terms or nesting levels. · **Benefit:** The compiler and completion engine report an oversized expression before processing its text. · **Smaller:** A limit of 500 refuses an expression of 501 bytes. · **Larger:** A limit of 100000 accepts larger lists of literal values and can use more memory. · **Off:** Input of any representable length can use memory and processing time during compilation and completion. |
| `filter.nesting` | `Count` | `64` | `1` – `2,147,483,647` | Yes | Secure by default | **Title:** Filter nesting depth · **Description:** The number of nested parentheses, negations, scope bodies and flank gates allowed in a filter. · **Reason:** Parsing and evaluating nested operations consumes call stack space. · **Benefit:** Deeply nested input produces a positioned error while compiling. · **Smaller:** A limit of 8 accepts eight nested parentheses. · **Larger:** A limit of 128 accepts 100 nested parentheses and requires more call stack space. · **Off:** Deep nesting can exhaust the call stack and stop the process. |
| `filter.terms` | `Count` | `1,024` | `1` – `2,147,483,647` | Yes | Secure by default | **Title:** Filter term count · **Description:** The number of comparisons, presence tests, scopes and other terms allowed in a filter. · **Reason:** Long boolean expressions require more memory and deeper evaluation trees. · **Benefit:** The compiler identifies the first excess term. · **Smaller:** A limit of 2 accepts two terms joined by and. · **Larger:** A limit of 2048 accepts a chain of 1500 terms and costs more time and memory. · **Off:** A very long expression can exhaust memory or the call stack. |

## Lexical grammar

Disambiguation order (most specific to least specific):
1. Colon-separated hex pairs (`HH:HH:...`, ≥2 two-digit groups, suppressed inside `[...]`, including `0b:`/`0B:` prefixes): exactly 6 groups → `MacAddress`; any other count ≥2 → `HexBytes`.
2. Radix-prefixed integers: `0x`/`0X` (hex), `0b`/`0B` (binary, only when not a hex-pair or IPv6 literal), `0o`/`0O` (octal), optional `_` between digits.
3. IPv6 address (`::` prefix or ≥2 colons of hex/colon validated by `Values` IPv6 parser, suppressed inside `[...]`; dotted IPv4 suffix `::ffff:1.2.3.4` is not lexed as one token).
4. Dotted-quad IPv4 (4 dot-separated decimal digit runs validated by `Values` IPv4 parser; invalid octets like `300.1.1.1` fail with `InvalidValue`).
5. Decimal integer (`-` + digits for signed integers only — never on floats, radix integers, or durations; `_` separators allowed between digits), non-negative decimal float (`d.d` when not `..`; `_` separators allowed between digits), optionally followed by a case-sensitive duration suffix (`ns`, `us`, `ms`, `s`, `m`, `h`, `packet`, `packets`).
6. Dotted identifiers (`ident(.ident)*`, Unicode letter/`_` start, letter/digit/`_` continuation) and case-insensitive undotted keywords (`and`, `or`, `not`, `in`, `contains`, `matches`, `true`, `false`, `flank`).

String escapes inside `"..."`: `\n`, `\r`, `\t`, `\0`; any other `\X` produces literal `X` (`\"`, `\\`). Unterminated strings and trailing `\` return `LexerError`.

## Literals and windows

| Literal / window | Target value type | Rules and range |
|------------------|-------------------|-----------------|
| Non-negative decimal or `0x`/`0b`/`0o` integer | `U64` | Full `0 ..= 2^64 - 1`; `_` allowed between digits; overflow or bare prefix (`0x`) → `InvalidValue` |
| Leading `-` decimal integer | `I64` | `-2^63 ..= 0` (typed `I64`, so `-0` is still rejected for non-negative slice/scope indices); no `-0x`, `-2s`, or `-3.14`; overflow → `InvalidValue` |
| Non-negative decimal fraction (`3.14`) | `F64` | Locale-independent decimal float (leading `-` is not accepted on floats) |
| Double-quoted string | `String` | Unescaped UTF-8 text |
| `true` / `false` | `Bool` | Case-insensitive keyword |
| 6-pair hex (`00:11:22:33:44:55`) | `MacAddress` | Validated by `Values` |
| Dotted quad (`192.168.1.1`) | `IPv4Address` | Validated by `Values` |
| Colon hex (`fe80::1`, `::1`) | `IPv6Address` | Validated by `Values` |
| Colon hex bytes (≥2 pairs, ≠6) | `Bytes` | Decoded once at compile time |
| Time window (`ns`, `us`, `ms`, `s`, `m`, `h`) | Nanoseconds (`i64`) | Non-negative; fractions allowed (`1.5s`); strictly `< 2^63 - 1` ns (~292 years); overflow → `InvalidValue` |
| Packet window (`packet`, `packets`) | Packet count (`u64`) | Non-negative whole integer (fractions refused as `InvalidValue`) |

## Grammar and precedence

Precedence (low to high, binary connectives left-associative):
1. `||` · `|` · `or` (logical OR, short-circuiting left to right)
2. `&&` · `&` · `and` (logical AND, short-circuiting left to right)
3. `!` · `not` (unary negation, right-recursive; each counts 1 nesting level)
4. Primary: `(` expr `)` (1 nesting level) · `true` · `false` · scope `$Name[i?] { expr }` (body counts 1 nesting level) · `flank(field, args...)` (`when:` counts 1 nesting level) · term (`operand` with `==`/`!=`/`<`/`<=`/`>`/`>=` literal, `in { lit, ... }`, `in low..high`, `contains "str"`, `matches "regex"` (locale-independent), or bare field/protocol presence)

Removed v1 constructs (rejected with `UnsupportedFeature`):
- Binding words anywhere a term starts (case-insensitive): `let`, `where`, `step`.
- Call words only when followed by `(` (case-insensitive): `seq`, `stream`, `window`, `nav`.

Flank argument rules (`flank(field, args...)`):
- Arguments (case-insensitive names): `from: [cmpOp] lit`, `to: [cmpOp] lit`, `by: [cmpOp] int`, `changed` (no value), `within: window` (mandatory), `when: expr` (optional gate).
- Any order; later duplicate overwrites earlier.
- `changed` cannot combine with `from:`, `to:`, or `by:`.
- `by:` + `to:` requires `from:`.
- Armed mode: `from:` + (`to:` and/or `by:`). Pairwise mode: `to:` alone, `from:` alone, `by:` alone, `changed`, or none of the three (defaults to `changed`).

## Binding and presence-pruning matrix

| AST / construct | Dependency abstraction | Index pruning rule |
|-----------------|------------------------|--------------------|
| `Presence(name)` | `Leaf(name)` (unless `"root"` → `Unknown`) | Protocol bitmap, or field group/field bitmap, or union of all alias member bitmaps |
| `Compare`, `InSet`, `InRange`, `Contains`, `Matches` | `Leaf(operand.Name)` | Field group bitmap first, else field bitmap, else union of all alias members (if any member unresolved → unresolvable) |
| `A && B` | `All(A, B)` | Intersect all resolvable children; drop unresolvable children; fails only if zero resolve |
| `A \|\| B` | `Any(A, B)` | Union all children; any single unresolvable child makes whole node unresolvable |
| `$Anchor[i?] { Body }` | `All(Leaf(Anchor), Body)` | Same as `All` |
| `!A`, `true`, `false`, `"root"`, any stateful (`flank`) program | `Unknown` | Cannot prune (caller evaluates all packets) |
| Packet with `HasCompleteEntry == false` or foreign stack | — | Never pruned (`TryIsPresenceCandidate` returns `false`, `isCandidate = true` for built-in indices; bulk `TryBuildCandidates` covers complete index entries and callers evaluate uncovered IDs separately; custom readers must supply complete presence data per queried ID) |

## Byte widths and slicing

| Field type | `len(...)` result | `[start:end]` big-endian wire bytes |
|------------|-------------------|-------------------------------------|
| `Bytes` | Byte length (`u64`) | Zero-copy byte sub-slice `[start..end]` |
| `String` | UTF-8 byte length (`u64`); realizes deferred string (`RuntimeError` on fault) | Not sliceable (non-match; does not realize deferred string) |
| `Bool` | `1` | 1 byte (`0x00` or `0x01`) |
| `IPv4Address` | `4` | 4 bytes big-endian |
| `MacAddress` | `6` | 6 bytes big-endian |
| `I64`, `U64`, `F64`, `Timestamp`, `Eui64` | `8` | 8 bytes big-endian (IEEE 754 bits for `F64`, signed epoch nanos for `Timestamp`) |
| `IPv6Address`, `Uuid` | `16` | 16 bytes big-endian (`High` then `Low`) |
| `None` | Non-match | Non-match (direct read passes `None` through as incomparable: `==` false, `!=` true) |

Dual colon-literal bindings (`BoundLiteral`) & incomparable relational ordering:
- 6-pair colon literal (`MacAddress`): alternate reading `Bytes(6)` when compared against `Bytes`.
- 8-pair colon literal (`HexBytes` of length 8): alternate reading `IPv6Address` (each byte zero-extended to a 16-bit hextet) when compared against `IPv6Address`.
- Incomparable types (`String` vs `U64`, `None` vs `U64`): ordered by Core's `FieldType` discriminant (`REQ-FIELD-VALUE-ORDER`), so `==` is `false`, `!=` is `true`, and `<`/`<=`/`>`/`>=` / `in low..high` follow the locked `FieldType` discriminant order.

## Flank state machine

- **State slots (O(1)):** `last` (pairwise previous sample + nanos + 64-bit packet ID), `arm` (oldest in-window `from:` sample), `next` (second-oldest in-window `from:` sample).
- **Pre-checks:** `when:` gate evaluated first (false/error → packet invisible); first occurrence of tracked field captured (absent → packet skipped); same `packet_id == last_packet_id` → returns `false` without mutating state (scoped flank guard).
- **Window predicates:** `elapsed_ns = (now_ns as i128) - (ref_ns as i128)`; unsigned 64-bit packet distance uses checked comparison (never wrapping on `now_id < ref_id`, which can occur in `FilterObserver`):
  - `is_too_old`: time `elapsed_ns > window`; packet `now_id > ref_id && (now_id - ref_id) > window` (backwards clock or `now_id <= ref_id` is **not** too old).
  - `can_fire_window`: time `0 <= elapsed_ns <= window`; packet `now_id >= ref_id && (now_id - ref_id) <= window` (negative elapsed time or `now_id < ref_id` **never** fires).
- **Armed mode (`from:` + `to:` and/or `by:`):**
  1. Expire `next` if too old; while `arm` is too old, promote `next`→`arm` (sets `promoted = true`, clears `next`) or clear `arm`.
  2. Fire iff `arm` valid, `can_fire_window(arm)`, `to:` holds (if set), and `by:` delta `current - arm` holds (if set).
  3. On fire: clear `arm` and `next` (do **not** offer firing sample as `from:`).
  4. On non-fire + `from:` matches `current`:
     - Packet window: fill `arm` if empty; else fill `next` only if `next.is_none() && !promoted`; drop 3rd `from:`.
     - Time window: maintain `arm` = earliest timestamp, `next` = second-earliest timestamp (tolerates non-monotonic timestamps and refills `next` after promote).
- **Pairwise mode:** fires iff `last.is_some() && can_fire_window(last)` and:
  - `changed`: `compare(last, current) != Ordering::Equal`
  - `by:`: checked `i64` delta `(current - last)` matches `by:`
  - `to:` alone (arrival): `to(current) && !to(last)`
  - `from:` alone (departure): `from(last) && !from(current)`
- **Storage update:** `last` always updated with `(current, nanos, packet_id)` after any evaluated sample.

## Completion kinds and contexts

Completion kinds: `Protocol (0)` · `Field (1)` · `FieldAlias (2)` · `Keyword (3)` · `Operator (4)` · `FlankArgument (5)`.

| Caret context | Offered candidates |
|---------------|--------------------|
| `Expression` (start of input, after `(`, `!`/`not`, `&&`/`||`/`and`/`or`, `$x {`, `when:`) | Stack names (`Protocol`, `Field`, `FieldAlias`) + keywords `false`, `flank`, `len`, `not`, `true` |
| `AnyName` (after `$`) | Stack names (`Protocol`, `Field`, `FieldAlias`) |
| `ValueName` (after `flank(` or `len(`) | `Field` and `FieldAlias` only (excludes `Protocol`) |
| `FlankArgument` (after `,` inside `flank(...)`, outside `when:`) | `by:`, `changed`, `from:`, `to:`, `when:`, `within:` |
| `AfterOperand` (after identifier outside `flank`/`len`/`$`, after slice `]`, after `len(...)` `)`) | Operators `!=`, `<`, `<=`, `==`, `>`, `>=`, `&&`, `||` + keywords `contains`, `in`, `matches`, `and`, `or` |
| `AfterTerm` (after literal outside list/flank/slice/range, after `)` of group/flank, after `}`) | Connectives `&&`, `||`, `and`, `or` |
| `Nothing` (after `==`/`in`/`within:`, inside `{ ... }` / `[ ... ]`, inside unterminated string, digit/dot-led word) | Empty list |

Closest-name suggestion distance & sort order (`FilterNameCatalog`):
- Sort order (`NameOrder`): case-insensitive ordinal using **uppercase folding** (`'A'..'Z'` before `'_'`), then ordinal tie-break.
- Algorithm: Optimal-string-alignment (insert, delete, substitute, adjacent transposition), case-insensitive, stack-allocated 3 rolling rows for target length ≤ 127.
- Maximum allowed edit distance: `1` for `len <= 4`, `2` for `len <= 10`, `3` for `len > 10`.
- Excludes exact ordinal match; accepts case-only mismatch; breaks ties by `NameOrder`.

## Skip-parse observer watch and lifecycle rules

- **Compile error precedence:** Scope detection (`NeedsFieldTree`) runs before symbol binding and multi-flank checks (`$unknown { nope }` → `NeedsFieldTree`); containerless protocol presence is checked left-to-right during emission.
- **Compiled constants (`true`, `false`, `root`, `!root`):** `is_always_match == false`, `watch == None`, `extraction_watch == None`, but `parse_demand == ParseDemand::fields(observer, FieldWatch::None)` (NOT `FramesOnly`), so every frame still receives a verdict and incomplete parses still report `RuntimeError`.
- **`watch` vs `extraction_watch` lazy expansion:**
  - `watch` (`FieldWatch::Only`, including flank-only targets): opens a lazy container only when the container itself is watched or shares an `IndexGroup` with a watched field.
  - `extraction_watch` (`FieldWatch::ForExtraction`, used by `ParseDemand` and pre-check): widens to every field of the owning protocols of all observed fields, opens all owning-protocol and undeclared/extension lazy containers (and all lazy containers when `packet.error` is watched), and keeps disjoint protocol-local lazy containers closed.
- **Forward-only streaming contract:** `FilterObserver` maintains **no `MatchCache`**, **no `OutOfOrder` guard**, and **no sticky poisoning** (frame faults clear at the next `begin_packet`). Re-feeding an already-committed packet ID via a new `begin_packet` returns `false` on a flank rather than a cached verdict; use field-tree `Filter` whenever random-access re-query of past flank verdicts is required.

## Runtime guard precedence

| Order | Condition | Outcome | Poisons filter? |
|-------|-----------|---------|-----------------|
| 1 | `is_always_match` | `Ok(true)` | No |
| 2 | `packet.stack() != filter.stack()` | `Err(RuntimeError)` (foreign stack) | No |
| 3 | `!packet.has_field_tree()` (`FieldTreeMode::Skip`) | `Err(NoFieldTree)` | No |
| 4 | `poison_error.is_some()` | `Err(sticky poison_error)` | Already poisoned |
| 5 | `enable_match_cache && cache hit` | `Ok(cached)` | No |
| 6 | `is_stateful && packet_id < highest_evaluated_id` | `Err(OutOfOrder)` | Yes (sticky) |
| 7 | `context.error.is_some()` (deferred string fault) | `Err(RuntimeError)` | Yes (sticky; classic & stateful) |
| 8 | Success | `Ok(result)` (stores cache & advances highest ID) | No |
