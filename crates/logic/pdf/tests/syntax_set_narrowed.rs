//! What the narrowed syntax set changes (issue 1189, `wasm/vendor/two-face/PATCHED.md`):
//! a fenced block in a language it leaves out is printed in the one text colour,
//! whole and without an error, and a `jsx` block is coloured, which it was not.
//! A block with no language has no syntax, which makes it the reference for
//! "uncoloured".

use logic_pdf::compile_markdown;

/// Languages the published set of two-face colours and the narrowed one does not.
const PLAIN: &[&str] = &[
    "cobol", "haskell", "kotlin", "swift", "lua", "r", "perl", "scala", "zig",
];

/// The one page of a document with one fenced block.
fn page(lang: &str, code: &str) -> Result<String, String> {
    let pages = compile_markdown(&format!(
        "````{lang}
{code}````"
    ))
    .map_err(|error| error.to_string())?
    .svgs;
    <[String; 1]>::try_from(pages)
        .map(|[page]| page)
        .map_err(|pages| format!("{lang}: {} pages, not one", pages.len()))
}

#[test]
fn a_language_that_is_left_out_is_printed_plain_without_an_error() {
    let code = "IDENTIFICATION DIVISION. PROGRAM-ID. HELLO. // c\nfn main() { let x = \"s\"; }\n";
    let plain = page("", code).unwrap();
    for lang in PLAIN {
        assert_eq!(
            page(lang, code).unwrap(),
            plain,
            "{lang} is not the one text colour"
        );
    }
}

#[test]
fn a_jsx_block_is_coloured_as_tsx() {
    let code = "const App = () => <div className=\"a\">{x}</div>; // c\n";
    let jsx = page("jsx", code).unwrap();
    assert_eq!(jsx, page("tsx", code).unwrap());
    assert_ne!(jsx, page("", code).unwrap());
}
