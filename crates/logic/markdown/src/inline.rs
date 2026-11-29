//! The marks inside a line of Markdown.

mod spans;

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

pub(crate) fn parse_inline(input: &str) -> Vec<Inline> {
    parse_chars(&input.chars().collect::<Vec<char>>())
}

fn parse_chars(mut rest: &[char]) -> Vec<Inline> {
    let mut found = Vec::new();
    let mut text = String::new();
    while let Some((&first, tail)) = rest.split_first() {
        if let Some((element, after)) = element_at(rest) {
            if !text.is_empty() {
                found.push(Inline::Text(std::mem::take(&mut text)));
            }
            found.push(element);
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
fn element_at(rest: &[char]) -> Parsed<'_> {
    match rest {
        ['`', ..] => spans::code(rest),
        ['~', '~', ..] => wrapped(rest, &['~', '~'], Inline::Strikethrough),
        ['!', '[', ..] => spans::image(rest),
        ['[', ..] => spans::link(rest),
        ['<', ..] => spans::autolink(rest),
        // A `**` that is never closed may still open a `*`.
        ['*', '*', ..] => wrapped(rest, &['*', '*'], Inline::Strong)
            .or_else(|| wrapped(rest, &['*'], Inline::Emphasis)),
        ['_', '_', ..] => wrapped(rest, &['_', '_'], Inline::Strong)
            .or_else(|| wrapped(rest, &['_'], Inline::Emphasis)),
        ['*', ..] => wrapped(rest, &['*'], Inline::Emphasis),
        ['_', ..] => wrapped(rest, &['_'], Inline::Emphasis),
        _ => spans::line_break(rest),
    }
}

/// An element whose content sits between two copies of `mark`.
fn wrapped<'a>(rest: &'a [char], mark: &[char], element: fn(Vec<Inline>) -> Inline) -> Parsed<'a> {
    let (content, after) = spans::delimited(rest, mark)?;
    Some((element(parse_chars(content)), after))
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
}
