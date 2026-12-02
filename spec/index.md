<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Spec — NetworkInspector libraries

NetworkInspector is a set of libraries for reading network and automotive captures, dissecting frames into packets with
typed fields, filtering them with display-filter expressions, and exporting them to formats for tools, spreadsheets, and
SQL. Each library keeps strict binary and text contracts, reports failures as values, and targets high throughput and low
memory overhead.

A consumer takes only the libraries it needs: the value types, the parse engine, the protocols, the capture readers and
writers, the exporters, the filters, the sessions. The command line tool and the base application for local tools build on
the same libraries.

## User groups

- **Library developer** — calls the public API of one or more libraries from an own program; expects exact text and
  binary forms, failures reported as values, no hidden cost on the per-packet path, and safe use from several threads where
  the API says so.
- **Contract author** — implements a public contract of the product (a protocol, a capture source, an export format);
  expects one contract per role, a documented call order, and that the engine never breaks the guarantees the contract
  states.
- **Data reader** — reads what the product writes (exported files, text forms of values and fields); expects forms that
  stay the same across versions and match the outside standards they name.
- **Operator** — runs a program built on the libraries and sets its limits and settings; expects every bound on untrusted
  input to be named, to have a default, and to say so when it is hit.

## Boundary

The libraries run inside the consumer's process on Windows, Linux, and macOS, on x64 and ARM64, and also on 32-bit targets
such as microcontrollers and as WebAssembly. Inputs: capture files and
streams, bytes of frames, texts to parse (addresses, filter expressions, settings), and calls of the public API. Outputs:
packets and fields, text and binary forms of values, exported files, and the results and failures of each call. Outside
the boundary: the capture tools that wrote the files, the tools that read the exports, and the program that hosts the
libraries.

## In scope

- The value types of network identifiers and time.
- The parse engine, the protocols, capture readers and writers, exporters, filters, jobs, sessions, limits, and settings,
  as the recovery reaches them.

## Out of scope

- Name resolution, routing, and address arithmetic beyond the classification of single addresses.
- Calendars and time zones other than UTC.
- Generating identifiers (UUID creation).

## Areas

| Area | Requirements | Tests | Covers |
|------|--------------|-------|--------|
| Field | [field](requirements/field.md) | [field](tests/field.md) | Typed field values, deferred display text, field storage, read/write tree cursors, display formatting, and field observation |
| Filter | [filter](requirements/filter.md) | [filter](tests/filter.md) | Display-filter language, compilation, presence-index pruning, field-tree and skip-parse observer evaluation, subtree scopes, stateful flanks, limits, and editor completion |
| Index | [index](requirements/index.md) | [index](tests/index.md) | Compressed roaring bitmaps, live read-only bitmap views, packet presence indexing, and fluent presence queries |
| Limit | [limit](requirements/limit.md) | [limit](tests/limit.md) | Declaring, parsing, holding, and reporting trust-boundary limits; units |
| Packet | [packet](requirements/packet.md) | [packet](tests/packet.md) | Captured frames, interface registry, frame slabs, packets, parse options, parse plans, lazy containers, and hooks |
| Platform | [platform](requirements/platform.md) | [platform](tests/platform.md) | Targets every library runs on; 64-bit counts and identifiers |
| Reassembly | [reassembly](requirements/reassembly.md) | [reassembly](tests/reassembly.md) | Datagram fragment reassembly, sequence stream buffers, PDU boundary detection, resynchronization, and reassembly limits |
| Setting | [setting](requirements/setting.md) | [setting](tests/setting.md) | Typed settings, groups, text and JSON forms, loader limits, sparse files, safe concurrent saving, and profiles |
| Stack | [stack](requirements/stack.md), [stores](requirements/stack-stores.md), [protocols](requirements/stack-protocols.md) | [stack](tests/stack.md), [stores](tests/stack-stores.md), [protocols](tests/stack-protocols.md) | Protocol stack metadata, contracts, limits catalog, settings layout, link types, core primitives, chunked stores, 2Q cache, dispatch tables, parse plans, stack builder, and protocol authoring |
| ValueCache | [vcache](requirements/vcache.md) | [vcache](tests/vcache.md) | Columnar field-value series, capture modes, frozen snapshot handles, SIMD chunk scans, monotonic range search, and row limits |
| Values | [values](requirements/values.md) | [values](tests/values.md) | MAC, EUI-64, IPv4, IPv6, UUID, and timestamp values: forms, parsing, classification, order |
