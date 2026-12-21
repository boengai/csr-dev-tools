# Vendored two-face 0.4.5

This is the `two-face` 0.4.5 crate from crates.io (MIT OR Apache-2.0, see
`LICENSE-MIT` and `LICENSE-APACHE`). The root `Cargo.toml` swaps it in for the
registry crate through `[patch.crates-io]`, so every crate that depends on
two-face builds against this copy. In this workspace that is `typst-library`,
which colours a `raw` block (`#raw(…, lang:)`, the fenced code of the Markdown
to PDF and HTML to PDF Tools) with `two_face::syntax::extra_no_newlines()`, in
the Typst worker (`logic-pdf`). This directory is a gate file (ADR-0035,
"Amendment, 2026-12-21: two-face with the common languages"), so it changes
only in a `gates` PR.

## Patch: the syntax set holds the common languages

The published crate embeds a set of 199 syntaxes, 920,515 bytes, 795,479 of
them at brotli 11 in `typst_bg.wasm`, about an eighth of the worker. A fenced
block's language comes from a document, which the Tools take from their user,
so the set cannot be cut to the languages one document uses. It is cut to the
common ones, 34 syntaxes and 311,858 bytes:

- JavaScript, TypeScript, TSX (and JSX, see below), JSON, HTML, CSS, SCSS,
  XML, Rust, Python, Bash, SQL, YAML, TOML, Markdown, Go, Java, C, C++, C#,
  PHP, Ruby, Diff and Dockerfile;
- Plain Text, which `syntect` falls back to;
- what those take from others: Sass (half of an SCSS file), the regular
  expressions of JavaScript, Python and PHP, Javadoc, PHP Source, the shell's
  builtins and its generic form, and the Dockerfile that has `RUN` in bash.

A fenced block in any other language finds no syntax (`find_syntax_by_token`
answers `None`), and Typst prints it in the one text colour, without an error.
The list is `KEEP` in `regen/src/main.rs`.

### What differs from the published crate

- `generated/syntaxes-fancy-no-newlines.bin` is a narrowed copy of the
  published file of that name (see "Regenerating the set"). The published
  crate's other syntax sets, its themes and its acknowledgements are left out,
  with the `theme` and `acknowledgement` modules and the `onig` features: no
  one here calls them, and the `fancy-regex` set is what `typst-library`
  selects. `src/lib.rs` and `src/syntax.rs` are cut down to
  `syntax::extra_no_newlines`, which is the same function.
- `Cargo.toml` keeps the `syntect-fancy` feature alone, with no
  `serde`, `serde_derive` or dev-dependencies, which only the modules left out
  used. `default` is empty where the published crate's is `syntect-onig`.
- `NOTICE-SYNTAXES.md` has the licence texts of the syntaxes that stay and have
  a licence file of their own (Rust, TypeScript, TOML, Docker, SCSS and Sass),
  as two-face's acknowledgements list them. The published acknowledgements name
  no licence file for the others, which come from sublimehq/Packages.
  Dropping 165 syntaxes drops their licences with them.
- **`jsx` is a token of the TSX syntax.** The published set has no syntax for
  it, so a ` ```jsx ` block was not coloured. The TSX syntax parses JSX, and a
  JavaScript file is JSX with no markup in it.
- The workspace excludes this directory, so no `cargo test -p` run reaches
  anything in it. `crates/logic/pdf/tests/syntax_set.rs` holds what the patch
  must keep (a language of the list is coloured, and the text of a block in a
  language left out, inside one that stays, is not lost), and
  `crates/logic/pdf/tests/syntax_set_narrowed.rs` what it changes (a language
  left out prints plain, without an error; `jsx` is coloured).
  `crates/gates/tests/vendored_two_face.rs` holds that no registry copy of
  two-face is in the lock file.

### How a syntax that is left out is left out

A syntax cannot be removed from a built `SyntaxSet`: the syntaxes that stay
point at each other's contexts by their position, and the compiled contexts
(the part that is most of the bytes) are opaque bytes outside `syntect`. So a
syntax that is not in the list stays at its position as an empty one: no name,
no extension, no first-line pattern, no variables, and contexts that match
nothing, as many as a syntax that stays points at. Markdown embeds R, Puppet
and the rest, for one: its fenced code in those prints plain until the closing
fence, which is what `syntect`'s own linker does with an `embed` of a syntax
that is not in the set. Of the 199 syntaxes, 165 are such shells.

Thirty snippets were parsed by both sets, one or more for each language of the
list, the web languages with their embedded ones (scripts and styles in HTML,
HTML in PHP, SQL in Ruby and Python) and Markdown with fenced Rust, JavaScript
and PHP in it. The scope operations of the narrowed set are the published set's,
line by line, for all of them but one: a Markdown snippet with a fenced `r`
block, which R's being out explains. `jsx` has no published syntax to compare
with. One more token finds another syntax than before: `h` is C and not
Objective-C, which is out.

### Regenerating the set

The file is committed, and a build does not make it. To make it again (for a
change of the list, or a two-face that is not 0.4.5):

```sh
curl -L https://crates.io/api/v1/crates/two-face/0.4.5/download | tar xz -C <dir>
cargo run --manifest-path wasm/vendor/two-face/regen/Cargo.toml -- <dir>/two-face-0.4.5
```

`regen` is a small tool of its own (its own `Cargo.lock`, built against the
vendored `syntect` next to it), and it writes `generated/…bin` and
`NOTICE-SYNTAXES.md`. It is deterministic: the maps it writes are ordered, and
a second run gives the same bytes. It refuses an input that is not 0.4.5's file.

## When to remove it

Remove this directory and the `[patch.crates-io]` entry when Typst lets a
dependant choose the syntaxes of `raw` blocks, or when a Tool must colour
another language (add it to `KEEP` and regenerate instead, in a `gates` PR).
When a Typst upgrade moves to another two-face version, cargo stops using this
copy and only warns ("Patch was not used"), and the worker grows by the set
again: `crates/gates/tests/vendored_two_face.rs` fails first. Vendor the new
version the same way.
