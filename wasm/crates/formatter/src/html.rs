use crate::scan::push_indent;

const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param",
    "source", "track", "wbr",
];

fn is_void_element(tag: &str) -> bool {
    let name = tag.split_whitespace().next().unwrap_or("");
    VOID_ELEMENTS.contains(&name.to_lowercase().as_str())
}

/// Extract the tag name from a tag string like "div class=\"foo\"" -> "div"
fn tag_name(tag_content: &str) -> &str {
    let trimmed = tag_content.trim();
    // Handle closing tags: "/div" -> "div"
    let s = if trimmed.starts_with('/') {
        &trimmed[1..]
    } else {
        trimmed
    };
    s.split(|c: char| c.is_whitespace() || c == '/' || c == '>')
        .next()
        .unwrap_or("")
}

#[derive(Debug)]
enum Token {
    OpenTag(String),      // e.g. <div class="foo">
    CloseTag(String),     // e.g. </div>
    SelfClosing(String),  // e.g. <br />
    Comment(String),      // e.g. <!-- comment -->
    Text(String),
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let ends = Ends::of(&chars);
    let mut i = 0;

    while i < len {
        if chars[i] == '<' {
            // Check for comment
            if let Some(end) = ends.comment_end(&chars, i) {
                let comment: String = chars[i..end].iter().collect();
                tokens.push(Token::Comment(comment));
                i = end;
                continue;
            }

            // Find the closing >
            if let Some(close) = ends.tag_end(i) {
                let tag_str: String = chars[i..=close].iter().collect();
                let inner: String = chars[i + 1..close].iter().collect();
                let inner_trimmed = inner.trim();

                if inner_trimmed.starts_with('/') {
                    tokens.push(Token::CloseTag(tag_str));
                } else if inner_trimmed.ends_with('/') || is_void_element(inner_trimmed) {
                    tokens.push(Token::SelfClosing(tag_str));
                } else {
                    tokens.push(Token::OpenTag(tag_str));
                }
                i = close + 1;
            } else {
                // No closing >, treat as text
                tokens.push(Token::Text(chars[i].to_string()));
                i += 1;
            }
        } else {
            // Collect text until next <
            let start = i;
            while i < len && chars[i] != '<' {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            tokens.push(Token::Text(text));
        }
    }

    tokens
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
    /// The start of the first `-->` that begins four or more places after it.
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

    fn lt(&self, at: usize) -> Option<&Lt> {
        let found = self.lts.binary_search_by_key(&at, |lt| lt.at);
        found.ok().map(|index| &self.lts[index])
    }

    /// The index just past the `-->` that closes the comment the `<` at `at`
    /// opens, if one does.
    fn comment_end(&self, chars: &[char], at: usize) -> Option<usize> {
        let opens = chars.get(at + 1..at + 4) == Some(&['!', '-', '-']);
        let end = self.lt(at)?.comment;
        // `end` is `NONE` when nothing closes it: no sum is made then.
        if opens && end != NONE {
            Some(end + 3)
        } else {
            None
        }
    }

    /// The index of the `>` that closes the tag the `<` at `at` opens. A `>`
    /// inside quotes does not.
    fn tag_end(&self, at: usize) -> Option<usize> {
        let end = self.lt(at)?.tag;
        (end != NONE).then_some(end)
    }
}

pub fn format(input: &str, indent: u32, use_tabs: bool) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let indent_str = if use_tabs {
        "\t".repeat(1)
    } else {
        " ".repeat(indent as usize)
    };

    let tokens = tokenize(input);
    let mut result = String::new();
    let mut depth: usize = 0;

    for token in &tokens {
        match token {
            Token::OpenTag(tag) => {
                let inner = &tag[1..tag.len() - 1];
                let name = tag_name(inner);
                if !result.is_empty() {
                    result.push('\n');
                }
                push_indent(&mut result, &indent_str, depth);
                result.push_str(tag);
                if !is_void_element(name) {
                    depth += 1;
                }
            }
            Token::CloseTag(tag) => {
                if depth > 0 {
                    depth -= 1;
                }
                if !result.is_empty() {
                    result.push('\n');
                }
                push_indent(&mut result, &indent_str, depth);
                result.push_str(tag);
            }
            Token::SelfClosing(tag) => {
                if !result.is_empty() {
                    result.push('\n');
                }
                push_indent(&mut result, &indent_str, depth);
                result.push_str(tag);
            }
            Token::Comment(comment) => {
                if !result.is_empty() {
                    result.push('\n');
                }
                push_indent(&mut result, &indent_str, depth);
                result.push_str(comment);
            }
            Token::Text(text) => {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    if !result.is_empty() {
                        result.push('\n');
                    }
                    push_indent(&mut result, &indent_str, depth);
                    result.push_str(trimmed);
                }
            }
        }
    }

    result
}

const WHITESPACE_SENSITIVE_TAGS: &[&str] = &["pre", "script", "style", "code", "textarea"];

/// Whether `needle` (ASCII, lowercase) sits at `pos` in `hay`, ignoring ASCII case.
fn matches_at(hay: &[u8], pos: usize, needle: &str) -> bool {
    hay.len() >= pos + needle.len()
        && hay[pos..pos + needle.len()].eq_ignore_ascii_case(needle.as_bytes())
}

/// First position at or after `from` where `needle` matches, ignoring ASCII case.
/// Only ASCII is folded, so byte offsets in the result are valid offsets into the
/// original text (no copy with different lengths is ever searched).
fn find_ignore_ascii_case(hay: &[u8], from: usize, needle: &str) -> Option<usize> {
    let last = hay.len().checked_sub(needle.len())?;
    (from..=last).find(|&i| matches_at(hay, i, needle))
}

/// The end (just past the `>`) of the first end tag `</name` + ASCII whitespace* + `>` at or
/// after `from`, name matched in any ASCII case.
fn find_end_tag(hay: &[u8], from: usize, name: &str) -> Option<usize> {
    let mut at = from;
    loop {
        let open = find_ignore_ascii_case(hay, at, &format!("</{name}"))?;
        let mut j = open + 2 + name.len();
        while hay.get(j).is_some_and(u8::is_ascii_whitespace) {
            j += 1;
        }
        if hay.get(j) == Some(&b'>') {
            return Some(j + 1);
        }
        at = open + 1;
    }
}

/// A char that is not in `input`, to build placeholders that input text can't collide with.
fn pick_sentinel(input: &str) -> Option<char> {
    ('\u{0}'..='\u{8}')
        .chain('\u{E000}'..='\u{F8FF}')
        .find(|c| !input.contains(*c))
}

/// Index just past the `>` that ends the start tag whose name begins at `from`, or the end
/// of `bytes`. A quoted attribute value (a quote right after `=`) can hold `>` or `<!--`.
fn start_tag_end(bytes: &[u8], from: usize) -> usize {
    let mut quote: Option<u8> = None;
    let mut after_eq = false;
    // Inside an unquoted value: a quote there is a character; whitespace or `>` ends it.
    let mut unquoted = false;
    for (i, &b) in bytes.iter().enumerate().skip(from) {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'>' => return i + 1,
            None if unquoted => unquoted = !b.is_ascii_whitespace(),
            None if after_eq && (b == b'"' || b == b'\'') => {
                quote = Some(b);
                after_eq = false;
            }
            None if after_eq && !b.is_ascii_whitespace() => {
                after_eq = false;
                unquoted = true;
            }
            None => {
                if !b.is_ascii_whitespace() {
                    after_eq = b == b'=';
                }
            }
        }
    }
    bytes.len()
}

/// One left-to-right pass: drop comments and swap each whitespace-sensitive block
/// (`pre`, `script`, `style`, `code`, tag names matched whole, any ASCII case) for a
/// placeholder. The outermost block wins, so a block nested in another stays inside it
/// and nothing has to be put back in a particular order.
fn extract_blocks(input: &str, sentinel: char) -> (String, Vec<&str>) {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut blocks: Vec<&str> = Vec::new();
    // Once a search for a `>` or a closing tag fails, it fails for every later start too.
    let mut no_gt_left = false;
    // The same for a comment's `-->`.
    let mut no_comment_close_left = false;
    let mut no_title_close_left = false;
    let mut no_close_left = [false; WHITESPACE_SENSITIVE_TAGS.len()];
    let mut copied = 0;
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }

        if matches_at(bytes, i, "<!--") {
            if !no_comment_close_left {
                if let Some(end) = find_ignore_ascii_case(bytes, i + 2, "-->") {
                    out.push_str(&input[copied..i]);
                    copied = end + 3;
                    i = copied;
                    continue;
                }
                no_comment_close_left = true;
            }
            i += 1;
            continue;
        }

        let mut taken = false;
        for (k, &tag) in WHITESPACE_SENSITIVE_TAGS.iter().enumerate() {
            let name_end = i + 1 + tag.len();
            if !matches_at(bytes, i + 1, tag)
                || !matches!(
                    bytes.get(name_end),
                    Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
                )
                || no_gt_left
                || no_close_left[k]
            {
                continue;
            }
            let Some(gt) = bytes[name_end..].iter().position(|&b| b == b'>') else {
                no_gt_left = true;
                continue;
            };
            let Some(block_end) = find_end_tag(bytes, name_end + gt + 1, tag) else {
                no_close_left[k] = true;
                continue;
            };
            out.push_str(&input[copied..i]);
            out.push(sentinel);
            out.push_str(&blocks.len().to_string());
            out.push(sentinel);
            blocks.push(&input[i..block_end]);
            copied = block_end;
            i = block_end;
            taken = true;
            break;
        }
        if taken {
            continue;
        }
        // `<title>` holds text only: tags and comment openers in it are characters.
        if matches_at(bytes, i + 1, "title")
            && matches!(
                bytes.get(i + 6),
                Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
            )
            && !no_title_close_left
        {
            let content = start_tag_end(bytes, i + 6);
            match find_end_tag(bytes, content, "title") {
                Some(end) => {
                    i = end;
                    continue;
                }
                None => no_title_close_left = true,
            }
        }
        // Any other start tag: its attribute values are text, not markup.
        i = if bytes.get(i + 1).is_some_and(u8::is_ascii_alphabetic) {
            start_tag_end(bytes, i + 1)
        } else {
            i + 1
        };
    }

    out.push_str(&input[copied..]);
    (out, blocks)
}

/// Put the blocks back where their placeholders are.
fn restore_blocks(text: &str, sentinel: char, blocks: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(sentinel) {
        out.push_str(&rest[..open]);
        let after = &rest[open + sentinel.len_utf8()..];
        let block = after
            .find(sentinel)
            .and_then(|close| Some((close, blocks.get(after[..close].parse::<usize>().ok()?)?)));
        match block {
            Some((close, block)) => {
                out.push_str(block);
                rest = &after[close + sentinel.len_utf8()..];
            }
            None => {
                out.push(sentinel);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn minify(input: &str) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    // Steps 1 and 2: keep whitespace-sensitive blocks aside, remove HTML comments.
    // With no free placeholder char (every candidate is in the input) leave the input as is.
    let Some(sentinel) = pick_sentinel(input) else {
        return input.to_string();
    };
    let (mut result, preserved) = extract_blocks(input, sentinel);

    // Step 3: Collapse all whitespace runs to a single space
    let mut collapsed = String::with_capacity(result.len());
    let mut prev_ws = false;
    for ch in result.chars() {
        if ch.is_whitespace() {
            if !prev_ws {
                collapsed.push(' ');
            }
            prev_ws = true;
        } else {
            collapsed.push(ch);
            prev_ws = false;
        }
    }
    result = collapsed.trim().to_string();

    // Step 4: Remove whitespace between > and <
    let mut cleaned = String::with_capacity(result.len());
    let chars: Vec<char> = result.chars().collect();
    let len = chars.len();
    let mut i = 0;
    while i < len {
        cleaned.push(chars[i]);
        if chars[i] == '>' {
            // Skip whitespace until next <
            let mut j = i + 1;
            while j < len && chars[j].is_whitespace() {
                j += 1;
            }
            if j < len && chars[j] == '<' {
                i = j;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    result = cleaned;

    // Step 5: Collapse multiple spaces between attributes inside tags
    // We need to handle spaces inside tags but outside of quoted attribute values
    let mut tag_cleaned = String::with_capacity(result.len());
    let chars: Vec<char> = result.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut in_tag = false;
    let mut in_quote = false;
    let mut quote_char = '"';

    while i < len {
        let ch = chars[i];

        if !in_tag && ch == '<' && !is_placeholder_at(&chars, i) {
            in_tag = true;
            tag_cleaned.push(ch);
            i += 1;
            continue;
        }

        if in_tag && !in_quote && ch == '>' {
            in_tag = false;
            tag_cleaned.push(ch);
            i += 1;
            continue;
        }

        if in_tag {
            if in_quote {
                tag_cleaned.push(ch);
                if ch == quote_char {
                    in_quote = false;
                }
            } else if ch == '"' || ch == '\'' {
                in_quote = true;
                quote_char = ch;
                tag_cleaned.push(ch);
            } else if ch == ' ' {
                tag_cleaned.push(' ');
                // Skip additional spaces
                while i + 1 < len && chars[i + 1] == ' ' {
                    i += 1;
                }
            } else {
                tag_cleaned.push(ch);
            }
        } else {
            tag_cleaned.push(ch);
        }

        i += 1;
    }
    result = tag_cleaned;

    // Step 6: Restore preserved blocks
    restore_blocks(&result, sentinel, &preserved)
}

fn is_placeholder_at(_chars: &[char], _pos: usize) -> bool {
    // Placeholders start with \x00, regular tags start with <
    // This is just to differentiate, but since placeholders don't start with <, this won't be called for them
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_basic_nesting() {
        let result = format("<div><p>hello</p></div>", 2, false);
        println!("format basic:\n{}", result);
        assert!(result.contains("  <p>"));
    }

    #[test]
    fn test_format_indent_4() {
        let result = format("<div><p>hello</p></div>", 4, false);
        println!("format indent 4:\n{}", result);
        assert!(result.contains("    <p>"));
    }

    #[test]
    fn test_format_tabs() {
        let result = format("<div><p>hello</p></div>", 1, true);
        println!("format tabs:\n{}", result);
        assert!(result.contains("\t<p>"));
    }

    #[test]
    fn test_format_empty() {
        assert_eq!(format("", 2, false), "");
    }

    #[test]
    fn test_format_whitespace_only() {
        assert_eq!(format("   ", 2, false), "");
    }

    #[test]
    fn test_minify_basic() {
        let result = minify("<div>\n  <p>hello</p>\n</div>");
        println!("minify basic: {}", result);
        assert_eq!(result, "<div><p>hello</p></div>");
    }

    #[test]
    fn test_minify_removes_comments() {
        let result = minify("<div><!-- comment --><p>hi</p></div>");
        println!("minify comments: {}", result);
        assert_eq!(result, "<div><p>hi</p></div>");
    }

    #[test]
    fn test_minify_empty() {
        assert_eq!(minify(""), "");
    }

    #[test]
    fn test_minify_preserves_pre() {
        let result = minify("<div>\n  <pre>\n    code here\n  </pre>\n</div>");
        println!("minify pre: {}", result);
        assert!(result.contains("<pre>\n    code here\n  </pre>"));
    }

    #[test]
    fn test_minify_preserves_script() {
        let result = minify("<div>\n  <script>\n    const x = 1;\n  </script>\n</div>");
        println!("minify script: {}", result);
        assert!(result.contains("<script>\n    const x = 1;\n  </script>"));
    }

    #[test]
    fn test_minify_preserves_style() {
        let result = minify("<div>\n  <style>\n    .foo { color: red; }\n  </style>\n</div>");
        println!("minify style: {}", result);
        assert!(result.contains("<style>\n    .foo { color: red; }\n  </style>"));
    }

    #[test]
    fn test_minify_preserves_code() {
        let result = minify("<div>\n  <code>  spaced  text  </code>\n</div>");
        println!("minify code: {}", result);
        assert!(result.contains("<code>  spaced  text  </code>"));
    }

    #[test]
    fn test_minify_self_closing_tags() {
        let result = minify("<div>\n  <br />\n  <img src=\"test.png\" />\n</div>");
        println!("minify self-closing: {}", result);
        assert!(result.contains("<br />"));
        assert!(result.contains("<img src=\"test.png\" />"));
    }

    #[test]
    fn test_minify_collapses_attribute_spaces() {
        let result =
            minify("<div class=\"foo bar\"  data-x=\"hello\">\n  <p>hi</p>\n</div>");
        println!("minify attrs: {}", result);
        assert_eq!(
            result,
            "<div class=\"foo bar\" data-x=\"hello\"><p>hi</p></div>"
        );
    }

    // --- #322: traps, leaked placeholders and offset drift in `minify` ---

    #[test]
    fn minify_script_holding_other_tags_is_kept_whole() {
        // On main this sliced `result[open..end]` with open > end and trapped.
        let input = "<script></pre><pre></script>";
        assert_eq!(minify(input), input);
    }

    #[test]
    fn minify_close_tag_before_open_tag_does_not_trap() {
        let input = "</pre><pre>";
        assert_eq!(minify(input), input);
    }

    #[test]
    fn minify_pre_after_case_mapping_char_is_kept() {
        // `İ` and the Kelvin sign change length when lowercased, which moved
        // the offsets of the tags found in the lowercased copy.
        assert_eq!(minify("İ<pre>  a  </pre>"), "İ<pre>  a  </pre>");
        assert_eq!(
            minify("\u{212A}<pre>  a  </pre>"),
            "\u{212A}<pre>  a  </pre>"
        );
        assert_eq!(
            minify("İİ <div>  x  </div> <code>  a  </code>"),
            "İİ <div> x </div> <code>  a  </code>"
        );
    }

    #[test]
    fn minify_nested_kept_block_stays_whole() {
        let input = "<code><pre> a </pre></code>";
        assert_eq!(minify(input), input);
        let input = "<div>  <pre>  <code>  x  </code>  </pre>  </div>";
        assert_eq!(
            minify(input),
            "<div> <pre>  <code>  x  </code>  </pre> </div>"
        );
        let input = "<script> <style> a </style> </script>";
        assert_eq!(minify(input), input);
    }

    #[test]
    fn minify_literal_placeholder_text_in_input_is_untouched() {
        let input = "a  b \0PRESERVE_0\0 <pre> x </pre>";
        assert_eq!(minify(input), "a b \0PRESERVE_0\0 <pre> x </pre>");
        let input = "\0PRESERVE_0\0<pre> a </pre>";
        assert_eq!(minify(input), input);
    }

    #[test]
    fn minify_does_not_treat_longer_tag_names_as_kept_blocks() {
        assert_eq!(
            minify("<prefix>  a  </prefix><pre>  b  </pre>"),
            "<prefix> a </prefix><pre>  b  </pre>"
        );
        assert_eq!(minify("<codex>  a  </codex>"), "<codex> a </codex>");
    }

    #[test]
    fn minify_kept_block_tags_match_in_any_ascii_case() {
        assert_eq!(
            minify("<div>  <PRE>  a  </Pre>  </div>"),
            "<div> <PRE>  a  </Pre> </div>"
        );
    }

    #[test]
    fn minify_open_tag_without_close_is_plain_text() {
        assert_eq!(minify("<div>  <pre>  a  </div>"), "<div><pre> a </div>");
        assert_eq!(minify("<pre"), "<pre");
    }

    #[test]
    fn minify_comment_holding_a_kept_tag_is_removed() {
        assert_eq!(
            minify("<p>a</p><!-- <pre> --><p>b</p>  <pre> x </pre>"),
            "<p>a</p><p>b</p> <pre> x </pre>"
        );
    }

    #[test]
    fn minify_tag_soup_never_traps_or_leaks_a_placeholder() {
        let pieces = [
            "<pre>",
            "</pre>",
            "<script>",
            "</script>",
            "<style>",
            "</style>",
            "<code>",
            "</code>",
            "<!--",
            "-->",
            " ",
            "a",
            "İ",
            "<",
        ];
        let mut seen = 0usize;
        let mut stack: Vec<usize> = vec![];
        // Every sequence of up to 5 pieces.
        fn walk(pieces: &[&str], stack: &mut Vec<usize>, seen: &mut usize) {
            let input: String = stack.iter().map(|&i| pieces[i]).collect();
            let out = minify(&input);
            assert!(
                !out.contains('\0'),
                "leaked placeholder for {input:?}: {out:?}"
            );
            // Without comments in the input, no text is ever dropped.
            if !input.contains("<!--") {
                assert_eq!(
                    input.matches('a').count(),
                    out.matches('a').count(),
                    "lost text for {input:?}: {out:?}"
                );
            }
            *seen += 1;
            if stack.len() == 5 {
                return;
            }
            for i in 0..pieces.len() {
                stack.push(i);
                walk(pieces, stack, seen);
                stack.pop();
            }
        }
        walk(&pieces, &mut stack, &mut seen);
        assert!(seen > 500_000);
    }

    #[test]
    fn minify_end_tag_with_space_before_gt_closes_the_block() {
        let input = "<textarea>x</textarea ><script>const s = \"</textarea>  x\";</script>";
        assert_eq!(minify(input), input);
        let input = "<pre>  a  </PRE\n><i>  b  </i>";
        assert_eq!(minify(input), "<pre>  a  </PRE\n><i> b </i>");
        // not an end tag: `</pre x>` has an attribute-like tail
        let input = "<pre>  a  </pre x>  b  </pre>";
        assert_eq!(minify(input), input);
    }

    #[test]
    fn minify_title_text_is_not_markup() {
        // a partial tag with an open quote must not hide the `<pre>` after the title
        let input = "<title>What does <a href=\" mean?</title><pre>first\nsecond</pre>";
        assert_eq!(minify(input), input);
        // a comment opener in the title must not eat the title's end tag
        let input = "<title><!--</title><script>const s = \"-->  x\";</script>";
        assert_eq!(minify(input), input);
        // an unclosed title is ordinary markup
        assert_eq!(
            minify("<title>  a  <pre>  b  </pre>"),
            "<title> a <pre>  b  </pre>"
        );
    }

    #[test]
    fn minify_quote_in_unquoted_attribute_value_is_a_character() {
        assert_eq!(
            minify("<p data-x=a=\">  hi  <pre>  x\n y  </pre>"),
            "<p data-x=a=\"> hi <pre>  x\n y  </pre>"
        );
        // (the attribute-space pass after extraction is unaware of this; the block is what matters)
        assert!(
            minify("<p data-x=a\"b y=\"1  2\">  <pre>  x  </pre>").ends_with("<pre>  x  </pre>")
        );
        // a quoted value after `=` and spaces is still quoted
        assert_eq!(
            minify("<p a= \"x>y\">  <pre>  x  </pre>"),
            "<p a= \"x>y\"> <pre>  x  </pre>"
        );
    }

    #[test]
    fn minify_many_unclosed_tags_finishes_quickly() {
        let input = "<pre ".repeat(20_000);
        let start = std::time::Instant::now();
        let _ = minify(&input);
        let input = "<pre>".repeat(20_000);
        let _ = minify(&input);
        assert!(start.elapsed().as_secs() < 5);
    }

    #[test]
    fn minify_comment_opener_in_text_only_elements_and_attributes_is_text() {
        let textarea = "<textarea><!--</textarea><script>const end = \"-->\";</script>";
        assert_eq!(minify(textarea), textarea);
        let attr = "<a title=\"<!--\">x</a><script>var e = \"-->\";</script>";
        assert_eq!(minify(attr), attr);
        let attr = "<a title='<!--'>x</a><b>  y </b><!-- c --><i>z</i>";
        assert_eq!(minify(attr), "<a title='<!--'>x</a><b> y </b><i>z</i>");
        // Whitespace in a textarea is content.
        assert_eq!(
            minify("<div>  <textarea>  a\n  b  </textarea>  </div>"),
            "<div> <textarea>  a\n  b  </textarea> </div>"
        );
    }

    #[test]
    fn minify_many_unclosed_comment_openers_finishes_quickly() {
        let start = std::time::Instant::now();
        let input = "<!--".repeat(50_000);
        assert_eq!(minify(&input), input);
        let input = format!("{}<pre>  a  </pre>", "<!--".repeat(50_000));
        assert!(minify(&input).ends_with("<pre>  a  </pre>"));
        assert!(start.elapsed().as_secs() < 5);
    }
}
