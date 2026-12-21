//! A fenced block in a common language is coloured (issue 1189, which narrows
//! the syntax set the Typst worker highlights code with to these languages).
//!
//! A block's colours are the `fill`s of its page's SVG. A block with no
//! language has no syntax, which makes it the reference for "uncoloured".

use logic_pdf::compile_markdown;

/// (token, a snippet that has keywords, strings and a comment) for each language of the list
/// that the published set of two-face colours too (`jsx` is not one: it had no syntax).
const COLOURED: &[(&str, &str)] = &[
    (
        "js",
        "const re = /ab+c/gi; // c\nfunction f(a, b) { return `x${a}` + b; }\n",
    ),
    (
        "ts",
        "interface A<T> { a: T; } // c\nconst x: Array<number> = [1, 2];\n",
    ),
    (
        "tsx",
        "const A = ({ a }: { a: number }) => <div>{a}</div>; // c\n",
    ),
    ("json", "{\"a\": [1, 2.5, null, true], \"b\": \"c\"}\n"),
    (
        "html",
        "<!doctype html><html><body><p class=\"a\">x &amp; y</p><!-- c --></body></html>\n",
    ),
    (
        "css",
        "a:hover > b { color: #fff; margin: 0 auto !important; } /* c */\n",
    ),
    ("scss", "$a: 1px; .a { &:hover { color: red; } } // c\n"),
    (
        "rust",
        "use std::fmt; // c\nfn main() -> Result<(), ()> { let v = vec![1u8, 2]; Ok(()) }\n",
    ),
    (
        "python",
        "import re\ndef f(x: int) -> str:\n    return re.sub(r'\\d+', '', f\"{x}\") # c\n",
    ),
    (
        "bash",
        "for f in *.txt; do echo \"$f\" | grep -v x > out; done # c\n",
    ),
    (
        "sql",
        "SELECT a, COUNT(*) FROM t WHERE b = 'x' GROUP BY a; -- c\n",
    ),
    ("yaml", "a: 1\nb:\n  - x\n  - &y z # c\n"),
    ("toml", "[a]\nb = 1\nc = \"d\" # c\n"),
    (
        "markdown",
        "# T\n\nsome *em* and `code` and [l](u)\n\n```rust\nfn main() {}\n```\n",
    ),
    (
        "xml",
        "<?xml version=\"1.0\"?><a b=\"c\"><!-- c --><d>e</d></a>\n",
    ),
    (
        "go",
        "package main\nimport \"fmt\"\nfunc main() { fmt.Println(1) } // c\n",
    ),
    (
        "java",
        "public class A<T> { @Override public int f(String s) { return 1; } } // c\n",
    ),
    (
        "c",
        "#include <stdio.h>\nint main(int argc, char **argv) { return 0; } // c\n",
    ),
    (
        "cpp",
        "#include <vector>\ntemplate<typename T> class A { std::vector<T> v; }; // c\n",
    ),
    (
        "cs",
        "using System;\nnamespace A { class B { public async Task<int> F() { return await x; } } } // c\n",
    ),
    (
        "php",
        "<?php\nclass B { public function f($x) { return 1; } } // c\n?>\n",
    ),
    (
        "ruby",
        "class A < B\n  def f(x) = puts \"a#{x}\" # c\nend\n",
    ),
    (
        "diff",
        "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n-a\n+b\n c\n",
    ),
    (
        "dockerfile",
        "FROM node:20 AS b\nRUN npm ci && npm run build # c\nENV A=1\n",
    ),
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

/// The distinct `fill`s of a page.
fn fills(svg: &str) -> Vec<&str> {
    let mut fills: Vec<&str> = svg
        .split("fill=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    fills.sort_unstable();
    fills.dedup();
    fills
}

/// The glyphs a page draws, in order.
fn glyphs(svg: &str) -> Vec<&str> {
    svg.split("xlink:href=\"#")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn rust_is_still_coloured() {
    let code = "fn main() { let x = 1; } // c\n";
    let (rust, plain) = (page("rust", code).unwrap(), page("", code).unwrap());
    // White page, black text, and the keyword, number and comment colours.
    assert!(fills(&plain).len() == 2, "{:?}", fills(&plain));
    assert!(fills(&rust).len() >= 5, "{:?}", fills(&rust));
    assert!(rust.contains("fill=\"#d73948\""), "the keyword colour");
    assert!(rust.contains("fill=\"#74747c\""), "the comment colour");
}

#[test]
fn every_language_of_the_list_is_coloured() {
    for (lang, code) in COLOURED {
        let (coloured, plain) = (page(lang, code).unwrap(), page("", code).unwrap());
        assert!(
            fills(&coloured).len() > fills(&plain).len(),
            "{lang}: only {:?}",
            fills(&coloured)
        );
        // Bold and italic are other glyphs, so the count is what is the same.
        assert_eq!(
            glyphs(&coloured).len(),
            glyphs(&plain).len(),
            "{lang}: the same text is drawn"
        );
    }
}

#[test]
fn a_language_that_is_left_out_inside_one_that_stays_loses_no_text() {
    // Markdown embeds R, which is out: its fenced code is plain until the
    // fence closes, and the text around it is as coloured as it was.
    let code = "# T\n\n```r\nx <- c(1, 2)\n```\n\nafter *em*\n";
    let (markdown, plain) = (page("markdown", code).unwrap(), page("", code).unwrap());
    assert_eq!(glyphs(&markdown).len(), glyphs(&plain).len());
    assert!(
        fills(&markdown).len() > fills(&plain).len(),
        "{:?}",
        fills(&markdown)
    );
}
