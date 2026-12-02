<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Limits — reference

Exact rules and texts of the limits library. Requirements: [limit](../../spec/requirements/limit.md). The register of
every bound of the product: [limits](limits.md).

## Example declaration

| Part | Value |
|------|-------|
| Key | `archive.maxEntrySize` |
| Unit | bytes |
| Default | 134,217,728 B (128 MiB) |
| Range | 1,024 B to 1,099,511,627,776 B (1 KiB – 1 TiB) |
| Off allowed · read-only | yes · no |
| Title | Largest archive entry |
| Description | The largest size of one entry that is read from an archive. |
| Reason | A hostile archive could otherwise claim an entry that uses all memory. |
| Benefit | A broken or hostile archive is refused with a clear message. |
| Smaller values | Entries above the value are refused: 1 MiB refuses a 2 MiB entry. |
| Larger values | More memory may be used per entry: 1 GiB lets a 900 MiB entry through. |
| Effect of off | Every entry is accepted and a hostile archive can use all memory. |

## Declaration defaults

| Item | Field or parameter | Default when omitted |
|------|--------------------|----------------------|
| Declaration | Off allowed | yes (`true`) |
| Declaration | Read-only | no (`false`) |
| Legacy-key declaration | Off allowed · read-only | fixed to yes · no |
| Composed unit | Word required | no (`false`) |
| Composed unit | Smallest minimum | 0 |
| Composed unit | Forbidden key suffixes | empty |
| Limit value | Unset / default value | active count `0` (never off) |

## Key grammar

| Part | Rule | Refusal detail |
|------|------|----------------|
| Shape | `group.name`: at least one dot; the last dot splits group and local name; neither is empty | `the key needs a group and a name, written group.name` |
| Group | Dot-separated segments; each starts with a lower-case ASCII letter, then lower-case ASCII letters and ASCII digits | `the group is lower case: segments of letters and digits that start with a letter, separated by dots` |
| Local name | A lower-case ASCII letter, then ASCII letters, ASCII digits, and `_` | `the name starts with a lower-case letter and has letters, digits, and _ only` |
| Unit suffix | Does not end with a forbidden suffix of its unit, compared with case; skipped only by the explicit legacy-key declaration (REQ-LIMIT-KEY-LEGACY) | `the name must not end with the unit word '{suffix}'; the unit belongs to the value, not the key` |
| Reserved names | None in this library; a store may reserve a group (the settings library reserves `default`) | — |

## Text rules

| Text | Field name in refusal | Holds | Rule |
|------|-----------------------|-------|------|
| Title | `Title` | A short name, the name shown in a user interface | At most 60 characters (Unicode scalar values), no final period |
| Description | `Description` | What the limit limits, when it matters, what the user influences | A sentence: ends with a period |
| Reason | `Reason` | Why the limit exists, in the user's words | A sentence |
| Benefit | `Benefit` | Why the limit is useful for the user | A sentence |
| Smaller values | `SmallerValues` | What smaller values mean, with an example that names a number | A sentence |
| Larger values | `LargerValues` | What larger values mean, with an example that names a number | A sentence |
| Effect of off | `OffEffect` | What can happen when the limit is switched off | A sentence |

Every text: not empty, not only whitespace, no control character ([characters](../domain/text.md#characters)). Checks run in
order: key (`{field}` is `key`), range (`minimum`), default (`defaultValue`), then the seven texts in the table order above,
and within each text in order: `the text is missing or empty`, `the text contains a control character`, then `the title has at
most 60 characters and no final period` (title) or `the text is a sentence and ends with a period` (the six sentences).
A refusal of the declaration reads `Limit '{key}': {detail} ({field}).`

## Range rules

`{field}` is `minimum` for the first three rows and `defaultValue` for the fourth.

| Rule | Refusal detail |
|------|----------------|
| Minimum ≥ 0 | `the minimum is negative` |
| Minimum ≤ maximum | `the minimum is above the maximum` |
| Minimum ≥ the smallest minimum of the unit | `the minimum for this unit is at least {n}` (`{n}` is the bare base-unit integer) |
| Minimum ≤ default ≤ maximum | `the default is outside the range of the limit` |

## Value grammar

```text
text   := ws* ( "off" | number gap? word? ) ws*      "off" in any letter case
number := digit ( "_"? digit )*                      no leading zero, except the number 0 itself
gap    := ( " " | tab )+
word   := one word of the unit, compared ignoring letter case
ws     := space | tab | carriage return | line feed
```

A unit with a required word refuses a bare number. A unit without words takes only the number. When a declaration calls its
unit's parser, it passes its own maximum (`LimitDefinition::maximum`) so that an overflow refusal inside the unit names that
maximum (`LimitUnit::parse`). Formatting of a unit writes
`0` in the base word (`0 B`, `0 ms`, or `0` without words) because every factor divides zero, and writes any positive value
in the largest word whose factor divides the value (`TableUnit::format`).

## Refusal texts

`{key}: ` precedes each text of rows 1–20 where the call names the key (REQ-LIMIT-STORE-FORMS); row 21 always carries
`{key}: ` on the live-value owner. `{example}` is the example of the unit; `{quote}` is the input quoted by
REQ-LIMIT-QUOTE-SAFE. Shape parsing checks empty and `off` before calling the unit, so `off` for a limit with off
disallowed produces row 2; range validation of an `Off` value produces row 20.

| Input | Text |
|-------|------|
| Empty or only whitespace | `empty value; write a whole number such as {example}` + `, or off` where the call is on a declaration that allows off |
| `off` in text where off is not allowed | `off is not accepted for this limit; write a whole number such as {example}` |
| A leading sign `+` or `-` | `no sign; write a whole number such as {example}` |
| `0x…` or `0X…` | `whole number in decimal digits expected, no hexadecimal form; write {example}` |
| Not starting with a digit (except `_`) | `expected a whole number with a unit; for example {example}` (unit with a required word) or `expected a whole number with an optional unit; for example {example}` |
| A misplaced `_` (leading, doubled, or trailing) | `misplaced digit separator; use _ only between two digits, for example 1_000` |
| A leading zero (new) | `no leading zero; write {suggestion}`, checked when the digits start with `0` (more than one character in the digit/separator run) and the value would otherwise be accepted (after `.`, `,`, `e`/`E`, 64-bit overflow, and unit-word resolution), where `{suggestion}` is the parsed 64-bit integer followed by ` {canonical word}` when a unit word was given (`010` → `10`, `00` → `0`, `0_100` → `100`, `007 MiB` → `7 MiB`) |
| A bare fraction where a word is required | `whole number with a unit expected, for example {example}` (1–18 fraction digits, whole part not overflowing) |
| A fraction with a decimal spelling of a binary word | `'{quote}' is a decimal unit and is not accepted; express the full quantity as a whole number in a binary unit` (1–18 fraction digits, whole part not overflowing) |
| A fraction whose base-unit value is an exact 64-bit integer | `whole number expected; use {exact value formatted in the unit}` (1–18 fraction digits, whole part not overflowing) |
| A fraction otherwise | `whole number expected; write a whole number in a smaller unit` (empty fraction `1.`, > 18 fraction digits, overflowing whole or base count, or not whole in base units; an unknown word or trailing text after a 1–18 digit fraction with a non-overflowing whole part reports its own row instead) |
| A decimal comma | `no decimal comma or thousands separator; separate digits with _, for example 1_000` |
| An exponent (`e` or `E` after digits) | `whole number expected, no exponent form; write all digits, for example 1_000_000` |
| A bare number where a word is required | `add a unit: {n} {second word} or {n} {first word}` (or `add a unit: {n} {first word}` when the unit has one word) |
| A decimal spelling of a binary word | `'{quote}' is a decimal unit and is not accepted; use {n} {binary word}` |
| An unknown word | `unknown unit '{quote}'; this value takes {unit name}: {words}` (`{words}` joined by `, ` smallest first), or `unknown unit '{quote}'; this value takes {unit name}: whole numbers without a unit` when the unit has no words |
| Text after the value | `unexpected text '{quote}' after the value` (`{quote}` after stripping leading spaces and tabs; reached when non-word text follows the number or any text follows a known unit word) |
| Too large for signed 64 bits | `too large; the largest value is {maximum}` (`{maximum}` formatted in the unit; checked after `.`, `,`, `e`/`E` and before unit resolution for digit overflow, and before multiplying by the factor) |
| Outside the range | `allowed {range}` |
| Off value validated where off is not allowed | `off is not accepted; allowed {range}` |
| A read-only limit set to another value | `{key}: the limit is read-only` (checked before the range) |

## Ready units

| Unit | Name | Example | Words (factor in base units) | Word required | Smallest minimum | Forbidden key suffixes |
|------|------|---------|------------------------------|---------------|------------------|------------------------|
| Count | counts | `10000` | none | no | 0 | none |
| Bytes | bytes | `256 MiB` | `B` 1, `KiB` 2¹⁰, `MiB` 2²⁰, `GiB` 2³⁰, `TiB` 2⁴⁰; refused: `KB`, `MB`, `GB`, `TB` | no | 0 | `Bytes`, `_bytes`, `KiB`, `MiB`, `GiB`, `TiB`, `Kib`, `Mib`, `Gib`, `Tib` |
| Duration | durations | `90 s` | `ms` 1, `s` 1,000, `min` 60,000, `h` 3,600,000, `d` 86,400,000, `w` 604,800,000 | yes | 1 | `Seconds`, `_seconds`, `Secs`, `Sec`, `Ms`, `_ms`, `Millis`, `Minutes`, `Mins`, `Hours`, `Hrs`, `Days`, `Weeks` |

A month and a year have no fixed length and are unknown words ([units](../domain/units.md)).

## Word rules

| Rule | Refusal detail |
|------|----------------|
| A word has 1 to 16 characters | `a word has 1 to 16 characters` |
| Characters: ASCII letters, `%`, `/` | `a word has ASCII letters, '%', or '/' only` |
| Does not start with `e` or `E` (reads as an exponent) | `the word starts with 'e', which reads as an exponent` |
| Factor ≥ 1 | `the factor is below 1` |
| The first word has the factor 1 | `the first word is the base unit and has the factor 1` |
| Each later factor is larger than the one before | `the factor does not rise` |
| No two words equal ignoring letter case | `the word appears twice (words compare ignoring case)` |
| Not equal ignoring case to a reserved decimal spelling of the set | `the spelling is reserved for a unit correction` |
| Binary ladder | `Ki Mi Gi Ti` before the base word, factors 2¹⁰ to 2⁴⁰; `K M G T` before the base word are refused with the binary word |
| Decimal ladder | `k M G T` before the base word, factors 10³ to 10¹² |
| Smallest minimum ≥ 0 | negative values refused |
| Unit name: 1 to 32 characters (Unicode scalar values), not whitespace-only, no control character | `Limit unit '{name}': the name has 1 to 32 characters and no control character.` |
| A required word needs at least one word (`wordRequired`) | `a unit without words cannot require a word` |
| A forbidden key suffix (`suffixes`): non-empty, ASCII letters, digits, `_` | `a key suffix is made of ASCII letters, digits, and _` |
| The example (`example`) parses as a value of the unit | `the example '{example}' is not a value of the unit: {problem}` |

A refusal of a word reads `Unit word '{word}': {detail}.`; of a unit (beyond the name and smallest-minimum rules above)
`Limit unit '{name}': {detail} ({parameter}).`

## Live value forms

| Target | Form of the live value | Read |
|--------|------------------------|------|
| Has 64-bit atomic load and store | One 64-bit atomic word | One atomic load, lock-free |
| Has 32-bit atomics with compare-and-swap, no 64-bit atomics | Two 32-bit halves and a version counter (a sequence lock): a writer claims an odd version by compare-and-swap, writes both halves, and makes it even | Load version, both halves, version again; retry when the versions differ or are odd; lock-free, no allocation |
| Has no 32-bit compare-and-swap | A short critical section around the 64-bit value, only on such a target | Inside the critical section |

On every target, concurrent writers keep the last change and every read returns a value that was set.

## Hit sentence

| Case | Result |
|------|--------|
| Valid event and change hint ending with `.` | `{trimmed event}. Limit: {formatted effective value} (setting {key}). {change hint}` (trailing whitespace and `.` stripped from event in any order) |
| Event empty, whitespace-only, or only periods and whitespace | Refused (`The event text has no words.`) |
| Change hint empty, whitespace-only, or not ending with `.` | Refused (`The change hint ends in a period.`) |

## Catalog check

Each reported problem carries the duplicated `key` and the `message` below.

| Case | Text |
|------|------|
| A key twice | `The key '{key}' appears twice; a key names one limit.` |
| A key n > 2 times | `The key '{key}' appears {n} times; a key names one limit.` |
