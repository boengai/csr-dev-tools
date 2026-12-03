//! HTML beautifying, and the minifier in `html/minify.rs`.

mod minify;

use crate::scan::{indent_unit, push_indent, run_len};

pub use minify::minify;

const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

fn is_void_element(name: &str) -> bool {
    VOID_ELEMENTS.contains(&name.to_lowercase().as_str())
}

/// The name in what stands between `<` and `>`: `div` for `div class="a"`.
fn tag_name(inner: &str) -> &str {
    inner
        .split(|c: char| c.is_whitespace() || c == '/')
        .next()
        .unwrap_or("")
}

/// A line of the output, by what it does to the depth.
enum Line {
    /// An opening tag: what follows is inside it.
    Open(String),
    /// A closing tag.
    Close(String),
    /// A void or self-closing tag, a comment or text.
    Leaf(String),
}

/// No such place.
const NONE: usize = usize::MAX;

/// What a scan that starts at a `<` would find, worked out once from the end of
/// the text. A `<` that nothing closes would otherwise read to the end of the
/// text, and so would the next, and the next: the squares of the length. Only
/// the `<` are kept, so the memory goes with how much markup there is, not with
/// the length of the text.
struct Ends {
    /// One for each `<`, in the order they come.
    lts: Vec<Lt>,
}

struct Lt {
    at: usize,
    /// The first `>` after it outside quotes.
    tag: usize,
    /// The start of the first `-->` after a `<!--` that it opens.
    comment: usize,
}

impl Ends {
    fn of(chars: &[char]) -> Self {
        // What a scan that starts at the next place finds, if it starts outside
        // quotes, in a single quote or in a double quote.
        let mut scan = [NONE; 3];
        // The start of the first `-->` at or after each of the next four places.
        let mut dashes = [NONE; 4];
        let mut lts = Vec::new();
        for (at, &c) in chars.iter().enumerate().rev() {
            let [outside, single, double] = scan;
            scan = [
                match c {
                    '>' => at,
                    '"' => double,
                    '\'' => single,
                    _ => outside,
                },
                if c == '\'' { outside } else { single },
                if c == '"' { outside } else { double },
            ];
            if c == '<' {
                // The `<` is no quote and no `>`, so a scan from it is one from the next.
                lts.push(Lt {
                    at,
                    tag: scan[0],
                    comment: dashes[3],
                });
            }
            let here = if chars[at..].starts_with(&['-', '-', '>']) {
                at
            } else {
                dashes[0]
            };
            dashes = [here, dashes[0], dashes[1], dashes[2]];
        }
        lts.reverse();
        Self { lts }
    }

    /// The `<` at `at`.
    fn lt(&self, at: usize) -> Option<&Lt> {
        let found = self.lts.binary_search_by_key(&at, |lt| lt.at);
        found.ok().map(|index| &self.lts[index])
    }

    /// How many of `chars` from the `<` at `at` run through the end of a
    /// comment, if one starts there.
    fn comment_len(&self, chars: &[char], at: usize) -> Option<usize> {
        let opens = chars.get(at + 1..at + 4) == Some(&['!', '-', '-']);
        let end = self.lt(at)?.comment;
        (opens && end != NONE).then(|| end - at + 2)
    }

    /// How many of `chars` after the `<` at `at` run through the `>` that
    /// closes the tag. A `>` inside quotes does not.
    fn tag_len(&self, at: usize) -> Option<usize> {
        let end = self.lt(at)?.tag;
        (end != NONE).then(|| end - at)
    }
}

fn tag(text: String, inner: &[char]) -> Line {
    let inner: String = inner.iter().collect();
    let inner = inner.trim();
    if inner.starts_with('/') {
        Line::Close(text)
    } else if inner.ends_with('/') || is_void_element(tag_name(inner)) {
        Line::Leaf(text)
    } else {
        Line::Open(text)
    }
}

/// `<` and the first `len` of `tail`, and what follows them.
fn markup(tail: &[char], len: usize) -> (String, &[char]) {
    let (taken, rest) = tail.split_at(len);
    let mut text = String::from('<');
    text.extend(taken);
    (text, rest)
}

fn lines(input: &str) -> Vec<Line> {
    let chars: Vec<char> = input.chars().collect();
    let ends = Ends::of(&chars);
    let mut lines = Vec::new();
    let mut rest = chars.as_slice();

    while let [first, tail @ ..] = rest {
        let at = chars.len() - rest.len();
        rest = if *first != '<' {
            let (more, after) = tail.split_at(run_len(tail, |c| c != '<'));
            let mut text = String::from(*first);
            text.extend(more);
            let text = text.trim();
            if !text.is_empty() {
                lines.push(Line::Leaf(text.to_string()));
            }
            after
        } else if let Some(len) = ends.comment_len(&chars, at) {
            let (comment, after) = markup(tail, len);
            lines.push(Line::Leaf(comment));
            after
        } else if let Some(len) = ends.tag_len(at) {
            let (text, after) = markup(tail, len);
            lines.push(tag(text, &tail[..len - 1]));
            after
        } else {
            // Nothing closes this `<`, so it is text.
            lines.push(Line::Leaf("<".to_string()));
            tail
        };
    }

    lines
}

/// Blank input has no lines, so it gives an empty string.
pub fn format(input: &str, indent: u32, use_tabs: bool) -> String {
    let unit = indent_unit(indent, use_tabs);
    let mut out = String::new();
    let mut depth: usize = 0;

    for line in lines(input) {
        let (text, opens) = match line {
            Line::Open(text) => (text, true),
            Line::Close(text) => {
                depth = depth.saturating_sub(1);
                (text, false)
            }
            Line::Leaf(text) => (text, false),
        };
        if !out.is_empty() {
            out.push('\n');
        }
        push_indent(&mut out, &unit, depth);
        out.push_str(&text);
        if opens {
            depth += 1;
        }
    }

    out
}
