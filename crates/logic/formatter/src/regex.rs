//! The one regular-expression literal the minifier copies: one that holds a tab,
//! which it copies as written. It reads no other (a `//` or a quote in a regex
//! is still a comment or a string), so every other source is minified as it was.
//! A literal without a tab is found too, only to know where its closing `/` is,
//! so that slash is not taken for the start of another. Where a `/` starts a
//! literal is for `syntax` to say.

/// A literal found after the `/` that opened it.
pub(crate) struct Literal {
    /// How many characters it takes, the closing `/` included.
    pub(crate) len: usize,
    /// Whether it holds a tab.
    pub(crate) has_tab: bool,
    /// Whether the closing `/` is followed by `/` or `*`, which the minifier
    /// reads as a comment when the literal holds no tab, as it always did.
    pub(crate) before_comment: bool,
}

fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// The literal that `body`, which follows the `/` that opened it, closes. A
/// literal ends at its closing `/` on the same line: a `/` in a class (`[...]`)
/// or after a backslash does not close it. It has no length limit, and the scan
/// is one pass. When a line break or the end of `body` comes first, it is the
/// error: where in `body` the scan gave up.
pub(crate) fn literal(body: &[char]) -> Result<Literal, usize> {
    let mut chars = body.iter().enumerate();
    let (mut in_class, mut has_tab) = (false, false);
    while let Some((at, &c)) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some((_, &escaped)) if !is_line_terminator(escaped) => {
                    has_tab |= escaped == '\t';
                }
                _ => return Err(at),
            },
            '[' => in_class = true,
            ']' => in_class = false,
            '/' if !in_class => {
                return Ok(Literal {
                    len: at + 1,
                    has_tab,
                    before_comment: matches!(body.get(at + 1), Some('/' | '*')),
                });
            }
            '\t' => has_tab = true,
            c if is_line_terminator(c) => return Err(at),
            _ => {}
        }
    }
    Err(body.len())
}
