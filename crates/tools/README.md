# `crates/tools`

Tool crates, `tool-<key>`: one per Tool, named by its key, holding one Tool entry and glue only (ADR-0035 §4 and §7). Each crate is a member of the root workspace through the `crates/tools/*` glob in the root `Cargo.toml`.

This file is a gate file (`crates/gates/src/paths.rs`, `docs/quality/gates.md` → "Gate files"): a change to it is a `gates` PR.
