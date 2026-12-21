# Vendored hypher 0.1.7

This is the `hypher` 0.1.7 crate from crates.io (MIT OR Apache-2.0, see
`LICENSE-MIT` and `LICENSE-APACHE`). The root `Cargo.toml` swaps it in for the
registry crate through `[patch.crates-io]`, so every crate that depends on
hypher builds against this copy. In this workspace that is `typst-layout`, for
the line breaks of justified paragraphs in the Typst worker (`logic-pdf`). This
directory is a gate file (ADR-0035, "Amendment, 2026-12-21: hypher with English
alone"), so it changes only in a `gates` PR.

## Patch: the default features name English alone

`Cargo.toml`'s `default` is `["alloc", "english"]` where the published crate
has `["alloc", "full"]`. `full` embeds a hyphenation table for every language,
1,136,032 bytes of them for languages other than English. Cargo features only
add, and `typst-layout` takes the defaults, so no manifest of ours can turn
`full` off.

No document the worker compiles is in another language: `logic-pdf`'s preamble
sets no `lang`, a document cannot set one (all of its text is escaped and raw
HTML is dropped), and Typst's default is `en`. For a language left out,
`hypher::Lang::from_iso` answers `None` and Typst breaks no word in it. If the
Tools are ever to take a language, name its feature in `default` and add its
table to `tries/`.

`crates/logic/pdf/tests/hyphenation.rs` holds that an English paragraph still
breaks words with hyphens.

## What differs from the published crate

- `Cargo.toml`: the `default` feature above, and no `[[test]]` target or
  `[profile]` table, which point at files left out or would be ignored in a
  dependency. The other features are unchanged.
- `tries/` keeps `en.bin` alone, byte for byte. Turning another language on
  without adding its table fails the build.
- `tests/`, the README and the rest are left out. `src/` is unchanged.
- The workspace excludes this directory, so no `cargo test -p` run reaches
  hypher's own unit tests.

## The English patterns' licence

`tries/en.bin` is built from `hyph-en-us.tex` of the hyph-utf8 package
(version 2005-05-30), which says:

> Copyright (C) 1990, 2004, 2005 Gerard D.C. Kuiken
>
> Copying and distribution of this file, with or without modification, are
> permitted in any medium without royalty provided the copyright notice and
> this notice are preserved.

## When to remove it

Remove this directory and the `[patch.crates-io]` entry when Typst lets a
dependant choose hypher's languages (a `typst-layout` that takes hypher without
its default features). When a Typst upgrade moves to another hypher version,
cargo stops using this copy and only warns ("Patch was not used"), and the
worker grows by the tables again: vendor the new version the same way.
