//! The one regular-expression literal the minifier reads: one that holds a tab,
//! which it copies as written. It reads no other (a `//` or a quote in a regex
//! is still a comment or a string), so every other source is minified as it was.

/// The most characters of a literal that are read before it is given up on, so
/// a long run of `/` that start no literal costs a bounded scan each.
const MAX_LITERAL: usize = 1024;

/// What a `/` may follow for it to start a regular expression and not divide:
/// nothing, one of these, or one of the keywords below.
const OPENERS: &str = "(,=:[!&|?{};+-*%<>~^";

/// The words after which an expression starts, so a `/` there is a regex.
const KEYWORDS: [&str; 13] = [
    "return",
    "typeof",
    "instanceof",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "case",
    "do",
    "else",
    "yield",
];

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '$')
}

/// Whether a `/` that follows `written`, the output so far, may start a regex.
/// After a name, a number, a closing bracket or a string it divides, and where
/// this cannot tell (a `/`, a `.`, `#`) it is taken to divide.
pub(crate) fn may_start(written: &str) -> bool {
    let Some(last) = written.chars().next_back() else {
        return true;
    };
    if OPENERS.contains(last) {
        return true;
    }
    if !is_word(last) {
        return false;
    }
    let word_start = written.trim_end_matches(is_word).len();
    let Some((before, word)) = written.split_at_checked(word_start) else {
        return false;
    };
    !before.ends_with('.') && (KEYWORDS.contains(&word) || word == "await")
}

/// How many of `body`, which follows the `/` that opened a literal, the literal
/// takes, closing `/` included, if it holds a tab. `None` for a literal with no
/// tab, or none: one that a line break or the end of `body` comes before the
/// closing `/` of. A `/` in a class (`[...]`) or after a backslash does not close it.
pub(crate) fn len_with_tab(body: &[char]) -> Option<usize> {
    let mut chars = body.iter().take(MAX_LITERAL).enumerate();
    let (mut in_class, mut has_tab) = (false, false);
    while let Some((at, &c)) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some((_, '\n' | '\r' | '\u{2028}' | '\u{2029}')) | None => return None,
                Some((_, &escaped)) => has_tab |= escaped == '\t',
            },
            '[' => in_class = true,
            ']' => in_class = false,
            '/' if !in_class => return has_tab.then_some(at + 1),
            '\t' => has_tab = true,
            '\n' | '\r' | '\u{2028}' | '\u{2029}' => return None,
            _ => {}
        }
    }
    None
}
