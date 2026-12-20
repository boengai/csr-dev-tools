# Vendored anyhow 1.0.105

This is the `anyhow` 1.0.105 crate from crates.io (MIT or Apache-2.0, see
`LICENSE-MIT` and `LICENSE-APACHE`). The root `Cargo.toml` swaps it in for the
registry crate through `[patch.crates-io]`, so every crate that depends on
anyhow builds against this copy: `dioxus-core`, which carries its errors as
`anyhow::Error`, among them. This directory is a gate file (ADR-0035,
"Amendment, 2026-12-21: anyhow without the backtrace printer"), so it changes
only in a `gates` PR.

## What differs from the published crate

- Only `src/`, `build.rs`, the two licence files and `Cargo.toml` are kept.
- `Cargo.toml` drops the `[[test]]` targets and the dev-dependencies, which
  belong to the tests left out.
- The workspace excludes this directory, so no `cargo test -p` run reaches
  anyhow's own tests. Run them from a checkout of the `1.0.105` tag with this
  `src/` copied over.
- The patch below.

## Patch: no backtrace in `Debug` on wasm32-unknown-unknown

`src/fmt.rs` leaves out the block that prints "Stack backtrace:" when
`target_arch = "wasm32"` and `target_os = "unknown"`. There
`std::backtrace::Backtrace::capture` never captures, so the block never ran,
but its `to_string` kept std's backtrace printer and `rustc_demangle` in the
module: about 7 KB (brotli) of the main one (#1192). `Error::backtrace` and
everything else are unchanged. Native builds are unchanged.

anyhow has no feature for this: `backtrace` is empty, and `std`, which
`dioxus-core` turns on, is what brings the printer in.

## Upgrading

`crates/gates/tests/vendored_anyhow.rs` fails when `Cargo.lock` takes another
anyhow than this one. Copy the new release over in a `gates` PR and apply the
patch again. Remove this directory, that test and the `[patch.crates-io]`
entry if an anyhow release or a Dioxus upgrade stops linking the printer.
