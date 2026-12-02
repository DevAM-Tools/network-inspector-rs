<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Decision — one workspace, crates under `crates/`

**Status:** accepted

**Context:** The product is built as a set of libraries that a consumer takes one by one ([spec](../../spec/index.md)):
values, parse engine, protocols, capture readers and writers, exporters, filters, sessions, and later tools. They share
lints, formatting, the release profile, the target matrix, and one lock file. The workspace infrastructure is set up
once at the repository root before the first library. The repository root also holds `spec/` and `docs/`.

**Decision:** One Cargo workspace with its root [`Cargo.toml`](../../Cargo.toml) at the repository root. Every crate
lives in `crates/<part>/` and is named `network-inspector-<part>` (library name `network_inspector_<part>`). A crate
boundary is an API boundary: one crate per library of the product, not per type. Package defaults (version, edition
2024, `rust-version` 1.85, license MIT) and the lints come from the workspace; each crate sets `[lints] workspace = true`.
Dependencies are declared once under `[workspace.dependencies]`.

**Rejected:** a crate per value type — the six types share hex, quote, and parse code, which would need a seventh crate,
and a consumer would add six dependencies for one family · crates at the repository root — every later library would sit
beside `spec/` and `docs/` · short names such as `ni-values` — they mean nothing to a stranger searching for a crate.

**Consequences:** A new library is a folder under `crates/` and joins the workspace, the lints, and the target matrix
without further setup. Workspace-wide commands (`cargo test --workspace`, `cargo lint`) cover every crate. A lint or
profile change affects every crate at once, so it is a workspace decision.

**Enforced in:** `[workspace]` and `[workspace.lints]` in [`Cargo.toml`](../../Cargo.toml),
`[lints] workspace = true` in [`crates/values/Cargo.toml`](../../crates/values/Cargo.toml)
