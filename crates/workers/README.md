# `crates/workers`

Worker crates, `worker-<name>`: separate wasm-bindgen packages, never a dependency of `app` (ADR-0035 §2). Each crate is a member of the root workspace through the `crates/workers/*` glob in the root `Cargo.toml`.

This file is a gate file (`crates/gates/src/paths.rs`, `docs/quality/gates.md` → "Gate files"): a change to it is a `gates` PR.
