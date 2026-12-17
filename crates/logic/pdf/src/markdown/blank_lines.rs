//! The blank lines that make a list loose, read from the Markdown source.

use std::ops::Range;

use pulldown_cmark::{Event, Tag, TagEnd};

/// A block that closed in a list item, or an item that closed in a list.
#[derive(Clone, Copy)]
struct Closed {
    /// Where its source ends.
    end: usize,
    /// It ends with a blank line, or with a nested list that does.
    blank_after: bool,
}

enum Open {
    List(Option<Closed>),
    Item(Option<Closed>),
    Quote,
}

/// Finds the blank lines that make a list loose.
///
/// Markdown makes a list loose when a blank line separates two of its items,
/// or two blocks directly in one item. pulldown-cmark shows that only by
/// wrapping the text of the items in paragraphs, so a list whose items hold no
/// text (a quote, a code block) looks tight in the events. This reads the
/// blank lines from the source offsets instead.
#[derive(Default)]
pub(super) struct BlankLines {
    open: Vec<Open>,
}

impl BlankLines {
    /// Take the next event. Returns true when it shows that the innermost list
    /// open is loose.
    pub(super) fn observe(&mut self, md: &str, event: &Event<'_>, range: &Range<usize>) -> bool {
        let mut loose = false;
        match event {
            Event::Start(Tag::Item) => {
                if let Some(Open::List(Some(prev))) = self.open.last() {
                    // An item with no block ends with its marker's line, so the
                    // blank line after it is between the two items.
                    loose = prev.blank_after || blank_line_in(md, prev.end, range.start);
                }
                self.open.push(Open::Item(None));
            }
            Event::Start(Tag::List(_)) => {
                loose = self.gap_before_block(md, range.start);
                self.open.push(Open::List(None));
            }
            Event::Start(Tag::BlockQuote(_)) => {
                loose = self.gap_before_block(md, range.start);
                self.open.push(Open::Quote);
            }
            Event::Start(
                Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::CodeBlock(_)
                | Tag::Table(_)
                | Tag::HtmlBlock,
            ) => loose = self.gap_before_block(md, range.start),
            Event::Rule => {
                loose = self.gap_before_block(md, range.start);
                self.closed_block(range.end, false);
            }
            Event::End(TagEnd::Item) => {
                let Some(Open::Item(last)) = self.open.pop() else {
                    return false;
                };
                // The item's own last block ends where its last line does, and
                // what is left up to the end of the item is blank lines.
                let blank_after =
                    last.is_some_and(|c| c.blank_after || blank_line_in(md, c.end, range.end));
                if let Some(Open::List(prev)) = self.open.last_mut() {
                    *prev = Some(Closed {
                        end: range.end,
                        blank_after,
                    });
                }
            }
            Event::End(TagEnd::List(_)) => {
                let Some(Open::List(last)) = self.open.pop() else {
                    return false;
                };
                self.closed_block(range.end, last.is_some_and(|c| c.blank_after));
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                self.open.pop();
                self.closed_block(range.end, false);
            }
            Event::End(
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::CodeBlock
                | TagEnd::Table
                | TagEnd::HtmlBlock,
            ) => self.closed_block(range.end, false),
            _ => {}
        }
        loose
    }

    /// A block starts directly in an item: a blank line since the block before
    /// it makes the list loose.
    fn gap_before_block(&self, md: &str, start: usize) -> bool {
        match self.open.last() {
            Some(Open::Item(Some(prev))) => prev.blank_after || blank_line_in(md, prev.end, start),
            _ => false,
        }
    }

    fn closed_block(&mut self, end: usize, blank_after: bool) {
        if let Some(Open::Item(last)) = self.open.last_mut() {
            *last = Some(Closed { end, blank_after });
        }
    }
}

/// Whether `md[from..to]` holds a blank line. A line counts as blank when only
/// spaces, tabs and the `>` of the quotes around the list are on it. The text
/// before the first line break is the rest of the line `from` is on, unless
/// `from` starts a line; the text after the last is the start of the line `to`
/// is on, so neither is a line of its own. A line ends in `\n`, `\r\n` or `\r`.
fn blank_line_in(md: &str, from: usize, to: usize) -> bool {
    if from >= to {
        return false;
    }
    let bytes = md.as_bytes();
    let at_line_start = from == 0
        || bytes.get(from - 1) == Some(&b'\n')
        || (bytes.get(from - 1) == Some(&b'\r') && bytes.get(from) != Some(&b'\n'));
    let gap = md.get(from..to).unwrap_or("").replace("\r\n", "\n");
    let mut lines = gap.split(['\n', '\r']).peekable();
    let mut first = true;
    while let Some(line) = lines.next() {
        let whole = lines.peek().is_some() && (!first || at_line_start);
        first = false;
        if whole && line.chars().all(|c| matches!(c, ' ' | '\t' | '>')) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use pulldown_cmark::{Options, Parser};

    use super::*;

    #[test]
    fn blank_line_detection_agrees_with_pulldown_cmark_on_lists_of_blocks() {
        // pulldown-cmark wraps the text of a list's items in paragraphs when
        // the list is loose. Lists of quotes and code blocks have no text, so
        // add one last item with text: whether that gets a paragraph is the
        // parser's own answer for the list, and ours has to be the same.
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut rnd = move |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        let mut seen = [0usize; 2];
        for _ in 0..3000 {
            // The list is sometimes inside a quote, which prefixes every line.
            let quote = if rnd(3) == 0 { "> " } else { "" };
            let mut lines: Vec<String> = vec![];
            for item in 0..2 + rnd(2) {
                if item > 0 && rnd(3) == 0 {
                    lines.push(String::new());
                }
                if rnd(6) == 0 {
                    lines.push("-".into());
                    continue;
                }
                for block in 0..=rnd(2) {
                    if block > 0 && rnd(3) == 0 {
                        lines.push(String::new());
                    }
                    let lead = if block == 0 { "- " } else { "  " };
                    match rnd(3) {
                        0 => lines.push(format!("{lead}> q")),
                        1 => {
                            lines.push(format!("{lead}```"));
                            if rnd(4) == 0 {
                                lines.push(String::new());
                            }
                            lines.push("  ```".into());
                        }
                        _ => {
                            lines.push(format!("{lead}- > n"));
                            if rnd(2) == 0 {
                                if rnd(2) == 0 {
                                    lines.push(String::new());
                                }
                                lines.push("    - > m".into());
                            }
                        }
                    }
                }
            }
            let md = lines.iter().fold(String::new(), |mut all, line| {
                all.push_str(format!("{quote}{line}").trim_end());
                all.push('\n');
                all
            });

            let with_text = format!("{md}{quote}- p\n");
            let events: Vec<Event<'_>> = Parser::new_ext(&with_text, Options::empty()).collect();
            let loose_by_parser = events
                .windows(2)
                .any(|w| matches!((&w[0], &w[1]), (Event::Start(Tag::Paragraph), Event::Text(t)) if &**t == "p"));

            let mut blanks = BlankLines::default();
            let mut loose = false;
            for (event, range) in Parser::new_ext(&md, Options::empty()).into_offset_iter() {
                let lists_open = blanks
                    .open
                    .iter()
                    .filter(|o| matches!(o, Open::List(_)))
                    .count();
                // What the event shows is about the innermost list open
                // before it: the outer one when that is the only one.
                if blanks.observe(&md, &event, &range) && lists_open == 1 {
                    loose = true;
                }
            }
            assert_eq!(loose, loose_by_parser, "markdown:\n{md}");
            seen[usize::from(loose)] += 1;
        }
        assert!(
            seen[0] > 300 && seen[1] > 300,
            "the cases should cover both: {seen:?}"
        );
    }
}
