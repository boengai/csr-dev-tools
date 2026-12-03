//! The block level of Markdown.

mod code;
mod list;
mod quoted;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Block {
    Heading {
        level: u8,
        content: String,
    },
    Paragraph {
        content: String,
    },
    Code {
        language: String,
        content: String,
    },
    Blockquote {
        children: Vec<Block>,
    },
    UnorderedList {
        items: Vec<ListItem>,
    },
    OrderedList {
        start: u32,
        items: Vec<ListItem>,
    },
    ThematicBreak,
    RawHtml {
        content: String,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ListItem {
    pub(crate) checked: Option<bool>,
    pub(crate) content: String,
}

/// How many quotes may nest. A line past it that starts with `>` is text: the
/// blocks stay this deep, so rendering them cannot use up the call stack.
const MAX_DEPTH: usize = 256;

/// Parses Markdown into its blocks.
pub(crate) fn parse_blocks(input: &str) -> Vec<Block> {
    parse_blocks_in(input, 0)
}

/// [`parse_blocks`] for the content of a quote that `depth` quotes enclose.
fn parse_blocks_in(input: &str, depth: usize) -> Vec<Block> {
    let lines: Vec<&str> = input.lines().collect();
    let mut rest = lines.as_slice();
    let mut blocks = Vec::new();
    // Every turn takes at least one line, so there are no more turns than lines.
    for _ in 0..lines.len() {
        let Some((first, tail)) = rest.split_first() else {
            break;
        };
        if first.trim().is_empty() {
            rest = tail;
            continue;
        }
        let (block, after) = next_block(first, rest, depth);
        blocks.push(block);
        rest = after;
    }
    blocks
}

/// The block that starts on `first`, the first of `lines`, and the lines after
/// it. The order of the checks decides what an ambiguous line is.
fn next_block<'a>(first: &str, lines: &'a [&'a str], depth: usize) -> (Block, &'a [&'a str]) {
    let one_line = |block| (block, lines.get(1..).unwrap_or_default());
    if let Some(fence) = code::detect_fence(first) {
        return code::parse_fenced(lines, &fence);
    }
    // Before the lists, since `- - -` would also start one.
    if is_thematic_break(first) {
        return one_line(Block::ThematicBreak);
    }
    if let Some(heading) = parse_atx_heading(first) {
        return one_line(heading);
    }
    if depth < MAX_DEPTH && quoted::is_blockquote_start(first) {
        return quoted::parse_blockquote(lines, depth);
    }
    if is_html_block_start(first) {
        return parse_html_block(lines);
    }
    if lines
        .get(1)
        .is_some_and(|next| quoted::is_table_separator(next))
    {
        return quoted::parse_table(lines);
    }
    if list::ordered_item(first).is_some() {
        return list::parse_ordered(lines);
    }
    if list::unordered_item(first).is_some() {
        return list::parse_unordered(lines);
    }
    if code::indented_line(first).is_some() {
        return code::parse_indented(lines);
    }
    parse_paragraph(lines)
}

/// Splits `lines` after the first one and every following line that comes
/// before the first one that `ends` the block.
fn split_block<'a>(
    lines: &'a [&'a str],
    ends: impl Fn(&str) -> bool,
) -> (&'a [&'a str], &'a [&'a str]) {
    let tail = lines.get(1..).unwrap_or_default();
    let more = tail.iter().position(|line| ends(line));
    let rest = more.map_or(Default::default(), |at| tail.get(at..).unwrap_or_default());
    let block = lines.get(..lines.len() - rest.len()).unwrap_or(lines);
    (block, rest)
}

fn is_thematic_break(line: &str) -> bool {
    let trimmed = line.trim();
    let Some(mark @ ('-' | '*' | '_')) = trimmed.chars().next() else {
        return false;
    };
    trimmed.chars().all(|c| c == mark || c == ' ')
        && trimmed.chars().filter(|&c| c == mark).count() >= 3
}

fn parse_atx_heading(line: &str) -> Option<Block> {
    let trimmed = line.trim_start();
    let rest = trimmed.trim_start_matches('#');
    let level = u8::try_from(trimmed.len() - rest.len()).ok()?;
    // The marks must be followed by a space, or end the line.
    if !(1..=6).contains(&level) || !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    let content = rest.trim().trim_end_matches('#').trim().to_string();
    Some(Block::Heading { level, content })
}

/// Columns of leading spaces and tabs on `line`: a tab goes to the next
/// multiple of 4, as in `CommonMark`.
fn indent_width(line: &str) -> usize {
    let mut width = 0;
    for byte in line.bytes() {
        match byte {
            b' ' => width += 1,
            b'\t' => width = (width / 4 + 1) * 4,
            _ => break,
        }
    }
    width
}

/// The elements whose opening tag starts an HTML block.
const OPENERS: [&str; 14] = [
    "script", "pre", "style", "textarea", "div", "table", "form", "iframe", "object", "svg",
    "embed", "base", "meta", "img",
];

/// The elements whose closing tag starts one too.
const CLOSERS: [&str; 6] = ["div", "table", "form", "iframe", "object", "svg"];

/// Whether `line` starts an HTML block. As in `CommonMark` (0.31, section 4.6) a
/// line indented four columns or more is an indented code block, never HTML. A
/// closing tag of one of the block elements below starts a block too (type 6:
/// `<` or `</` and the name), so `</div>` after a `</pre>` block is not text.
fn is_html_block_start(line: &str) -> bool {
    if indent_width(line) >= 4 {
        return false;
    }
    let trimmed = line.trim_start().to_ascii_lowercase();
    if trimmed.starts_with("<!--") {
        return true;
    }
    // The tag name must end at whitespace, `>`, `/` or the end of the line
    // (`CommonMark` types 1 and 6): `<div-widget>` and `</div-widget>` are
    // other elements and are not block starts.
    let name_ends_at = |rest: &str| {
        rest.bytes()
            .next()
            .is_none_or(|byte| byte.is_ascii_whitespace() || byte == b'>' || byte == b'/')
    };
    // `<img` alone at the end of a line is a multi-line inline image, not a
    // block start: it needs `<img ` , `<img>` or `<img/`.
    let opens = trimmed.strip_prefix('<').is_some_and(|rest| {
        OPENERS.iter().any(|name| {
            rest.strip_prefix(name)
                .is_some_and(|after| name_ends_at(after) && !(*name == "img" && after.is_empty()))
        })
    });
    let closes = trimmed.strip_prefix("</").is_some_and(|rest| {
        CLOSERS
            .iter()
            .any(|name| rest.strip_prefix(name).is_some_and(name_ends_at))
    });
    opens || closes
}

/// The raw-text tag a line opens (`script`, `pre`, `style`, `textarea`):
/// `CommonMark` HTML block type 1, which does not end at a blank line but at a
/// line holding the matching closing tag (or at the end of the document). The
/// line must be indented at most 3 columns and the name must end at a space,
/// tab, `>` or the end of the line: `<styles>` and `<pre-x>` are other
/// elements and use the blank-line rule.
fn raw_text_block_tag(line: &str) -> Option<&'static str> {
    if indent_width(line) >= 4 {
        return None;
    }
    let bytes = line.trim_start().as_bytes();
    ["script", "pre", "style", "textarea"]
        .into_iter()
        .find(|name| {
            let end = name.len();
            bytes.first() == Some(&b'<')
                && bytes
                    .get(1..=end)
                    .is_some_and(|found| found.eq_ignore_ascii_case(name.as_bytes()))
                && bytes
                    .get(end + 1)
                    .is_none_or(|byte| matches!(byte, b' ' | b'\t' | b'>'))
        })
}

/// Whether `line` holds `</name>`, whatever its case, with `>` right after the
/// name. `CommonMark` type 1 ends on exactly that, so `</pre\n>` does not end a
/// block: it runs on to a later `</pre>` or the end of the text, and is
/// sanitized as one unit.
fn line_closes_raw_text(line: &str, name: &str) -> bool {
    let bytes = line.as_bytes();
    let end = name.len();
    line.match_indices("</").any(|(at, _)| {
        bytes
            .get(at + 2..at + 2 + end)
            .is_some_and(|found| found.eq_ignore_ascii_case(name.as_bytes()))
            && bytes.get(at + 2 + end) == Some(&b'>')
    })
}

/// Raw HTML runs to the next blank line, or, for an element whose content is
/// raw text, through the line that closes it.
fn parse_html_block<'a>(lines: &'a [&'a str]) -> (Block, &'a [&'a str]) {
    let (block, rest) = match lines.first().and_then(|line| raw_text_block_tag(line)) {
        Some(name) => {
            let end = lines
                .iter()
                .position(|line| line_closes_raw_text(line, name))
                .map_or(lines.len(), |at| at + 1);
            lines.split_at(end)
        }
        None => split_block(lines, |line| line.trim().is_empty()),
    };
    let content = block.join("\n");
    (Block::RawHtml { content }, rest)
}

fn parse_paragraph<'a>(lines: &'a [&'a str]) -> (Block, &'a [&'a str]) {
    let (block, rest) = split_block(lines, ends_paragraph);
    let content = block.join("\n");
    (Block::Paragraph { content }, rest)
}

/// A blank line, or the start of a block that can interrupt a paragraph.
fn ends_paragraph(line: &str) -> bool {
    line.trim().is_empty()
        || parse_atx_heading(line).is_some()
        || is_thematic_break(line)
        || code::detect_fence(line).is_some()
        || list::unordered_item(line).is_some()
        || list::ordered_item(line).is_some()
        || is_html_block_start(line)
        // A lone `>` does not interrupt.
        || line.trim_start().starts_with("> ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heading(level: u8, content: &str) -> Block {
        Block::Heading {
            level,
            content: content.into(),
        }
    }

    fn paragraph(content: &str) -> Block {
        Block::Paragraph {
            content: content.into(),
        }
    }

    fn item(checked: Option<bool>, content: &str) -> ListItem {
        ListItem {
            checked,
            content: content.into(),
        }
    }

    #[test]
    fn html_block_start_needs_the_whole_tag_name() {
        for line in [
            "<div>",
            "<div class=\"a\">",
            "<DIV",
            "</div>",
            "</table >",
            "<pre>",
            "<textarea\tx>",
            "<img src=a>",
            "<img/>",
            "<br-x>",
            "<!-- c -->",
            "<svg/>",
            "</form",
        ] {
            let expected = !line.starts_with("<br-x");
            assert_eq!(is_html_block_start(line), expected, "{line:?}");
        }
        for line in [
            "<div-widget>",
            "</div-widget>",
            "<textarea-widget>",
            "<prefix>",
            "<divx>",
            "</tables>",
            "<imgx>",
            "<img",
            "<style-guide>",
            "<formula>",
            "</svgs>",
        ] {
            assert!(!is_html_block_start(line), "{line:?}");
        }
    }

    #[test]
    fn parses_a_heading() {
        assert_eq!(parse_blocks("# Hello"), [heading(1, "Hello")]);
    }

    #[test]
    fn parses_a_paragraph() {
        let blocks = parse_blocks("This is a paragraph.");
        assert_eq!(blocks, [paragraph("This is a paragraph.")]);
    }

    #[test]
    fn parses_a_fenced_code_block_with_its_language() {
        let code = Block::Code {
            language: "rust".into(),
            content: "fn main() {}".into(),
        };
        assert_eq!(parse_blocks("```rust\nfn main() {}\n```"), [code]);
    }

    #[test]
    fn parses_a_blockquote() {
        let quote = Block::Blockquote {
            children: vec![paragraph("This is a quote")],
        };
        assert_eq!(parse_blocks("> This is a quote"), [quote]);
    }

    #[test]
    fn parses_an_unordered_list() {
        let list = Block::UnorderedList {
            items: vec![item(None, "Item 1"), item(None, "Item 2")],
        };
        assert_eq!(parse_blocks("- Item 1\n- Item 2"), [list]);
    }

    #[test]
    fn parses_an_ordered_list() {
        let list = Block::OrderedList {
            start: 3,
            items: vec![item(None, "First"), item(None, "Second")],
        };
        assert_eq!(parse_blocks("3. First\n9. Second"), [list]);
    }

    #[test]
    fn parses_a_task_list() {
        let list = Block::UnorderedList {
            items: vec![item(Some(false), "Unchecked"), item(Some(true), "Checked")],
        };
        assert_eq!(parse_blocks("- [ ] Unchecked\n- [x] Checked"), [list]);
    }

    #[test]
    fn parses_a_thematic_break() {
        assert_eq!(parse_blocks("---"), [Block::ThematicBreak]);
    }

    #[test]
    fn parses_a_table() {
        let table = Block::Table {
            headers: vec!["Name".into(), "Age".into()],
            rows: vec![
                vec!["Alice".into(), "30".into()],
                vec!["Bob".into(), "25".into()],
            ],
        };
        let input = "| Name | Age |\n| --- | --- |\n| Alice | 30 |\n| Bob | 25 |";
        assert_eq!(parse_blocks(input), [table]);
    }
}
