use std::cell::Cell;

/// Inline-level AST nodes for markdown.
#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    Text(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Code(String),
    Link {
        text: Vec<Inline>,
        url: String,
        title: Option<String>,
    },
    Image {
        alt: String,
        src: String,
    },
    LineBreak,
    Strikethrough(Vec<Inline>),
}

/// How many marks may nest. A mark past it is read as text: the elements stay
/// this deep, so parsing, rendering and dropping them cannot use up the call
/// stack (the wasm module runs on a stack of about 1 MiB, and a trap there
/// leaves the module broken for every later call).
pub const MAX_DEPTH: usize = 256;

/// The chars that the scans for a mark's end may read, for each char of the
/// text they are made over. A text where marks open and never close (`[` or
/// `<` or a backtick run, over and over) would otherwise be read once from each
/// of them, which is quadratic; a text with more unclosed marks than this
/// budget allows is read as text from there. It is as many as a text nested to
/// [`MAX_DEPTH`] marks needs, which reads what is left of it at each level.
const SCAN_PER_CHAR: usize = MAX_DEPTH;

/// What a short text may scan beyond [`SCAN_PER_CHAR`].
const SCAN_FLOOR: usize = 4096;

/// How much more the scans over one text, nested marks included, may read.
pub struct Scan {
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
}

/// Parse inline markdown elements from text content.
///
/// Parsing priority: code spans > strikethrough > images > links > autolinks > strong > emphasis > hard line breaks > text
pub fn parse_inline(input: &str) -> Vec<Inline> {
    let scan = Scan::over(input.chars().count());
    parse_nested(input, &scan, 0)
}

/// [`parse_inline`] for the content of a mark that `depth` marks enclose, with
/// the budget of the whole text.
fn parse_nested(input: &str, scan: &Scan, depth: usize) -> Vec<Inline> {
    let mut result: Vec<Inline> = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut text_buf = String::new();

    while i < len {
        // Code span (highest priority)
        if chars[i] == '`' {
            if !text_buf.is_empty() {
                result.push(Inline::Text(text_buf.clone()));
                text_buf.clear();
            }
            if let Some((code, next)) = parse_code_span(&chars, i, scan) {
                result.push(Inline::Code(code));
                i = next;
                continue;
            }
        }

        // Strikethrough ~~
        if i + 1 < len && chars[i] == '~' && chars[i + 1] == '~' && depth < MAX_DEPTH {
            if let Some((content, next)) = find_delimited(&chars, i, "~~", "~~", scan) {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                let inner = parse_nested(&content, scan, depth + 1);
                result.push(Inline::Strikethrough(inner));
                i = next;
                continue;
            }
        }

        // Image ![alt](src)
        if i + 1 < len && chars[i] == '!' && chars[i + 1] == '[' {
            if let Some((alt, src, next)) = parse_image_or_link(&chars, i + 1, true, scan) {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                result.push(Inline::Image { alt, src });
                i = next;
                continue;
            }
        }

        // Link [text](url)
        if chars[i] == '[' && depth < MAX_DEPTH {
            if let Some((text, url, next)) = parse_image_or_link(&chars, i, false, scan) {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                let inner = parse_nested(&text, scan, depth + 1);
                result.push(Inline::Link {
                    text: inner,
                    url,
                    title: None,
                });
                i = next;
                continue;
            }
        }

        // Autolink <url>
        if chars[i] == '<' && depth < MAX_DEPTH {
            if let Some((url, next)) = parse_autolink(&chars, i, scan) {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                let display = parse_nested(&url, scan, depth + 1);
                result.push(Inline::Link {
                    text: display,
                    url: url.clone(),
                    title: None,
                });
                i = next;
                continue;
            }
        }

        // Strong ** or __
        if i + 1 < len && chars[i] == '*' && chars[i + 1] == '*' && depth < MAX_DEPTH {
            if let Some((content, next)) = find_delimited(&chars, i, "**", "**", scan) {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                let inner = parse_nested(&content, scan, depth + 1);
                result.push(Inline::Strong(inner));
                i = next;
                continue;
            }
        }
        if i + 1 < len && chars[i] == '_' && chars[i + 1] == '_' && depth < MAX_DEPTH {
            if let Some((content, next)) = find_delimited(&chars, i, "__", "__", scan) {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                let inner = parse_nested(&content, scan, depth + 1);
                result.push(Inline::Strong(inner));
                i = next;
                continue;
            }
        }

        // Emphasis * or _
        if chars[i] == '*' && depth < MAX_DEPTH {
            if let Some((content, next)) = find_delimited(&chars, i, "*", "*", scan) {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                let inner = parse_nested(&content, scan, depth + 1);
                result.push(Inline::Emphasis(inner));
                i = next;
                continue;
            }
        }
        if chars[i] == '_' && depth < MAX_DEPTH {
            if let Some((content, next)) = find_delimited(&chars, i, "_", "_", scan) {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                let inner = parse_nested(&content, scan, depth + 1);
                result.push(Inline::Emphasis(inner));
                i = next;
                continue;
            }
        }

        // Hard line break: trailing two spaces or backslash before newline
        if chars[i] == '\\' && i + 1 < len && chars[i + 1] == '\n' {
            if !text_buf.is_empty() {
                result.push(Inline::Text(text_buf.clone()));
                text_buf.clear();
            }
            result.push(Inline::LineBreak);
            i += 2;
            continue;
        }
        if chars[i] == ' ' && i + 1 < len && chars[i + 1] == ' ' {
            // Check if followed by newline
            let mut j = i + 2;
            while j < len && chars[j] == ' ' {
                j += 1;
            }
            if j < len && chars[j] == '\n' {
                if !text_buf.is_empty() {
                    result.push(Inline::Text(text_buf.clone()));
                    text_buf.clear();
                }
                result.push(Inline::LineBreak);
                i = j + 1;
                continue;
            }
            // No line break ends this run of spaces at its first, so none ends
            // it at any other: the scan from each would stop at the same char.
            text_buf.extend(&chars[i..j]);
            i = j;
            continue;
        }

        // Default: accumulate text
        text_buf.push(chars[i]);
        i += 1;
    }

    if !text_buf.is_empty() {
        result.push(Inline::Text(text_buf));
    }

    result
}

fn parse_code_span(chars: &[char], start: usize, scan: &Scan) -> Option<(String, usize)> {
    let len = chars.len();
    // Count opening backticks
    let mut ticks = 0;
    let mut i = start;
    while i < len && chars[i] == '`' {
        // A scan with nothing left to read has found no run.
        if !scan.step(1) {
            return None;
        }
        ticks += 1;
        i += 1;
    }
    // Find matching closing backticks
    let mut j = i;
    while j < len {
        if !scan.step(1) {
            return None;
        }
        if chars[j] == '`' {
            let mut close_ticks = 0;
            let close_start = j;
            while j < len && chars[j] == '`' {
                if !scan.step(1) {
                    return None;
                }
                close_ticks += 1;
                j += 1;
            }
            if close_ticks == ticks {
                let content: String = chars[i..close_start].iter().collect();
                // Trim single leading/trailing space if content has them
                let trimmed = if content.starts_with(' ')
                    && content.ends_with(' ')
                    && content.len() > 1
                {
                    &content[1..content.len() - 1]
                } else {
                    &content
                };
                return Some((trimmed.to_string(), j));
            }
        } else {
            j += 1;
        }
    }
    None
}

fn find_delimited(
    chars: &[char],
    start: usize,
    open: &str,
    close: &str,
    scan: &Scan,
) -> Option<(String, usize)> {
    let open_chars: Vec<char> = open.chars().collect();
    let close_chars: Vec<char> = close.chars().collect();
    let len = chars.len();

    // Verify opening delimiter
    if start + open_chars.len() > len {
        return None;
    }
    for (k, &oc) in open_chars.iter().enumerate() {
        if chars[start + k] != oc {
            return None;
        }
    }

    let content_start = start + open_chars.len();
    let mut i = content_start;

    while i + close_chars.len() <= len {
        if !scan.step(1) {
            return None;
        }
        let mut matches = true;
        for (k, &cc) in close_chars.iter().enumerate() {
            if chars[i + k] != cc {
                matches = false;
                break;
            }
        }
        if matches && i > content_start {
            let content: String = chars[content_start..i].iter().collect();
            return Some((content, i + close_chars.len()));
        }
        i += 1;
    }
    None
}

fn parse_image_or_link(
    chars: &[char],
    start: usize,
    is_image: bool,
    scan: &Scan,
) -> Option<(String, String, usize)> {
    let len = chars.len();
    if start >= len || chars[start] != '[' {
        return None;
    }

    // Find closing ]
    let mut depth = 0;
    let mut i = start + 1;
    let mut text_end = None;
    while i < len {
        if !scan.step(1) {
            return None;
        }
        if chars[i] == '[' {
            depth += 1;
        } else if chars[i] == ']' {
            if depth == 0 {
                text_end = Some(i);
                break;
            }
            depth -= 1;
        }
        i += 1;
    }
    let text_end = text_end?;

    // Must be followed by (
    if text_end + 1 >= len || chars[text_end + 1] != '(' {
        return None;
    }

    // Find closing )
    let url_start = text_end + 2;
    let mut paren_depth = 0;
    let mut j = url_start;
    let mut url_end = None;
    while j < len {
        if !scan.step(1) {
            return None;
        }
        if chars[j] == '(' {
            paren_depth += 1;
        } else if chars[j] == ')' {
            if paren_depth == 0 {
                url_end = Some(j);
                break;
            }
            paren_depth -= 1;
        }
        j += 1;
    }
    let url_end = url_end?;

    let text: String = chars[start + 1..text_end].iter().collect();
    let url: String = chars[url_start..url_end].iter().collect();

    let advance = if is_image {
        url_end + 1 // after the closing )
    } else {
        url_end + 1
    };

    Some((text, url, advance))
}

fn parse_autolink(chars: &[char], start: usize, scan: &Scan) -> Option<(String, usize)> {
    if chars[start] != '<' {
        return None;
    }
    let mut i = start + 1;
    let len = chars.len();
    while i < len && chars[i] != '>' && chars[i] != ' ' && chars[i] != '\n' {
        if !scan.step(1) {
            return None;
        }
        i += 1;
    }
    if i >= len || chars[i] != '>' {
        return None;
    }
    let content: String = chars[start + 1..i].iter().collect();
    // Must look like a URL
    if content.contains("://") || content.contains('@') {
        Some((content, i + 1))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plain_text() {
        let result = parse_inline("Hello world");
        assert_eq!(result, vec![Inline::Text("Hello world".to_string())]);
    }

    #[test]
    fn test_strong() {
        let result = parse_inline("**bold**");
        assert_eq!(
            result,
            vec![Inline::Strong(vec![Inline::Text("bold".to_string())])]
        );
    }

    #[test]
    fn test_emphasis() {
        let result = parse_inline("*italic*");
        assert_eq!(
            result,
            vec![Inline::Emphasis(vec![Inline::Text("italic".to_string())])]
        );
    }

    #[test]
    fn test_inline_code() {
        let result = parse_inline("`code`");
        assert_eq!(result, vec![Inline::Code("code".to_string())]);
    }

    #[test]
    fn test_link() {
        let result = parse_inline("[text](https://example.com)");
        assert_eq!(
            result,
            vec![Inline::Link {
                text: vec![Inline::Text("text".to_string())],
                url: "https://example.com".to_string(),
                title: None,
            }]
        );
    }

    #[test]
    fn test_image() {
        let result = parse_inline("![alt](image.png)");
        assert_eq!(
            result,
            vec![Inline::Image {
                alt: "alt".to_string(),
                src: "image.png".to_string(),
            }]
        );
    }

    #[test]
    fn test_strikethrough() {
        let result = parse_inline("~~text~~");
        assert_eq!(
            result,
            vec![Inline::Strikethrough(vec![Inline::Text(
                "text".to_string()
            )])]
        );
    }
}

#[cfg(test)]
mod bound_tests {
    use super::*;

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
    fn a_mark_past_the_depth_limit_is_text() {
        let nested = |levels: usize| format!("{}a{}", "[".repeat(levels), "](u)".repeat(levels));
        let depth = |inlines: &[Inline]| {
            let mut depth = 0;
            let mut level = inlines;
            while let [Inline::Link { text, .. }] = level {
                depth += 1;
                level = text;
            }
            depth
        };
        assert_eq!(depth(&parse_inline(&nested(255))), 255);
        assert_eq!(depth(&parse_inline(&nested(256))), 256);
        assert_eq!(depth(&parse_inline(&nested(257))), 256);
    }

    #[test]
    fn a_spent_budget_reads_the_rest_as_text() {
        // Nothing closes the first `[`, so nothing can: the scan from each of
        // the 3000 reads what is left of the text, and the budget runs out.
        let tail = "[a](b)";
        let text = format!("{}{tail}", "[".repeat(3_000));
        let link = |inlines: &[Inline]| inlines.iter().any(|i| matches!(i, Inline::Link { .. }));
        assert!(!link(&parse_inline(&text)));
        // A few are within the budget.
        let text = format!("{}{tail}", "[".repeat(100));
        assert!(link(&parse_inline(&text)));
    }
}
