# Vendored syntect 5.3.0

This is the `syntect` 5.3.0 crate from crates.io (MIT, see `LICENSE.txt`).
`wasm/Cargo.toml` swaps it in for the registry crate through
`[patch.crates-io]`, so every crate that depends on syntect builds against
this copy. In this workspace that is `typst-library`, via `two-face`, for the
syntax highlighting of `raw` blocks in the `pdf` crate.

## What differs from the published crate

- Only `src/`, `LICENSE.txt` and `Cargo.toml` are kept. `assets/`, the
  examples, tests and benches are left out: the workspace does not enable
  `default-syntaxes` or `default-themes`, the only features that read
  `assets/`.
- `Cargo.toml` drops the `[[example]]`, `[[test]]` and `[[bench]]` targets,
  the dev-dependencies and the `[profile]` tables, which point at the files
  left out or would be ignored in a dependency.
- The workspace excludes this directory, so `cargo test` in `wasm/` does not
  run syntect's own tests. They need the `testdata/` of the syntect git
  repository; run them from a checkout of the `v5.3.0` tag with this `src/`
  copied over.
