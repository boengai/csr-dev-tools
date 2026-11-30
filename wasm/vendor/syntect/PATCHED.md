# Vendored syntect 5.3.0

This is the `syntect` 5.3.0 crate from crates.io (MIT, see `LICENSE.txt`).
The root `Cargo.toml` swaps it in for the registry crate through
`[patch.crates-io]`, so every crate that depends on syntect builds against
this copy. In this workspace that is `typst-library`, via `two-face`, for the
syntax highlighting of `raw` blocks in `logic-pdf`. On `develop` this
directory is a gate file (ADR-0035, "Amendment, 2026-11-30: a patched
third-party crate"), so it changes only in a `gates` PR.

## What differs from the published crate

- Only `src/`, `LICENSE.txt` and `Cargo.toml` are kept. `assets/`, the
  examples, tests and benches are left out: the workspace does not enable
  `default-syntaxes` or `default-themes`, the only features that read
  `assets/`.
- `Cargo.toml` drops the `[[example]]`, `[[test]]` and `[[bench]]` targets,
  the dev-dependencies and the `[profile]` tables, which point at the files
  left out or would be ignored in a dependency.
- The workspace excludes this directory, so no `cargo test -p` run reaches
  syntect's own unit tests. They need the `testdata/` and the default
  syntax dumps of the syntect git repository; run them from a checkout of
  the `v5.3.0` tag with this `src/` copied over.
- The tests that cover the patch below are copied to
  `crates/logic/pdf/tests/syntect_set_loop.rs`, which builds against this
  copy through the patch, so `cargo test -p logic-pdf` (and the `dioxus`
  check) runs them. Keep
  them in step if the patch changes; drop them with this directory.

## Patch: break loops between non-consuming `set`s

`src/parsing/parser.rs` carries upstream syntect commits `0330c2f` ("Break
loops between non-consuming `set`s") and `087bd9b` ("Key the `set` loop guard
on a hash of the stack, prototypes included"), merged as
trishume/syntect#706 but not in any release yet. Their two unit tests come
along. Master could not be used as it is: it also carries the `branch_point`
rework, thousands of lines this fix does not need.

Without it, two contexts that `set` each other without consuming input spin
forever. The JavaScript grammar in `two-face` 0.4.5 (which Typst 0.14 and
0.15 both require) does this on an expression followed by blanks and a `/*`
comment to the end of the line, such as `x = 1 /* c */`, and so does every
grammar that embeds JavaScript (HTML, Markdown, Vue, PHP, QML, …). A Markdown
to PDF compile with such a code block never returned (#350).

Remove this directory and the `[patch.crates-io]` entry once a syntect
release contains #706 and the lock file takes it.
