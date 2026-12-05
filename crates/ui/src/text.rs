//! Text as JavaScript reads it, where a Tool's output depends on it.

/// `input` without the whitespace JavaScript's `String.prototype.trim`
/// removes from each end: its `WhiteSpace` and `LineTerminator`. That set holds
/// U+FEFF, which Rust's `str::trim` keeps, and leaves out U+0085, which
/// `str::trim` removes. The shells read a blank input with it, as `main`'s
/// do, and so may a Tool that trims what it is given.
pub fn trim_js(input: &str) -> &str {
    input.trim_matches(is_js_whitespace)
}

pub(crate) fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::trim_js;

    /// What `String.prototype.trim` returned for each, in Node 24.13.1.
    #[test]
    fn it_removes_what_string_trim_removes() {
        let cases = [
            ("  x  ", "x"),
            ("\u{a0}x\u{a0}", "x"),
            ("\u{feff}x\u{feff}", "x"),
            ("\u{85}x\u{85}", "\u{85}x\u{85}"),
            ("\u{2028}x\u{2029}", "x"),
            ("\u{3000}x\u{1680}", "x"),
            ("\u{180e}x\u{180e}", "\u{180e}x\u{180e}"),
            ("\u{200b}x\u{200b}", "\u{200b}x\u{200b}"),
            ("\t\n\u{b}\u{c}\rx\r\n", "x"),
            ("\u{2000}\u{200a} x \u{202f}\u{205f}", "x"),
            (" a b ", "a b"),
        ];
        for (input, expected) in cases {
            assert_eq!(trim_js(input), expected, "{input:?}");
        }
    }
}
