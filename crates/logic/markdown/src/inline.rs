//! The marks inside a line of Markdown.

mod spans;

use std::cell::Cell;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Inline {
    Text(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Code(String),
    Link { text: Vec<Inline>, url: String },
    Image { alt: String, src: String },
    LineBreak,
    Strikethrough(Vec<Inline>),
}

/// An element and the text after it.
type Parsed<'a> = Option<(Inline, &'a [char])>;

/// How many marks may nest. A mark past it is text: the elements stay this
/// deep, so reading and rendering them cannot use up the call stack.
const MAX_DEPTH: usize = 256;

/// The chars that the scans for a mark's end may read, for each char of the
/// text they are made over: a text where marks open and never close, `[` or
/// `<` or a run of spaces over and over, would otherwise be read once for each
/// of them. A text with that many unclosed marks is read as text from there.
/// It is as many as a text nested to [`MAX_DEPTH`] marks needs, which reads
/// what is left of it at each level.
const SCAN_PER_CHAR: usize = MAX_DEPTH;

/// What a short text may scan beyond [`SCAN_PER_CHAR`].
const SCAN_FLOOR: usize = 4096;

/// How much more the scans over one text may read.
struct Scan {
    left: Cell<usize>,
}

impl Scan {
    fn over(len: usize) -> Self {
        let left = len.saturating_mul(SCAN_PER_CHAR).saturating_add(SCAN_FLOOR);
        Self {
            left: Cell::new(left),
        }
    }

    /// Takes `cost` chars from what is left, and says whether any was left to
    /// take. The one that takes it to nothing is read; the next is not.
    fn step(&self, cost: usize) -> bool {
        let left = self.left.get();
        self.left.set(left.saturating_sub(cost));
        left > 0
    }

    /// The items of `items` that the scan may still read, one char each: the
    /// scan reaches the end of its text where the budget does.
    fn limit<'a, I: Iterator + 'a>(&'a self, items: I) -> impl Iterator<Item = I::Item> + 'a {
        items.take_while(|_| self.step(1))
    }
}

pub(crate) fn parse_inline(input: &str) -> Vec<Inline> {
    let chars = input.chars().collect::<Vec<char>>();
    parse_chars(&chars, &Scan::over(chars.len()), 0)
}

fn parse_chars(mut rest: &[char], scan: &Scan, depth: usize) -> Vec<Inline> {
    let mut found = Vec::new();
    let mut text = String::new();
    while let Some((&first, tail)) = rest.split_first() {
        if let Some((element, after)) = element_at(rest, scan, depth) {
            if !text.is_empty() {
                found.push(Inline::Text(std::mem::take(&mut text)));
            }
            found.push(element);
            rest = after;
        } else if first == ' ' {
            // No line break ends this run of spaces at its first, so none ends
            // it at any other: the scan from each would stop at the same char.
            let run = rest.iter().take_while(|&&c| c == ' ').count().max(1);
            let (spaces, after) = rest.split_at_checked(run).unwrap_or((rest, &[]));
            text.extend(spaces);
            rest = after;
        } else {
            text.push(first);
            rest = tail;
        }
    }
    if !text.is_empty() {
        found.push(Inline::Text(text));
    }
    found
}

/// The element that starts here, if one does. Where two marks share a first
/// character, the order of the arms decides.
fn element_at<'a>(rest: &'a [char], scan: &Scan, depth: usize) -> Parsed<'a> {
    let wrap = |mark: &[char], element: fn(Vec<Inline>) -> Inline| {
        wrapped(rest, mark, element, scan, depth)
    };
    match rest {
        ['`', ..] => spans::code(rest, scan),
        ['~', '~', ..] => wrap(&['~', '~'], Inline::Strikethrough),
        ['!', '[', ..] => spans::image(rest, scan),
        ['[', ..] => spans::link(rest, scan, depth),
        ['<', ..] => spans::autolink(rest, scan, depth),
        // A `**` that is never closed may still open a `*`.
        ['*', '*', ..] => {
            wrap(&['*', '*'], Inline::Strong).or_else(|| wrap(&['*'], Inline::Emphasis))
        }
        ['_', '_', ..] => {
            wrap(&['_', '_'], Inline::Strong).or_else(|| wrap(&['_'], Inline::Emphasis))
        }
        ['*', ..] => wrap(&['*'], Inline::Emphasis),
        ['_', ..] => wrap(&['_'], Inline::Emphasis),
        _ => spans::line_break(rest, scan),
    }
}

/// An element whose content sits between two copies of `mark`.
fn wrapped<'a>(
    rest: &'a [char],
    mark: &[char],
    element: fn(Vec<Inline>) -> Inline,
    scan: &Scan,
    depth: usize,
) -> Parsed<'a> {
    if depth >= MAX_DEPTH {
        return None;
    }
    let (content, after) = spans::delimited(rest, mark, scan)?;
    Some((element(parse_chars(content, scan, depth + 1)), after))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(text: &str) -> Inline {
        Inline::Text(text.into())
    }

    #[test]
    fn parses_plain_text() {
        assert_eq!(parse_inline("Hello world"), [text("Hello world")]);
    }

    #[test]
    fn parses_strong_emphasis_and_strikethrough() {
        let found = parse_inline("**bold**_it_~~text~~");
        let expected = [
            Inline::Strong(vec![text("bold")]),
            Inline::Emphasis(vec![text("it")]),
            Inline::Strikethrough(vec![text("text")]),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn parses_inline_code() {
        assert_eq!(parse_inline("`code`"), [Inline::Code("code".into())]);
    }

    #[test]
    fn parses_a_link_and_an_image() {
        let found = parse_inline("[text](https://example.com)![alt](image.png)");
        let expected = [
            Inline::Link {
                text: vec![text("text")],
                url: "https://example.com".into(),
            },
            Inline::Image {
                alt: "alt".into(),
                src: "image.png".into(),
            },
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_text_may_scan_in_proportion_to_its_length() {
        assert_eq!(Scan::over(10).left.get(), 10 * MAX_DEPTH + 4096);
        assert_eq!(Scan::over(0).left.get(), 4096);
        assert_eq!(Scan::over(usize::MAX).left.get(), usize::MAX);
        assert_eq!(MAX_DEPTH, 256);
    }

    #[test]
    fn the_step_that_takes_the_last_of_the_budget_is_read_and_the_next_is_not() {
        let scan = Scan { left: Cell::new(3) };
        assert!(scan.step(1));
        assert_eq!(scan.left.get(), 2);
        assert!(scan.step(0));
        assert_eq!(scan.left.get(), 2);
        assert!(scan.step(5));
        assert_eq!(scan.left.get(), 0);
        assert!(!scan.step(1));
        assert!(!scan.step(0));
        assert_eq!(scan.left.get(), 0);
    }

    #[test]
    fn a_limited_scan_reads_what_the_budget_allows_and_charges_it() {
        let scan = Scan { left: Cell::new(3) };
        assert_eq!(scan.limit(0..10).collect::<Vec<_>>(), [0, 1, 2]);
        assert_eq!(scan.limit(0..10).count(), 0);
        let scan = Scan::over(0);
        assert_eq!(scan.limit(0..10).count(), 10);
        assert_eq!(scan.left.get(), 4096 - 10);
    }
}
