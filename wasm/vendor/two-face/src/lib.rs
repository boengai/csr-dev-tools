//! `two-face` 0.4.5 with a narrowed syntax set: see `PATCHED.md`. Only the
//! `fancy-regex` build's `syntax::extra_no_newlines` is kept, which is the one
//! thing `typst-library` calls.

pub mod syntax;

// Compile error if the regex engine is not the one the set was built for.
#[cfg(not(feature = "syntect-fancy"))]
compile_error!("two-face is vendored for the `syntect-fancy` feature alone (see PATCHED.md)");
