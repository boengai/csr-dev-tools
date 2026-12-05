//! The one regular-expression literal the minifier copies: one that holds a tab,
//! which it copies as written. It reads no other (a `//` or a quote in a regex
//! is still a comment or a string), so every other source is minified as it was.
//! A literal without a tab is found too, only to know where its closing `/` is,
//! so that slash is not taken for the start of another.

/// The most characters of a literal that are read before it is given up on, so
/// a long run of `/` that start no literal costs a bounded scan each.
const MAX_LITERAL: usize = 1024;

/// What a `/` may follow for it to start a regular expression and not divide:
/// nothing, one of these, or one of the keywords below.
/// (Not `}`: it ends a block, where a regex may follow, and an object, where
/// a `/` divides, and a missed regex is the old output, not a changed one.)
const OPENERS: &str = "(,=:[!&|?{;+-*%<>~^";

/// The words after which an expression starts, so a `/` there is a regex. (Not
/// `of`, which is a name as often as a keyword: a missed regex is the old output.)
const KEYWORDS: [&str; 12] = [
    "return",
    "typeof",
    "instanceof",
    "in",
    "new",
    "delete",
    "void",
    "throw",
    "case",
    "do",
    "else",
    "yield",
];

/// A character of a name. Any non-ASCII one counts as one, which keeps the
/// Unicode tables of `char::is_alphanumeric` out of the minifier's wasm: a name
/// read too long is a missed regex, which is the old output.
fn is_word(c: char) -> bool {
    !c.is_ascii() || c.is_ascii_alphanumeric() || matches!(c, '_' | '$')
}

/// Whether a `/` that follows `written`, the output so far, may start a regex.
/// After a name, a number, a closing bracket or a string it divides, and where
/// this cannot tell (a `/`, a `.`, `#`) it is taken to divide.
pub(crate) fn may_start(written: &str) -> bool {
    let Some(last) = written.chars().next_back() else {
        return true;
    };
    // `[...(/a/)]`'s spread: three dots start an expression, one is a member.
    if written.ends_with("...") {
        return true;
    }
    // `a++ / b` and `a-- / b` divide: the operator is a postfix one.
    if matches!(last, '+' | '-') && written.chars().rev().nth(1) == Some(last) {
        return false;
    }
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
    // `.await` is a member, `...await` a spread of the keyword's operand.
    let member = before.ends_with('.') && !before.ends_with("...");
    !member && (KEYWORDS.contains(&word) || word == "await")
}

/// A literal found after the `/` that opened it.
pub(crate) struct Literal {
    /// How many characters it takes, the closing `/` included.
    pub(crate) len: usize,
    /// Whether it holds a tab.
    pub(crate) has_tab: bool,
}

/// The literal that `body`, which follows the `/` that opened it, closes. A
/// literal ends at its closing `/` on the same line: a `/` in a class (`[...]`)
/// or after a backslash does not close it. `None` when a line break, the end of
/// `body` or the 1,024th character comes first, or when the closing `/` is
/// followed by `/` or `*`, which is a comment that the minifier must see whole.
pub(crate) fn literal(body: &[char]) -> Option<Literal> {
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
            '/' if !in_class => {
                let comment = matches!(body.get(at + 1), Some('/' | '*'));
                return (!comment).then_some(Literal {
                    len: at + 1,
                    has_tab,
                });
            }
            '\t' => has_tab = true,
            '\n' | '\r' | '\u{2028}' | '\u{2029}' => return None,
            _ => {}
        }
    }
    None
}
