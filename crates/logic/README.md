# `crates/logic`

Logic crates, `logic-<name>`: pure Rust with native tests, no browser crates (ADR-0035 §2 and §5). Each crate is a member of the root workspace through the `crates/logic/*` glob in the root `Cargo.toml`.

This file is a gate file (`crates/gates/src/paths.rs`, `docs/quality/gates.md` → "Gate files"): a change to it is a `gates` PR.
