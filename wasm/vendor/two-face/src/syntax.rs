//! The syntax definitions.

use syntect::{dumps, parsing::SyntaxSet};

/// Akin to [`SyntaxSet::load_defaults_nonewlines()`], but with extra syntax
/// definitions, of the languages `wasm/vendor/two-face/PATCHED.md` lists.
///
/// Where the published crate has a syntax for every language `bat` does, this
/// set is the same one with the rest taken out. A language that is not in it
/// has no syntax, so `find_syntax_by_token` answers `None` for it.
pub fn extra_no_newlines() -> SyntaxSet {
    let bytes = include_bytes!("../generated/syntaxes-fancy-no-newlines.bin");

    dumps::from_uncompressed_data(bytes).unwrap()
}
