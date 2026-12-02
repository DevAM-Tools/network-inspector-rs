<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Tests — Filter

### TEST-FILTER-STANDALONE-TARGETS

- **Proves:** REQ-FILTER-STANDALONE
- **Class:** happy
- **Layer:** integration
- **Content:** A synthetic in-memory stack registers one protocol with typed fields and no protocol-pack library. A library developer compiles and evaluates a field-tree filter and a skip-parse filter observer against one frame on Windows x64, 32-bit x86, Linux x64, and WebAssembly. Both filters compile and return identical verdicts across all targets without linking any protocol pack or UI library. Catches accidental protocol-pack dependencies or target-gated public filter APIs.
- **State:** active · **Status:** ⬜

### TEST-FILTER-ERRORS-KINDS

- **Proves:** REQ-FILTER-ERRORS
- **Class:** happy
- **Layer:** unit
- **Content:** Every closed error kind in the filter error catalog (lexer, syntax, invalid value, unsupported feature, unknown field with and without suggestion, type mismatch, stack required, compiler error, callback failed, runtime error, out of order, no field tree, needs field tree) is constructed and formatted. Positioned errors carry a source span and format as `[<Kind>] at <Position> (length <Length>): <Message>`; unpositioned errors carry no source span and format as `[<Kind>]: <Message>`; unknown field with suggestion populates the quick-fix suggestion and includes `Did you mean '<Suggestion>'?`. Catches missing error kinds, swapped position fields, or inconsistent text formatting.
- **State:** active · **Status:** ⬜

### TEST-FILTER-ERRORS-SHARE

- **Proves:** REQ-FILTER-ERRORS
- **Class:** concurrency
- **Layer:** unit
- **Content:** One compiled `UnknownField` error value is shared concurrently across four reader threads that each read its error kind, message, source position, span length, suggestion, and formatted text 1,000 times. Every thread observes identical values without mutation or abort. Catches mutable shared error state or thread-unsafe formatting.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-CATALOG

- **Proves:** REQ-FILTER-LIMIT-CATALOG
- **Class:** happy
- **Layer:** unit
- **Content:** A library developer registers the filter limit catalog on a settings manager preloaded with one invalid persisted value for `filter.terms` (`0`) and then calls registration a second time. All three catalog declarations (`filter.maxExpressionLength`, `filter.nesting`, `filter.terms`) have unique keys and complete seven-part limit texts, the first registration returns one load warning and retains default `1,024`, the second registration is idempotent with zero warnings, and a stackless parse applies catalog defaults (`65,536` UTF-8 bytes, `64`, `1,024`). Catches duplicate catalog keys, non-idempotent registration, or dropped load warnings.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-LEN-DEFAULT

- **Proves:** REQ-FILTER-LIMIT-EXPRESSION-LEN
- **Class:** happy
- **Layer:** unit
- **Content:** A library developer compiles a filter expression against a stack without overriding `filter.maxExpressionLength`. The effective ceiling is `65,536` UTF-8 bytes, accepting a 100-byte expression and refusing a 65,537-byte expression with `InvalidValue` naming `filter.maxExpressionLength`. Catches missing default ceiling enforcement.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-LEN-ABOVE

- **Proves:** REQ-FILTER-LIMIT-EXPRESSION-LEN
- **Class:** error
- **Layer:** unit
- **Content:** An operator configures `filter.maxExpressionLength` to `10` and invokes field-tree compile, observer compile, stackless parse (with a name-span callback), and editor completion on a 15-byte ASCII expression (`   tcp && udp  `) and a multi-byte UTF-8 expression (`"😀😀a"` = 9 bytes against ceiling `4`). Every entry point refuses with `InvalidValue` naming `filter.maxExpressionLength`, exact UTF-8 byte count, and limit, with a valid UTF-8 character-boundary excess span, invoking the name-span callback zero times, and completion returns empty items with a zero-length replacement span at the caret. Catches tokenization or callback execution before checking expression length, or splitting multi-byte UTF-8 characters.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-LEN-RANGE

- **Proves:** REQ-FILTER-LIMIT-EXPRESSION-LEN
- **Class:** error
- **Layer:** unit
- **Content:** An operator attempts to configure `filter.maxExpressionLength` to `0` and to `2,147,483,648`. Both updates are refused with a range error naming the allowed range `1` to `2,147,483,647`. Catches missing hard-range validation on the expression-length limit.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-LEN-AT

- **Proves:** REQ-FILTER-LIMIT-EXPRESSION-LEN
- **Class:** boundary
- **Layer:** unit
- **Content:** An operator configures `filter.maxExpressionLength` to `12` and compiles an expression of exact length `12` (`tcp && !icmp`). Compilation succeeds without hitting the length limit. Catches off-by-one `>=` length checks.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-LEN-OFF

- **Proves:** REQ-FILTER-LIMIT-EXPRESSION-LEN
- **Class:** boundary
- **Layer:** unit
- **Content:** An operator sets `filter.maxExpressionLength` to `off` and parses a valid expression longer than `65,536` UTF-8 bytes (padded with spaces). Parsing succeeds without length refusal. Catches treating `off` as `0` or retaining a hard-coded 65,536 cap.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-NEST-DEFAULT

- **Proves:** REQ-FILTER-LIMIT-NESTING
- **Class:** happy
- **Layer:** unit
- **Content:** A library developer parses a nested expression against default limits. The default ceiling `64` accepts 64 nested parentheses around `tcp` and refuses 65 with positioned `SyntaxError` naming `filter.nesting`. Catches wrong default nesting ceiling.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-NEST-ABOVE

- **Proves:** REQ-FILTER-LIMIT-NESTING
- **Class:** error
- **Layer:** unit
- **Content:** An operator sets `filter.nesting` to `4` and parses `(((((tcp)))))`. Parsing fails with positioned `SyntaxError` pointing at the 5th `(` and naming `filter.nesting`, measured depth `5`, and limit `4`. Catches unbounded recursive descent or missing limit hit sentence.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-NEST-RANGE

- **Proves:** REQ-FILTER-LIMIT-NESTING
- **Class:** error
- **Layer:** unit
- **Content:** An operator attempts to configure `filter.nesting` to `0` and to `2,147,483,648`. Both updates are refused naming the allowed range `1` to `2,147,483,647`. Catches missing hard-range enforcement on nesting limit.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-NEST-AT

- **Proves:** REQ-FILTER-LIMIT-NESTING
- **Class:** boundary
- **Layer:** unit
- **Content:** An operator sets `filter.nesting` to `4` and parses `((((tcp))))`, `!!!!tcp`, and nested scopes/flank gates of exact depth `4`. All expressions parse without hitting the nesting limit. Catches off-by-one depth counting.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-NEST-OFF

- **Proves:** REQ-FILTER-LIMIT-NESTING
- **Class:** boundary
- **Layer:** unit
- **Content:** An operator sets `filter.nesting` to `off` and parses an expression nested 80 levels deep (`80` pairs of parentheses around `tcp`). Parsing succeeds without nesting refusal. Catches hard-coded 64-level cap when the limit is `off`.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-TERMS-DEFAULT

- **Proves:** REQ-FILTER-LIMIT-TERMS
- **Class:** happy
- **Layer:** unit
- **Content:** A library developer parses expressions against default limits. The default ceiling `1,024` accepts 1,024 `tcp` terms joined by `&&` and refuses 1,025 with positioned `SyntaxError` naming `filter.terms`. Catches wrong default term ceiling.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-TERMS-ABOVE

- **Proves:** REQ-FILTER-LIMIT-TERMS
- **Class:** error
- **Layer:** unit
- **Content:** An operator sets `filter.terms` to `2` and parses `tcp && udp && icmp`. Parsing fails at `icmp` with positioned `SyntaxError` naming `filter.terms`, measured count `3`, and limit `2`. Catches missing term-count enforcement or wrong error position.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-TERMS-RANGE

- **Proves:** REQ-FILTER-LIMIT-TERMS
- **Class:** error
- **Layer:** unit
- **Content:** An operator attempts to configure `filter.terms` to `0` and to `2,147,483,648`. Both updates are refused naming the allowed range `1` to `2,147,483,647`. Catches missing hard-range validation on term limit.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-TERMS-AT

- **Proves:** REQ-FILTER-LIMIT-TERMS
- **Class:** boundary
- **Layer:** unit
- **Content:** An operator sets `filter.terms` to `3` and parses `tcp && udp && icmp`. Parsing succeeds with exact count `3`. Catches off-by-one term counting.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LIMIT-TERMS-OFF

- **Proves:** REQ-FILTER-LIMIT-TERMS
- **Class:** boundary
- **Layer:** unit
- **Content:** An operator sets `filter.terms` to `off` and parses 1,100 `tcp` terms joined by `&&`. Parsing succeeds without term-count refusal. Catches hard-coded 1,024-term cap when the limit is `off`.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPILE-OPTIONS

- **Proves:** REQ-FILTER-COMPILE-OPTIONS
- **Class:** happy
- **Layer:** unit
- **Content:** A library developer parses `tcp && $udp { udp.dstport == 53 }` with a name-span callback and checks default compile options (match caching enabled, name-span callback absent). The callback receives UTF-8 byte spans `(0, 3)` as protocol name, `(8, 3)` as scope anchor, and `(14, 11)` as field path, and observer compilation accepts the same compile options. Catches dropped name spans, wrong name-span classification, or mismatched option defaults.
- **State:** active · **Status:** ⬜

### TEST-FILTER-CALLBACK-FAILURE

- **Proves:** REQ-FILTER-COMPILE-OPTIONS
- **Class:** error
- **Layer:** unit
- **Content:** A library developer supplies a name-span callback that fails with message `"editor boom"` during compilation of `tcp`. Compilation aborts cleanly and returns `CallbackFailed` whose message includes `"editor boom"`, without aborting the process or leaking partial state. Catches uncaught callback failures escaping compilation.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LEXER-DISAMBIGUATE

- **Proves:** REQ-FILTER-LEXER-TOKENS
- **Class:** happy
- **Layer:** unit
- **Content:** Expressions exercising every disambiguation case (`0xFF`, `0b1010`, `0o755`, `00:11:22:33:44:55` and `0b:11:22:33:44:55` MAC, `00:11:22` and `0b:cd` hex bytes, `fe80::1`, `::1`, and `0b::1` IPv6, `192.168.1.1` IPv4, `1..10` range, `3.14` float, `-2` and `-0` signed integer, `1_000ms` duration, `udp.payload[10:12]` bracket mode, `"a\n\r\t\0\"\\z"` escapes, `AND`/`&`/`&&`, `OR`/`|`/`||`, `NOT`/`!`, dotted `tcp.flank` identifier) are parsed. Every token is classified unambiguously according to the disambiguation order without `0b:` radix collisions, bracket hex misreads, or keyword collisions on dotted paths. Catches lexer ambiguity between `0b:` MAC/IPv6 vs binary integers, ranges, floats, slices, and keywords.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LEXER-ERRORS

- **Proves:** REQ-FILTER-LEXER-TOKENS
- **Class:** error
- **Layer:** unit
- **Content:** Malformed inputs `ip.src = 10.0.0.1`, `.foo`, `- foo`, `@`, `"😀"` invalid char `§` (multi-byte UTF-8 length), `"open`, `"trailing\`, `300.1.1.1`, and `::1::2` are lexed. Lone `=`, `.`, `-`, `@`, `§` (with full multi-byte UTF-8 span length), and unterminated string/escape return positioned `LexerError`; malformed IPv4/IPv6 return positioned `InvalidValue`; lenient tokenization on `udp.port == "abc` stops before the quote and reports an unterminated string while `udp.port =` reports not inside a string. Catches silent acceptance of `=` assignment, split multi-byte UTF-8 error spans, or broken caret-in-string detection.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LITERALS-VALUES

- **Proves:** REQ-FILTER-LITERALS
- **Class:** happy
- **Layer:** unit
- **Content:** Literals `0`, `1_000`, `0xFFFF_FFFF_FFFF_FFFF`, `0b1010_0101`, `0o755`, `-9223372036854775808`, `3.14`, `1_000.5`, `"hi"`, `true`, `false`, `00:1A:2B:3C:4D:5E`, `10.0.0.1`, `2001:db8::1`, `DE:AD:BE:EF`, and flank windows `5ns`, `2us`, `10ms`, `1.5s`, `2m`, `1h`, `1packet`, `50packets` are parsed. Every literal converts to its exact typed value (unsigned 64-bit integer for non-negative integers, signed 64-bit integer for negative integers, 64-bit float, string, boolean, address, byte array) and exact nanosecond/packet window. Catches sign/radix mis-typing or `_` separator rejection in floats or durations.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LITERALS-SEPARATORS

- **Proves:** REQ-FILTER-LITERALS
- **Class:** error
- **Layer:** unit
- **Content:** Radix integer literals with digit separators (`0x4_0`, `0b1_0`, `0o7_0` valid; `0x_40`, `0b1__0`, `0o70_`, `0x40_` invalid) and malformed hex bytes (`de:a`, `zz:11`) are parsed. Separators strictly between digits succeed while leading, doubled, or trailing separators and malformed hex pairs fail with positioned errors. Catches permissive separator stripping that accepts malformed radix literals.
- **State:** active · **Status:** ⬜

### TEST-FILTER-LITERALS-OVERFLOW

- **Proves:** REQ-FILTER-LITERALS
- **Class:** boundary
- **Layer:** unit
- **Content:** Boundary and invalid literals `0x1_0000_0000_0000_0000`, `18446744073709551616`, `-9223372036854775809`, `0x`, `within: 1.5packets`, `within: 5S`, and `within: 3000000h` (exceeding `2^63 - 1` ns) are parsed. Every overflow or malformed literal fails with positioned `InvalidValue` (or `SyntaxError` for case-mismatched `5S`), never wrapping or saturating to an infinite window. Catches silent wrap-around or saturating float-to-integer window conversion.
- **State:** active · **Status:** ⬜

### TEST-FILTER-GRAMMAR-PRECEDENCE

- **Proves:** REQ-FILTER-GRAMMAR
- **Class:** happy
- **Layer:** unit
- **Content:** Expressions combining `||`, `&&`, `!`, parentheses, `true`/`false`, bare presence, all six comparisons, multi-value sets `in {80, 443}`, ranges `in 1024..65535`, `contains`, `matches`, byte slices `eth.src[0:3]`, and `LEN(udp.payload)` (including a field named `len` without `(` and `tcp.window_size`) are parsed. Precedence binds `!` tighter than `&&` tighter than `||`, left-associatively, and every valid construct produces its parsed syntax tree without error. Catches inverted precedence or misclassifying `len`/`window` fields as keywords.
- **State:** active · **Status:** ⬜

### TEST-FILTER-GRAMMAR-REGEX-LINEAR

- **Proves:** REQ-FILTER-GRAMMAR
- **Class:** happy
- **Layer:** unit
- **Content:** A library developer compiles a nested-quantifier regular expression `^(a+)+$` and evaluates it against an adversarial non-matching 61-character string (`60` copies of `a` followed by `b`), and also attempts to compile backtracking-only lookaround `(?=^(a+)+$)` and backreference `(a)\1`. The linear-time pattern completes in linear time returning `false` without stalling or poisoning, while lookaround and backreference patterns fail compilation with positioned `InvalidValue`. Catches exponential ReDoS backtracking or silently accepting unsupported backtracking syntax.
- **State:** active · **Status:** ⬜

### TEST-FILTER-GRAMMAR-REFUSED

- **Proves:** REQ-FILTER-GRAMMAR
- **Class:** error
- **Layer:** unit
- **Content:** Invalid expressions `tcp.port in {}`, `eth.src[3:3] == 00:11`, `eth.src[4:2] == 00:11`, `eth.src[0:2]` (bare slice), `len(udp.payload)` (bare len), `http.host matches "[unclosed"`, `http.host matches "(?=a)a"`, `tcp udp` (trailing token), `let x == 1`, `where tcp`, `step 1`, `seq(a, b)`, `stream(a)`, `window(a)`, and `nav(a)` are parsed. Empty sets, bare slices/len, and trailing tokens fail with `SyntaxError`; empty/reversed slices and invalid or backtracking-only regular expressions fail with `InvalidValue`; removed v1 words fail with `UnsupportedFeature`. Catches accepting removed v1 syntax or deferring invalid pattern/slice checks to evaluation.
- **State:** active · **Status:** ⬜

### TEST-FILTER-SCOPE-SYNTAX

- **Proves:** REQ-FILTER-SCOPE-SYNTAX
- **Class:** happy
- **Layer:** unit
- **Content:** Scope expressions `$udp { udp.dstport == 53 }`, `$udp[0] { udp.srcport == 1234 && udp.dstport == 53 }`, and nested `$outer { $inner[1] { inner.x == 1 } }` are parsed. Valid scopes succeed, count each body against `filter.nesting`, report anchors as scope anchors, and mark the program as requiring a field tree; invalid `$udp[-1] { tcp }`, `$ { tcp }`, and `$udp { tcp` fail with positioned `InvalidValue` or `SyntaxError`. Catches negative occurrence indices or missing field-tree requirement flag.
- **State:** active · **Status:** ⬜

### TEST-FILTER-FLANK-SYNTAX

- **Proves:** REQ-FILTER-FLANK-SYNTAX
- **Class:** happy
- **Layer:** unit
- **Content:** Flank expressions covering all valid combinations — armed (`from: 0, to: >= 5, by: >= 2, within: 10ms, when: tcp`), pairwise arrival (`to: 5, within: 5packets`), pairwise departure (`from: 5, within: 5packets`), pairwise delta (`by: != 0, within: 1s`), explicit `changed`, bare default (`flank(x, within: 1s)`), reordered args, and duplicate arg override — are parsed. Armed vs pairwise classification matches the rules, the program is marked stateful, and `when:` counts one nesting level. Catches argument-order sensitivity or wrong armed/pairwise classification.
- **State:** active · **Status:** ⬜

### TEST-FILTER-FLANK-SYNTAX-ERRORS

- **Proves:** REQ-FILTER-FLANK-SYNTAX
- **Class:** error
- **Layer:** unit
- **Content:** Invalid flank expressions `flank(x, to: 1)` (missing `within:`), `flank(x, changed, from: 1, within: 1s)`, `flank(x, to: 5, by: 1, within: 1s)` (`by:` + `to:` without `from:`), `flank(x, by: 1.5, within: 1s)` (non-integer `by:`), and `flank(x, unknown: 1, within: 1s)` are parsed. Each fails with positioned `SyntaxError` (covering the whole flank for cross-arg errors) or `InvalidValue` (on the `by:` literal). Catches accepting contradictory flank argument combinations.
- **State:** active · **Status:** ⬜

### TEST-FILTER-NAME-SPANS-PREFIX

- **Proves:** REQ-FILTER-NAME-SPANS
- **Class:** happy
- **Layer:** unit
- **Content:** Expressions `tcp && len( udp.payload ) > 0 && eth.src[0:3] == 00:11:22 && $ip { flank(ip.ttl, within: 1s) }`, `udp && tcp.po == ` (`tcp.po` as field path), `len(udp.pay` (`udp.pay` as incomplete), and lex-failing `udp && @` are parsed with a name-span callback. Every bare identifier span is reported with exact UTF-8 byte offset, length, and kind (protocol name, field path, scope anchor, and incomplete for trailing incomplete identifiers), and prefix spans are delivered even when lexing or parsing fails; if the callback fails on the first span, no second span is delivered and `CallbackFailed` overrides any subsequent syntax error. Catches offset skew on whitespace inside `len(...)`, missing partial-parse spans, or swallowed callback errors.
- **State:** active · **Status:** ⬜

### TEST-FILTER-BINDING-ORDER

- **Proves:** REQ-FILTER-BINDING
- **Class:** happy
- **Layer:** unit
- **Content:** A stack registers protocol `udp` with same-named container field `udp`, canonical fields `udp.srcport` and `udp.dstport`, and alias `udp.port` spanning both ports. Compiling `udp`, `udp.srcport == 53`, `udp.port == 53`, and case-mismatched `UDP` resolves `udp` as protocol (with container field `udp`), `udp.srcport` as canonical field, `udp.port` flattened to both member field identifiers, and rejects `UDP` as `UnknownField` with suggestion `udp`. Catches wrong resolution priority or case-insensitive field binding.
- **State:** active · **Status:** ⬜

### TEST-FILTER-BINDING-ERRORS

- **Proves:** REQ-FILTER-BINDING
- **Class:** error
- **Layer:** unit
- **Content:** Expressions `udp == 53`, `len(udp) > 0`, `flank(udp, changed, within: 1s)`, `flank(http.host, by: 1, within: 1s)` (string field), `flank(mixed.alias, by: 1, within: 1s)` (alias containing one integer and one string field), and `len(udp.srcprot) > 0` are compiled. Protocol value operands and non-integer `by:` targets (including mixed aliases) fail with `TypeMismatch` positioned on the bare name; `len(udp.srcprot)` fails with `UnknownField` positioned on `udp.srcprot` (not `len(...)`) with suggestion `udp.srcport`. Catches missing alias-member integer checks or misaligned error spans.
- **State:** active · **Status:** ⬜

### TEST-FILTER-BINDING-SCOPE-PATHS

- **Proves:** REQ-FILTER-BINDING
- **Class:** error
- **Layer:** unit
- **Content:** Expressions `$udp { srcport == 53 }` (relative field name inside scope), `$  udpp { true }` (whitespace between `$` and unknown anchor), `flank(ip.ttl, changed, within: 1s, when: nope)` (unknown field inside flank gate), and `udp.paylod[0:2] == 00:01` (misspelled slice target) are compiled by both compilers. Relative names inside scopes fail with `UnknownField`, whitespace-padded broken anchors highlight strictly `udpp` (not `$  `), and misspelled targets carry exact bare-name spans and closest-name suggestions in both compilers. Catches implicit relative scope resolution or mis-anchored error spans.
- **State:** active · **Status:** ⬜

### TEST-FILTER-PRUNING-RULES

- **Proves:** REQ-FILTER-PRUNING-SOUNDNESS
- **Class:** happy
- **Layer:** unit
- **Content:** Presence pruning is tested against a populated packet index for `tcp && !udp` (returns `tcp` bitmap), `tcp || !udp` (unprunable), `udp.dstport != 53` (returns `udp.dstport` group bitmap), a standalone auto-grouped field `udp.solo == 1` (prunable via its auto-assigned index group), `udp.port == 53` (returns union of `udp.srcport` and `udp.dstport`), `$udp { udp.dstport == 53 }` (returns intersection of `udp` and `udp.dstport`), `root` protocol (unprunable), `flank(udp.dstport, changed, within: 1s)` (unprunable), an unindexed packet identifier (unprunable, treated as a candidate), a rolled-back packet identifier (unprunable), an alias on a custom index reader omitting a member bitmap (unprunable), and an index from a different stack (unprunable). Every matching packet stays inside the candidate set and unsafe cases refuse pruning. Catches false-negative pruning that drops matching packets.
- **State:** active · **Status:** ⬜

### TEST-FILTER-PRUNING-LIVE

- **Proves:** REQ-FILTER-PRUNING-MODES
- **Class:** boundary
- **Layer:** unit
- **Content:** A stateless filter `udp && udp.dstport == 53` builds bulk candidates on a 1,000-packet index and then runs per-packet presence candidate checks across 10,000 live 64-bit packet identifiers (including newly appended packets and identifiers above `2^32`) as well as against a custom changing index reader. Bulk candidates equal the exact superset, live per-packet queries allocate zero heap bytes after warmup, observe newly indexed packets immediately, query custom readers without stale caching, and hold no strong reference keeping a dropped index alive. Catches per-packet bitmap cloning, stale custom-reader caching, 32-bit packet-identifier truncation, or index memory leaks.
- **State:** active · **Status:** ⬜

### TEST-FILTER-PRUNING-ALTERNATING

- **Proves:** REQ-FILTER-PRUNING-MODES
- **Class:** boundary
- **Layer:** unit
- **Content:** One compiled stateless filter queries a live packet index as it grows from `1` past the `65,536` Roaring container boundary to `70,000` packets, and then alternates per-packet presence candidate checks between two disjoint indices on the same stack (index A covering identifiers `0..5` and index B covering `6..11`). Newly indexed packets across container boundaries answer accurately immediately, and alternating indices answer strictly from the index passed to each call while treating uncovered identifiers as candidates. Catches stale container-pointer caching or cross-index plan leakage.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPARE-COERCION

- **Proves:** REQ-FILTER-COMPARE
- **Class:** happy
- **Layer:** unit
- **Content:** Comparisons evaluate booleans (`true`/`false`) against unsigned 64-bit integer, signed 64-bit integer, and 64-bit float (`1`/`0`/`1.0`), signed 64-bit integers against unsigned 64-bit integers and 64-bit floats, incomparable string against unsigned 64-bit integer (`==` false, `!=` true), `in { ... }` sets and `in low..high` ranges with mixed numeric types, 6-pair MAC literal against a 6-byte raw byte-array field, and 8-pair hex-byte literal against an IPv6 address field. Every coercion and dual colon-literal reading matches exact comparison semantics. Catches strict same-type equality breaking `flag == 1` or 6-byte/8-hextet literal matching.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPARE-COLON-PARITY

- **Proves:** REQ-FILTER-COMPARE
- **Class:** happy
- **Layer:** unit
- **Content:** Expressions using colon literals across equality, set membership, and ranges (`eth.dst[0:6] == 00:11:22:33:44:55`, `eth.dst[0:6] in {00:11:22:33:44:55}`, `eth.dst[0:6] in 00:11:22:33:44:54..00:11:22:33:44:56`, and `ipv6.src == 01:02:03:04:05:06:07:08`) are evaluated through both a field-tree filter and a skip-parse observer on matching frames. Both evaluation paths return `true` for every expression. Catches dual colon-literal normalization implemented in only one evaluation engine.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPARE-ABSENT

- **Proves:** REQ-FILTER-COMPARE
- **Class:** boundary
- **Layer:** unit
- **Content:** A packet lacking `tcp` fields and containing a raw byte field `udp.payload` is evaluated against `tcp.srcport == 53`, `tcp.srcport != 53`, `tcp.srcport in {1, 2}`, `tcp.srcport in 1..2`, `len(tcp.payload) == 0`, `tcp.payload[0:1] == 00`, `tcp.status contains "ok"`, `udp.payload contains "dead"`, and `udp.payload matches ".*"`. Every predicate evaluates to `false` with no runtime error. Catches absent fields matching `!=` or `len(...) == 0`, or string predicates erroneously coercing byte arrays.
- **State:** active · **Status:** ⬜

### TEST-FILTER-ACCESSORS-SLICE-LEN

- **Proves:** REQ-FILTER-ACCESSORS
- **Class:** happy
- **Layer:** unit
- **Content:** Byte slices `[start:end]` and `len(...)` are evaluated on byte arrays, strings (ASCII and multi-byte UTF-8), boolean (1 B), IPv4 address (4 B), MAC address (6 B), signed 64-bit integer / unsigned 64-bit integer / 64-bit float / timestamp / EUI-64 (8 B), IPv6 address / UUID (16 B), valueless container fields, and an out-of-range 64-bit slice bound `[0:4294967296]`. Slices produce exact big-endian network bytes, `len(...)` produces exact wire/UTF-8 byte lengths, out-of-bounds slices (including 64-bit bounds above 32-bit address space) and valueless containers return non-match without error, and slicing a faulting deferred string returns non-match without triggering the formatter while `==` and `len(...)` report `RuntimeError`. Catches little-endian slice bugs, 32-bit slice-bound truncation, UTF-16 length counting, or realizing deferred strings during slicing.
- **State:** active · **Status:** ⬜

### TEST-FILTER-EVAL-SHORT-CIRCUIT

- **Proves:** REQ-FILTER-EVAL-TREE
- **Class:** happy
- **Layer:** unit
- **Content:** Field-tree evaluation runs on `false && bad.str == "x"` (short-circuits without error), `true || bad.str == "x"` (short-circuits without error), `bad.str == "x" && tcp` (stops on error without evaluating `tcp`), multi-occurrence fields and alias groups (matches if any occurrence matches), valueless container field presence (matches), containerless protocol presence (matches via owner scan), lazy container inside a scope (eager match skips materialization; non-match materializes), and 10,000 steady-state evaluations (zero heap allocations, packet references cleared on unbind). Catches broken short-circuiting, eager over-materialization, or per-packet allocations.
- **State:** active · **Status:** ⬜

### TEST-FILTER-EVAL-LAZY

- **Proves:** REQ-FILTER-EVAL-TREE
- **Class:** happy
- **Layer:** unit
- **Content:** A synthetic protocol emits a lazy container whose child field is owned either by the same protocol or by a second protocol (extension container), alongside a sibling protocol with its own lazy container. Evaluating `false && lazy.value == 53`, `true || lazy.value == 53`, or a sibling protocol's filter leaves the unrelated lazy container unpopulated; evaluating `lazy.value == 53` populates the target container exactly once on both hit and miss; and evaluating an extension-owned lazy field returns identical verdicts before and after full packet materialization. Catches over-materializing unrelated containers or missing extension-owned lazy fields.
- **State:** active · **Status:** ⬜

### TEST-FILTER-SCOPE-BFS

- **Proves:** REQ-FILTER-SCOPE-EVAL
- **Class:** happy
- **Layer:** unit
- **Content:** A packet with two nested UDP layers (outer `src=1000, dst=53`, inner `src=2000, dst=5353`) plus a lazy child anchor is evaluated against `$udp[0] { udp.dstport == 53 }` (true), `$udp[1] { udp.dstport == 5353 }` (true), `$udp[2] { udp.dstport == 53 }` (false, no error), `$udp[18446744073709551615] { true }` (maximum 64-bit occurrence index returns false without overflow), `$udp { udp.srcport == 1000 && udp.dstport == 5353 }` (false — split across layers), nested `$outer { $inner[0] { inner.val == 7 } }` (true), and a protocol scope inside a packet with an index (whole-packet index does not bleed into subtree presence). Catches depth-first instead of breadth-first ordering, 64-bit occurrence overflow, cross-layer field leakage, or un-restored domains after nested scopes.
- **State:** active · **Status:** ⬜

### TEST-FILTER-SCOPE-LAZY-RECOVERY

- **Proves:** REQ-FILTER-SCOPE-EVAL
- **Class:** error
- **Layer:** unit
- **Content:** A packet with a second anchor inside an unpopulated lazy container is evaluated against `$lazy[1] { true }` before and after full materialization (both return `true`); a containerless protocol scope `$noctr { noctr.value == 1 }` evaluates via owner matching without error; an existential scope `$scoped { bad.str == "x" || flank(scoped.v, changed, within: 1s) }` where hit 0 faults on `bad.str` stops immediately on hit 0 without evaluating hit 1 or advancing the flank; and a filter `$scoped { bad.str == "x" } || eth.type == 2048` that faults inside the scope and poisons the filter is reset and evaluated against a subsequent packet matching `eth.type == 2048` (returns `true`, confirming the whole-packet domain was restored on fault exit). Catches missing lazy anchor expansion at non-zero indices, continuing past an existential-hit fault, or leaked narrowed scope domains after runtime faults.
- **State:** active · **Status:** ⬜

### TEST-FILTER-FLANK-ARMED

- **Proves:** REQ-FILTER-FLANK-EVAL
- **Class:** happy
- **Layer:** unit
- **Content:** Packet sequences drive armed flanks covering: cross-intermediate transition (`1, 9, 2` with `from: 1, to: 2, within: 5packets` fires on `2`), no double-fire while staying in `to:`, re-arm only on a later `from:`, armed start expiry promoting the next candidate (both packet-window without post-promote refill and time-window with earliest-timestamp ranking), 2-slot limit dropping 3rd `from:`, armed `from: + by:` and `from: + to: + by:` (staying armed when `to:` matches but `by:` fails), `when:` gate hiding packets while identifiers still count, and scoped existential flank advancing only once per packet on first BFS anchor. Every packet verdict matches the exact state-machine rules. Catches missing next-candidate promotion, double-firing in `to:`, or per-hit state mutation inside scopes.
- **State:** active · **Status:** ⬜

### TEST-FILTER-FLANK-PAIRWISE-EDGE

- **Proves:** REQ-FILTER-FLANK-EVAL
- **Class:** boundary
- **Layer:** unit
- **Content:** Packet sequences drive pairwise flanks (`to:` arrival with re-entry, `from:` departure, `changed`, `by:` exact/relational positive/negative/zero delta), time-window backwards timestamps (later packet identifier with earlier timestamp neither fires nor expires the armed start), signed 64-bit delta overflow (signed 64-bit maximum minus `-1` and unsigned 64-bit maximum returning false without wrapping), and absent tracked field (skipped without altering previous sample or armed start). Every edge case produces the exact non-wrapping verdict. Catches backwards-clock expiry bugs, wrapping delta overflow, or absent fields corrupting previous samples.
- **State:** active · **Status:** ⬜

### TEST-FILTER-FLANK-EDGE-SLOTS

- **Proves:** REQ-FILTER-FLANK-EVAL
- **Class:** boundary
- **Layer:** unit
- **Content:** Packet sequences drive subtle armed and timestamp boundaries: overlapping `from: < 10, to: >= 5` on constant `7, 7, 7, 7` (alternates `false, true, false, true` because a firing sample never re-arms), inclusive zero-delta `from: 0, by: <= 2` on `0, 0, 0, 0` (alternates `false, true, false, true`), three time-window `from:` arrivals testing displacement earlier-than-arm, between-arm-and-next, and newer-than-both, and a pairwise `changed` with `within: 1ns` across signed timestamp extremes (signed 64-bit maximum then signed 64-bit minimum, returning `false` without overflow). Catches re-arming on firing samples, wrong time-slot ranking, or 64-bit timestamp subtraction overflow.
- **State:** active · **Status:** ⬜

### TEST-FILTER-MATCH-CACHE-VIEWS

- **Proves:** REQ-FILTER-MATCH-CACHE
- **Class:** boundary
- **Layer:** unit
- **Content:** A stateful flank filter evaluates packets with 64-bit identifiers `0..5` (including identifiers above `2^32`) and re-queries an earlier evaluated packet (returns cached verdict without `OutOfOrder` or re-advancing state); live evaluated-packet and matched-packet views distinguish evaluated-false from unevaluated packets and reflect new stores immediately; state reset clears both bitmaps and evaluated count to 0; and a stateless filter compiled with match caching disabled evaluates packets while keeping evaluated count at `0` and empty bitmaps. Catches conflating false with unknown, replaying flank trackers on re-query, or retaining history when caching is disabled.
- **State:** active · **Status:** ⬜

### TEST-FILTER-MATCH-CACHE-STATEFUL

- **Proves:** REQ-FILTER-MATCH-CACHE
- **Class:** boundary
- **Layer:** unit
- **Content:** A stateful `flank` filter and a filter derived from it are both compiled with match caching explicitly disabled, and a stateless filter evaluates a packet carrying an invalid/unassigned packet identifier. Both the original and derived stateful filters still cache verdicts and serve repeated queries without advancing flank state, while the unassigned-identifier packet evaluates normally without storing an entry or incrementing evaluated count. Catches disabling caching on stateful or derived stateful filters, or caching invalid packet identifiers.
- **State:** active · **Status:** ⬜

### TEST-FILTER-OBSERVER-COMPILE

- **Proves:** REQ-FILTER-OBSERVER-COMPILE
- **Class:** happy
- **Layer:** unit
- **Content:** Expressions covering classic predicates, `"root"` and `!root` / `false` compiled constants (keeping field-extraction parse demand rather than frames-only), alias-group predicates, and a single `flank(...)` with a `when:` gate compile as skip-parse observers; `$udp { udp.dstport == 53 }`, `$unknown { nope == 1 }` (scope check precedes binding), `flank(x, within: 1s, when: $udp { udp.dstport == 53 })`, and a containerless protocol presence return `NeedsFieldTree`; and `flank(a, within: 1s) && flank(b, within: 1s)` returns positioned `SyntaxError`. Catches accepting unsupported scope/containerless/multi-flank expressions or collapsing constant observers to frames-only demand.
- **State:** active · **Status:** ⬜

### TEST-FILTER-OBSERVER-EQUIV

- **Proves:** REQ-FILTER-OBSERVER-COMPILE
- **Class:** boundary
- **Layer:** unit
- **Content:** An alias group with member 1 (matching value) and member 2 (faulting deferred string) is delivered to a skip-parse observer in reverse order (member 2 first, member 1 second), and a flank over an alias receives member 2 before member 1. The observer matches member 1 without surfacing member 2's fault and captures member 1 as the flank sample, matching field-tree evaluation exactly. Catches parse-order divergence between observer and field-tree filters on alias groups.
- **State:** active · **Status:** ⬜

### TEST-FILTER-OBSERVER-LIFECYCLE

- **Proves:** REQ-FILTER-OBSERVER-LIFECYCLE
- **Class:** happy
- **Layer:** unit
- **Content:** A skip-parse observer exposes exact field watch (including flank-only targets inside lazy containers), lossless extraction watch (accepting strictly the watched fields with zero spurious callbacks for unrelated sibling fields while precomputing O(1) lazy-container expansion that opens matching shared-group, declared-group, owning-protocol local, and open/undeclared extension lazy containers while keeping disjoint declared-group containers—even within the same protocol—and foreign protocol-local lazy containers closed), and field-extraction parse demand (versus the always-match observer returning frames-only demand and shared across threads); processes packet-start, field-visit, packet-end, and verdict-read calls across classic, `false && faulting.str == "x"` (short-circuits to false with no error), repeated verdict reads on a flank frame (idempotent verdict, single advance), an unread flank frame committed automatically at the start of the next packet with the prior frame's identifier and timestamp (no phantom commit on the very first packet), state reset clearing flank history, and 10,000 steady-state frames with zero heap allocations. Catches lost unread flank commits, spurious sibling callbacks, missing flank-target extraction watch, double-advancing on repeated reads, or per-packet allocations.
- **State:** active · **Status:** ⬜

### TEST-FILTER-OBSERVER-FLANK-PARITY

- **Proves:** REQ-FILTER-OBSERVER-LIFECYCLE
- **Class:** happy
- **Layer:** unit
- **Content:** Skip-parse observers compiled for `udp.srcport == 53 && flank(ip.ttl, changed, within: 1s)` (with port switching from `99` on packet 0 to `53` on packet 1), `udp.srcport == 53 || flank(...)`, `!flank(...)`, and `flank(probe.a, from: 1, to: 2, within: 10packets, when: probe.b == 1)` run alongside identical field-tree filters on the same packet sequences. Every frame produces bit-identical verdicts across both paths, short-circuited `flank` terms do not advance on unreached frames, `when:` misses do not consume the flank sample, and flank leaf latches do not leak into subsequent frames. Catches short-circuit or latch-reset divergence between observer and field-tree flank evaluation.
- **State:** active · **Status:** ⬜

### TEST-FILTER-OBSERVER-INCOMPLETE

- **Proves:** REQ-FILTER-OBSERVER-LIFECYCLE
- **Class:** error
- **Layer:** unit
- **Content:** A parse begins a packet, delivers partial fields, and ends with an incomplete observation. Reading the verdict fails with `RuntimeError` ("Incomplete field observation."), does not advance the flank tracker, and starting the subsequent packet clears the failure for the next frame while keeping prior flank history intact. Catches turning an aborted/incomplete parse into a false non-match or corrupting flank state.
- **State:** active · **Status:** ⬜

### TEST-FILTER-OBSERVER-FAULT-PARITY

- **Proves:** REQ-FILTER-OBSERVER-LIFECYCLE
- **Class:** error
- **Layer:** unit
- **Content:** Expressions combining a faulting deferred string with boolean reachability (`info contains "x"`, `len(info) > 0`, `info` presence, `true || info contains "x"`, `false && info contains "x"`, `b == 1 || info contains "x"`, `info contains "x" || b == 1`), a negated `!tcp` observer on an incomplete observation, and a runtime fault followed by a clean next frame are compared against field-tree filters. Observer fault reachability matches field-tree evaluation on every combination, `!tcp` on an incomplete observation fails with `RuntimeError` instead of returning `true`, and a frame fault clears on the next frame without poisoning the observer. Catches eager fault surfacing on unreached leaves, negated incomplete false-positives, or sticky observer poisoning.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPILE-EMPTY

- **Proves:** REQ-FILTER-COMPILE-ENTRY
- **Class:** happy
- **Layer:** unit
- **Content:** Compiling `""` and `"   "` without a stack for both field-tree filters and skip-parse observers returns the always-match singleton (always-match status true, empty expression, absent stack, zero evaluated count, matching even a skip-tree packet, no-op state reset, shareable across threads); compiling `"tcp"` without a stack returns `StackRequired`; and stackless parsing of `"unknown.field == 1"` without a stack succeeds while compiling against a stack returns `UnknownField`. Catches requiring a stack for empty filters or binding names during stackless parsing.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPILE-ALWAYS-THREADS

- **Proves:** REQ-FILTER-COMPILE-ENTRY
- **Class:** concurrency
- **Layer:** unit
- **Content:** Two worker threads concurrently evaluate the shared always-match filter singleton against a parsed packet, invoke state reset, and read evaluated count 10,000 times each. Every call returns `true` with `0` evaluated count and unpoisoned state without races or mutation. Catches hidden mutable state on the always-match singleton.
- **State:** active · **Status:** ⬜

### TEST-FILTER-GUARDS-ORDER

- **Proves:** REQ-FILTER-RUNTIME-GUARDS
- **Class:** error
- **Layer:** unit
- **Content:** A compiled filter evaluates a packet from another stack (returns `RuntimeError` before consulting cache, poisoned status stays false), a skip-tree packet (returns `NoFieldTree`, poisoned status stays false), and then a valid packet (matches normally). Next, a stateful filter evaluates packets `0` and `5`, re-queries `0` (cache hit, succeeds), then receives uncached packet `3` (returns `OutOfOrder` and marks the filter poisoned, sticky on both new packet `6` and previously cached packet `0` while preserving pre-poison evaluated/matched cache bitmaps). Finally, state reset clears poison, cache, highest identifier, and flank state so packet `0` evaluates fresh. Catches poisoning on `NoFieldTree`/foreign stack or serving cached verdicts through `TryIsMatch` after poison.
- **State:** active · **Status:** ⬜

### TEST-FILTER-DERIVE-ISOLATION

- **Proves:** REQ-FILTER-DERIVE
- **Class:** happy
- **Layer:** unit
- **Content:** A compiled filter (with match caching disabled and a linear-time `matches` regular expression) is poisoned on Stack A and then derived onto Stack B (compatible) and Stack C (missing field). Derivation onto Stack B produces a fresh, non-poisoned filter with empty cache, preserved match-cache setting and compiled regular-expression behavior, while the source filter remains poisoned and independent across threads; derivation onto Stack C fails closed with `UnknownField`; and deriving the always-match filter returns the always-match filter. Catches leaking poison or mutable state from source to derived filters.
- **State:** active · **Status:** ⬜

### TEST-FILTER-PRECHECK-BRIDGE

- **Proves:** REQ-FILTER-PRECHECK-BRIDGE
- **Class:** happy
- **Layer:** unit
- **Content:** A stateless filter `udp.dstport == 53` derives a pre-check observer, evaluates a non-matching skip-parse frame, records the `false` verdict on the filter, and confirms cached-verdict lookup returns `false` (and subsequent field-tree evaluation returns cached `false`); cached-verdict lookup returns absent on always-match, poisoned, or cache-disabled filters; recording external verdicts is refused on stateful and always-match filters; and deriving a pre-check observer returns absent for always-match, stateful (`flank`), scoped (`$udp`), regular-expression (`matches`), and containerless-protocol filters. Catches unsafe pre-check equivalence or stale cache bookkeeping.
- **State:** active · **Status:** ⬜

### TEST-FILTER-PRECHECK-LAZY-EXTRACT

- **Proves:** REQ-FILTER-PRECHECK-BRIDGE
- **Class:** happy
- **Layer:** unit
- **Content:** A stateless filter targeting a field inside a lazy container (`lazy.value == 53`, `!(lazy.value == 53)`, `lazy.value != 53`) derives a pre-check observer and drives skip-tree parses on both first parse and replay using the observer's extraction watch versus its narrow field watch. Running with the extraction watch delivers zero spurious callbacks for unrelated sibling fields, opens matching declared-group or owning-protocol lazy containers, produces identical verdicts to field-tree evaluation, and keeps both disjoint declared-group containers in the same protocol and foreign protocol-local lazy containers closed, whereas the narrow field watch alone misses auto-grouped lazy fields lacking a shared or declared group. Catches pre-check false negatives on lazy fields, over-expanding disjoint declared-group containers, or spurious sibling callbacks.
- **State:** active · **Status:** ⬜

### TEST-FILTER-CATALOG-SUGGEST

- **Proves:** REQ-FILTER-NAME-CATALOG
- **Class:** happy
- **Layer:** unit
- **Content:** A stack with protocol `udp` (plus container field `udp`), unsigned 64-bit integer fields `udp.srcport` and `udp.dstport`, fields `ipa` and `ip_x`, homogeneous unsigned 64-bit integer alias `udp.port`, and heterogeneous alias `mixed.all` (no single value type) is queried concurrently from four threads. Prefix `"UD"` returns `udp` once as protocol followed by fields and aliases in uppercase-folded case-insensitive ordinal order with exact value types; prefix `"ip"` returns `"ipa"` before `"ip_x"` (`'A'` 0x41 precedes `'_'` 0x5F); closest-name suggestion returns `"udp"` for `"UDP"`, `"udp.srcport"` for `"udp.srcprot"` (transposition) and `"udp.srcprt"` (deletion), absent for exact `"udp.srcport"`, absent for `"ab"` vs `"udp"` (length ≤ 4 ceiling 1), and alphabetically first on equal distance. Catches duplicate protocol/container entries, lowercase-folding sort order divergence on `_`, broken transposition distance, or non-deterministic tie breaking.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPLETIONS-CONTEXT

- **Proves:** REQ-FILTER-COMPLETIONS
- **Class:** happy
- **Layer:** unit
- **Content:** Editor completion runs across all seven grammar contexts: empty/after `&&`/`$` (names + keywords vs names only), mid-word `"udp.sr && tcp"` at caret `4` (replacement start `0`, replacement length `6`, prefix `"udp."`, replacing whole word), after `flank(` and `len(` (fields/aliases only, excluding protocols), after `,` in `flank(ip.ttl, wi` (`within:`), after `when:` (expressions), after operand `"udp.port ="` (`==`) and `"udp.port "` (operators + connectives), after `!` (`!ud` falls back from operator to word completion), after complete term `"tcp.port == 80 "` (connectives only), inside string `"http.host == \"ud"` / after `==` / inside `{...}` / `[...]` / digit-led `"12"` (empty items), and without a stack (keywords/operators only). Every context returns exact replacement span, prefix, and sorted items. Catches wrong replacement span mid-word, offering protocols inside `len(`, or suggesting names inside strings.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPLETIONS-BOUNDS

- **Proves:** REQ-FILTER-COMPLETIONS
- **Class:** boundary
- **Layer:** unit
- **Content:** Editor completion receives a negative caret, a caret past the UTF-8 byte length of the expression, a mid-character byte offset inside a multi-byte UTF-8 literal (`"ä"` at byte `2`), caret at `0` and at the expression end, and an expression exceeding `filter.maxExpressionLength` in UTF-8 bytes. Out-of-range and non-character-boundary carets are refused cleanly with `InvalidValue` (never aborting); caret `0` and expression end succeed; and oversized expressions return a structured `InvalidValue` error naming `filter.maxExpressionLength`, empty items, empty prefix, and a zero-length replacement span at a valid character boundary. Catches index-out-of-bounds aborts, UTF-8 boundary panics, or missing length-limit checks in completion.
- **State:** active · **Status:** ⬜

### TEST-FILTER-COMPLETIONS-THREADS

- **Proves:** REQ-FILTER-COMPLETIONS
- **Class:** concurrency
- **Layer:** unit
- **Content:** Four worker threads concurrently query editor completions for `"udp."` at caret `4` against one shared stack 200 times each, and completion is also queried after an earlier lexical error (`"udp = 5 && ud"` at caret `13`). Every thread receives identical sorted candidate lists matching single-threaded output, and completion after the earlier lexical error recovers the prefix `"ud"` without failing. Catches race conditions in lazy catalog initialization or total completion loss after an earlier syntax typo.
- **State:** active · **Status:** ⬜

### TEST-FILTER-PERF-TARGET

- **Proves:** REQ-FILTER-PERF-TARGET
- **Class:** boundary
- **Layer:** integration
- **Content:** The deterministic filter benchmark suite runs across `filter-simple`, `filter-complex`, `filter-indexed`, `filter-scoped`, `filter-flank`, `filter-flank-prune`, `filter-multi-nomatch`, and `parse-combo-filter-observer-flank` on deterministic workloads, verifying the recorded throughput target (peak/best and `p25`/median + IQR), `0` steady-state per-packet heap allocations, and bit-identical verdicts between SIMD and scalar fallback paths for `contains` and `in { ... }` predicates. Catches performance regressions, hidden per-packet allocations, or SIMD/scalar divergence.
- **State:** active · **Status:** ⬜
