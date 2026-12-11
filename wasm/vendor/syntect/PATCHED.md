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

### Beyond #706: the captures are in the loop guard's key

#706 leaves a level's `captures` out of the hash the guard keys a `set` on
(`Region` is not `Hash`), so a `set` that comes back at the same byte and with
the same contexts, but with other captures, was skipped as a repeat. The
captures are what a back-reference in the context's `pop` patterns (`\1`)
reads, so such a lap can behave differently from the first, and skipping it
left the text unscoped: with the grammar in
`a_set_taken_again_with_other_captures_is_not_a_loop`, on `baa`. The hash
now takes the text of each capture group (`\0` to `\9`) of every level that
has captures; only levels whose context uses back-references have any.

Found with a differential fuzz: 25,000 random grammars of four contexts, on
short lines, run with the key with and without the captures. The guard fired
in 2,178 of 100,000 parses, and in 3 of them the two keys scoped the text
differently where the key with captures never fired (so there was no loop).
I reduced the first to the grammar in the test and did not look at the
other two. On 107,000 lines of this repository's own source
(1,121 files, the `two-face` grammars), the guard never fired, with either key.
Not in upstream: drop this paragraph with the rest when a release brings #706.

Remove this directory and the `[patch.crates-io]` entry once a syntect
release contains #706 and the lock file takes it.
