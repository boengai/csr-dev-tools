use crate::limits;
use serde_json::{Map, Value};

pub fn yaml_to_value(input: &str) -> Result<Value, String> {
    // A bare `\r` ends a line as `\r\n` does; `lines()` splits on `\n` only.
    let normalized;
    let input = if input.contains('\r') {
        normalized = input.replace("\r\n", "\n").replace('\r', "\n");
        normalized.as_str()
    } else {
        input
    };
    if input.trim().is_empty() {
        return Err("Empty input".into());
    }
    // Only the start is trimmed: a final block scalar's trailing spaces and
    // blank lines are its text.
    let trimmed = input.trim_start();

    // `%YAML` and `%TAG` directives belong to the `---` after them, and are not
    // part of the document.
    let source = skip_directives(trimmed);
    // A `%TAG` handle would be written without its declaration, which no
    // reader could resolve.
    if trimmed[..trimmed.len() - source.len()]
        .lines()
        .any(|line| line.split_whitespace().next() == Some("%TAG"))
    {
        return Err("a %TAG directive is not supported".into());
    }
    let lines = preprocess_lines(source);
    if lines.is_empty() {
        return Ok(Value::Null);
    }

    // Check if it starts with flow syntax (after any comment lines and one `---`)
    let document = skip_leading_markers(source, 1);
    // A second `---` ends an empty first document: the value is null, and
    // nothing may follow it, or that would be dropped.
    // This holds for `---\n--- [1]` and `---\n---\na: 1` too.
    // The second marker must start its line: an indented `---` is a scalar.
    let skipped_a_marker = skip_leading_markers(source, 0).len() != document.len();
    let before = &source[..source.len() - document.len()];
    let unindented = before.is_empty() || before.ends_with(['\n', '\r']);
    let line = first_line(document);
    if skipped_a_marker && unindented && line.starts_with("---") && ends_document(line) {
        check_document_tail(line, only_blank_or_comments(&document[line.len()..]))?;
        return Ok(Value::Null);
    }
    let first_char = document.chars().next();
    if first_char == Some('[') || first_char == Some('{') {
        let mut parser = FlowParser::new(document, 0);
        let value = parse_flow_value(&mut parser)?;
        // Only whitespace and comments may follow, up to a document marker:
        // `---` starts the next document and `...` ends this one, and what
        // comes after either is refused, as this reader holds one document.
        // A marker counts only at the start of a line: `[1]--- x` on one line
        // is not a second document, and is reported rather than dropped.
        loop {
            let before = parser.remaining();
            parser.skip_whitespace();
            let rest = parser.remaining();
            let at_line_start = before[..before.len() - rest.len()].contains(['\n', '\r']);
            if rest.is_empty() {
                break;
            }
            if at_line_start && ends_document(first_line(rest)) {
                let marker = first_line(rest);
                check_document_tail(marker, only_blank_or_comments(&rest[marker.len()..]))?;
                break;
            }
            let line_len = first_line(rest).len();
            let line = &rest[..line_len];
            if line.starts_with('#') {
                parser.advance(line_len);
            } else {
                return Err(format!(
                    "Unexpected content after the flow collection: {:?}",
                    line.trim_end()
                ));
            }
        }
        return Ok(value);
    }

    // One document: after a `---` that starts it, and up to the marker that
    // ends it.
    let mut body = &lines[..];
    if body[0].indent == 0
        && body[0].content.starts_with("---")
        && is_document_marker(body[0].content)
    {
        body = &body[1..];
    }
    if let Some(end) = body
        .iter()
        .position(|line| line.indent == 0 && ends_document(line.content))
    {
        check_document_tail(body[end].content, end + 1 == body.len())?;
        body = &body[..end];
    }
    if body.is_empty() {
        return Ok(Value::Null);
    }

    let (value, end) = parse_block(body, 0, 0, 0)?;
    if end < body.len() {
        return Err(if body[0].content.starts_with('%') {
            format!(
                "a directive must be followed by a `---` line: {}",
                snippet(body[0].content)
            )
        } else {
            format!(
                "this reader cannot read {}",
                snippet(body[end].content)
            )
        });
    }
    Ok(value)
}

/// The start of `line`, quoted, for an error message.
fn snippet(line: &str) -> String {
    const LONGEST: usize = 40;
    let line = line.trim();
    if line.chars().count() > LONGEST {
        let head: String = line.chars().take(LONGEST).collect();
        format!("\"{head}...\"")
    } else {
        format!("\"{line}\"")
    }
}

/// Is there nothing but whitespace and comments in `text`?
fn only_blank_or_comments(text: &str) -> bool {
    text.split(['\n', '\r'])
        .all(|line| line.trim().is_empty() || line.trim_start().starts_with('#'))
}

/// `input` without the `%YAML`/`%TAG` directives (and the comments among them)
/// that lead to a `---` line. Directives that no `---` follows are left in, so
/// `%a: 1` is still a key.
fn skip_directives(input: &str) -> &str {
    let mut rest = input;
    let mut directives = false;
    loop {
        let line = first_line(rest);
        let after = &rest[line.len()..];
        let after = after
            .strip_prefix("\r\n")
            .or_else(|| after.strip_prefix(['\n', '\r']))
            .unwrap_or(after);
        if is_directive(line) {
            directives = true;
        } else if directives && line.starts_with("---") && ends_document(line) {
            return rest;
        } else if !(line.trim().is_empty() || line.trim_start().starts_with('#')) {
            return input;
        }
        if after.len() == rest.len() {
            return input;
        }
        rest = after;
    }
}

/// A `%NAME ...` line. `%a: 1` is a key, not a directive.
fn is_directive(line: &str) -> bool {
    line.split_whitespace()
        .next()
        .is_some_and(|name| name.len() > 1 && name.starts_with('%') && !name.ends_with(':'))
}

/// `marker` is a `---` or `...` line that ends the document this reader holds.
/// It may be followed by nothing (a bare `...` ends a document, and a bare `---`
/// starts an empty one). Anything else is a second document, or content after
/// the end of the first, which the reader would drop.
fn check_document_tail(marker: &str, nothing_follows: bool) -> Result<(), String> {
    if nothing_follows && is_document_marker(marker) {
        Ok(())
    } else if marker.starts_with("...") {
        Err("content after the document end marker `...` is not supported".into())
    } else {
        Err(
            "multiple documents are not supported, a second document starts at `---`"
                .into(),
        )
    }
}

/// The error for the line at `pos`, which is indented more than the block it
/// follows: that block has no place for it, and the reader would drop it.
fn over_indented(lines: &[Line<'_>], pos: usize) -> String {
    let line = snippet(lines[pos].content);
    // `a: &x` and `- !!map` carry on in an indented block that the reader would
    // otherwise miss: say what it is.
    match pos
        .checked_sub(1)
        .and_then(|prev| properties_only(lines[prev].content))
    {
        Some(Property::Anchor) => {
            format!("an anchor on a block collection is not supported: {line}")
        }
        Some(Property::Tag) => {
            format!("a tag on a block collection is not supported: {line}")
        }
        None => format!("unexpected indentation: {line}"),
    }
}

enum Property {
    Anchor,
    Tag,
}

/// What a line ends with when its value is an anchor and/or a tag with nothing
/// after them: `&x`, `a: &x`, `- !!map`, `k: &x !!map`.
fn properties_only(line: &str) -> Option<Property> {
    let mut rest = line.trim();
    let mut found = None;
    loop {
        let (head, token) = match rest.rsplit_once([' ', '\t']) {
            Some((head, token)) => (head.trim_end(), token),
            None => ("", rest),
        };
        let property = match token.chars().next() {
            Some('&') => Property::Anchor,
            Some('!') => Property::Tag,
            _ => break,
        };
        // An anchor wins over a tag in the message.
        if !matches!(found, Some(Property::Anchor)) {
            found = Some(property);
        }
        rest = head;
        if rest.is_empty() {
            break;
        }
    }
    (rest.is_empty() || rest.ends_with(':') || rest == "-")
        .then_some(found)
        .flatten()
}

/// A `---` or `...` line, which may carry a comment after a space.
fn is_document_marker(line: &str) -> bool {
    let Some(rest) = line
        .strip_prefix("---")
        .or_else(|| line.strip_prefix("..."))
    else {
        return false;
    };
    let rest = rest.trim();
    rest.is_empty() || (line[3..].starts_with([' ', '\t']) && rest.starts_with('#'))
}

/// The first line, ending at LF, CR or CRLF (YAML accepts all three).
fn first_line(input: &str) -> &str {
    &input[..input.find(['\n', '\r']).unwrap_or(input.len())]
}

/// Does a line after a root flow collection end its document? A `...` marker
/// ends it, and a `---` marker starts the next one, whether or not that
/// document's content shares the line (`--- [2]`).
fn ends_document(line: &str) -> bool {
    is_document_marker(line)
        || line
            .strip_prefix("---")
            .is_some_and(|rest| rest.starts_with([' ', '\t']))
}

/// The text after any leading blank and comment lines and up to `max_markers`
/// `---` lines.
fn skip_leading_markers(input: &str, max_markers: usize) -> &str {
    let mut rest = input;
    let mut markers = 0;
    loop {
        let trimmed = rest.trim_start();
        let line = first_line(trimmed);
        if line.starts_with('#') {
            rest = &trimmed[line.len()..];
        } else if markers < max_markers && line.starts_with("---") && is_document_marker(line) {
            markers += 1;
            rest = &trimmed[line.len()..];
        } else {
            return trimmed;
        }
    }
}

// --- Line-based block parser ---

struct Line<'a> {
    indent: usize,
    content: &'a str,
    /// Does a line break end it? Only the input's last line may lack one, and
    /// a block scalar that ends there has no final line break.
    ends_line: bool,
}

/// The indent of a blank line inside a block scalar: deeper than any other, so
/// the scalar takes it, and never the indent a scalar's text is cut at.
const BLANK: usize = usize::MAX;

fn preprocess_lines(input: &str) -> Vec<Line<'_>> {
    let mut out = Vec::new();
    // Inside a block scalar: the column its text must be deeper than, and the
    // indent of its text once its first line is read. Its lines are its text,
    // as written: a `#` line, a blank line and trailing spaces are kept.
    let mut block: Option<(usize, Option<usize>)> = None;
    for piece in input.split_inclusive('\n') {
        let ends_line = piece.ends_with('\n');
        let line = piece.strip_suffix('\n').unwrap_or(piece);
        let indent = ascii_indent(line);
        if let Some((column, text_indent)) = block {
            // Only spaces and tabs make a line blank; its spaces past the
            // text's indent are text.
            if line.trim_matches([' ', '\t']).is_empty() {
                out.push(Line {
                    indent: BLANK,
                    content: line,
                    ends_line,
                });
                continue;
            }
            let inside = match text_indent {
                Some(text_indent) => indent >= text_indent,
                None => indent > column,
            };
            if inside {
                block = Some((column, Some(text_indent.unwrap_or(indent))));
                out.push(Line {
                    indent,
                    content: line,
                    ends_line,
                });
                continue;
            }
            block = None;
        }
        let stripped = line.trim_end();
        // Remove comment-only lines
        let content_part = strip_inline_comment(stripped);
        if content_part.trim().is_empty() {
            continue;
        }
        let content_part = strip_trailing_comment(strip_header_comment(content_part));
        block = block_scalar_column(content_part, indent).map(|column| (column, None));
        out.push(Line {
            indent,
            content: content_part,
            ends_line,
        });
    }
    out
}

/// The leading spaces and tabs of `line`. Other whitespace is text: counting
/// it would cut a block scalar's lines inside a character.
fn ascii_indent(line: &str) -> usize {
    line.len() - line.trim_start_matches([' ', '\t']).len()
}

/// The column a block scalar's text must be deeper than, if the line at
/// `indent` opens one: `key: |` (the key's column, after any `- `) or `- >-`
/// (the dash's column).
fn block_scalar_column(content: &str, indent: usize) -> Option<usize> {
    let mut rest = content.trim();
    let mut column = indent;
    let mut dash = None;
    while let Some(after) = rest.strip_prefix('-').filter(|after| after.starts_with(' ')) {
        dash = Some(column);
        let next = after.trim_start();
        column += rest.len() - next.len();
        rest = next;
    }
    if is_block_indicator(rest) {
        return dash;
    }
    // The value as `parse_map` and `parse_sequence` read it, so `a: "x: |`
    // opens nothing.
    let (_, value) = split_key_value(rest)?;
    is_block_indicator(value.trim()).then_some(column)
}

/// `content` without a comment after its block scalar header: `a: |- # note`
/// reads as `a: |-`. Any other line is returned as it is. The value is found
/// once, as `parse_map` reads it, so a quoted `a: "x: | #y"` is kept whole.
fn strip_header_comment(content: &str) -> &str {
    let Some(value) = written_value(content) else {
        return content;
    };
    let indicator = if value[1..].starts_with(['-', '+']) { 2 } else { 1 };
    let after = &value[indicator..];
    if after.starts_with([' ', '\t']) && after.trim_start().starts_with('#') {
        &content[..content.len() - after.len()]
    } else {
        content
    }
}

/// The value written on a line, after any `- ` and a `key: `, when it starts
/// like a block scalar header. It is the end of `content`.
fn written_value(content: &str) -> Option<&str> {
    let mut rest = content.trim_start();
    while let Some(after) = rest.strip_prefix('-').filter(|after| after.starts_with(' ')) {
        rest = after.trim_start();
    }
    let value = if rest.starts_with(['|', '>']) {
        rest
    } else {
        split_key_value(rest)?.1.trim_start()
    };
    value.starts_with(['|', '>']).then_some(value)
}

fn is_block_indicator(value: &str) -> bool {
    matches!(value, "|" | "|-" | "|+" | ">" | ">-" | ">+")
}

/// `content` without the comment that ends it: ` #` (a space or tab, then the
/// hash) outside quotes, after a plain, quoted or empty value, a key with no
/// value or a list item. `a#b` and `"# not"` are text. A flow collection with
/// no tag or anchor and a block scalar header are read as they are
/// (`parse_inline_value`, `strip_header_comment`).
fn strip_trailing_comment(content: &str) -> &str {
    match comment_start(content) {
        Some(at) => content[..at].trim_end(),
        None => content,
    }
}

/// Where the comment on `content` starts: the `#`. One pass, from the start of
/// the line to the first comment, so a long line is read once.
fn comment_start(content: &str) -> Option<usize> {
    let mut at = content.len() - content.trim_start().len();
    while let Some(after) = content[at..].strip_prefix("- ") {
        at = content.len() - after.trim_start().len();
    }
    let rest = skip_properties(&content[at..]);
    let has_properties = rest.len() < content.len() - at;
    let at = content.len() - rest.len();
    if rest.starts_with('#') {
        return Some(at);
    }
    if rest.starts_with(['"', '\'']) {
        // A quoted key or scalar. Text after the closing quote that is not a
        // comment or a colon is left as it is.
        let after = &rest[quoted_end(rest)?..];
        let spaced = after.trim_start_matches([' ', '\t']);
        let end = content.len() - after.len();
        return if spaced.starts_with('#') && spaced.len() < after.len() {
            Some(end)
        } else {
            let value = spaced.strip_prefix(':')?.strip_prefix([' ', '\t'])?;
            value_comment_start(content, content.len() - value.len())
        };
    }
    if rest.starts_with(['[', '{']) {
        return has_properties.then(|| flow_comment_start(rest)).flatten().map(|i| at + i);
    }
    // A plain key or scalar: the comment, or the colon that ends a key, comes
    // first.
    let bytes = rest.as_bytes();
    for (i, byte) in bytes.iter().enumerate() {
        match byte {
            b'#' if i > 0 && matches!(bytes[i - 1], b' ' | b'\t') => return Some(at + i),
            b':' if matches!(bytes.get(i + 1), Some(b' ' | b'\t')) => {
                return value_comment_start(content, at + i + 2);
            }
            _ => {}
        }
    }
    None
}

/// `text` past the tags and anchors it starts with, and the blanks after them:
/// a quoted scalar may follow (`!!str "x # y"`).
fn skip_properties(text: &str) -> &str {
    let mut rest = text;
    while rest.starts_with(['!', '&']) {
        let Some(end) = rest.find([' ', '\t']) else {
            return rest;
        };
        rest = rest[end..].trim_start_matches([' ', '\t']);
    }
    rest
}

/// Where the comment starts in the value that begins at `start`, if it has one.
fn value_comment_start(content: &str, start: usize) -> Option<usize> {
    let written = content[start..].trim_start_matches([' ', '\t']);
    let value = skip_properties(written);
    let at = content.len() - value.len();
    match value.chars().next()? {
        // Whitespace came before it, as the colon is followed by a space.
        '#' => Some(at),
        '"' | '\'' => {
            let after = &value[quoted_end(value)?..];
            let spaced = after.trim_start_matches([' ', '\t']);
            (spaced.starts_with('#') && spaced.len() < after.len())
                .then(|| content.len() - after.len())
        }
        // `parse_inline_value` reads the comment, unless a tag or an anchor
        // makes the whole value text.
        '[' | '{' if value.len() == written.len() => None,
        '[' | '{' => flow_comment_start(value).map(|i| at + i),
        _ => plain_comment_start(value).map(|i| at + i),
    }
}

/// The `#` of the first comment in `value`, which starts with a flow
/// collection: one in a quoted entry is text. A quote counts only where an
/// entry, a key or a value starts: in `[it's, say "]` it is text.
fn flow_comment_start(value: &str) -> Option<usize> {
    let bytes = value.as_bytes();
    let blank = |at: usize| matches!(bytes.get(at), Some(b' ' | b'\t'));
    let mut at_start = true;
    // Just past the last quoted entry: a colon there needs no blank after it.
    let mut closed = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'#' if i > 0 && blank(i - 1) => return Some(i),
            b'"' | b'\'' if at_start => {
                i += quoted_end(&value[i..])?;
                closed = i;
                at_start = false;
                continue;
            }
            // A tag or an anchor: the entry starts after it.
            b'!' | b'&' if at_start => {
                i += value[i..].find([' ', '\t', ',', ']', '}']).unwrap_or(1);
                continue;
            }
            b' ' | b'\t' => {}
            b'[' | b'{' | b',' => at_start = true,
            b':' => at_start = i == closed || blank(i + 1),
            _ => at_start = false,
        }
        i += 1;
    }
    None
}

/// The `#` of the first ` #` or tab-hash in the plain scalar `value`.
fn plain_comment_start(value: &str) -> Option<usize> {
    let bytes = value.as_bytes();
    (1..bytes.len()).find(|&i| bytes[i] == b'#' && matches!(bytes[i - 1], b' ' | b'\t'))
}

fn strip_inline_comment(line: &str) -> &str {
    // Simple: find # not inside quotes
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') {
        return "";
    }
    // For simplicity, don't strip mid-line comments inside quoted strings
    // A more robust approach would track quote state
    line
}

fn parse_block(
    lines: &[Line<'_>],
    start: usize,
    _min_indent: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    limits::check_depth(depth)?;
    if start >= lines.len() {
        return Ok((Value::Null, start));
    }

    let line = &lines[start];
    let content = line.content.trim_start();

    // Sequence item
    if content.starts_with("- ") || content == "-" {
        return parse_sequence(lines, start, line.indent, depth);
    }

    // Map: a key read as `parse_map` reads it, so `"a: b"` is a scalar.
    if split_key_value(content).is_some() {
        return parse_map(lines, start, line.indent, depth);
    }

    // Scalar
    Ok((parse_scalar(content)?, start + 1))
}

/// The value written on the line at `pos` after a key at `key_indent`: a block
/// scalar (`|`, `>`, which takes the deeper lines after it), a flow collection
/// or a plain scalar. Returns it and the line after it.
fn parse_inline_value(
    lines: &[Line<'_>],
    pos: usize,
    key_indent: usize,
    value: &str,
    depth: usize,
) -> Result<(Value, usize), String> {
    Ok(match value {
        "|" | "|+" | "|-" => {
            let (text, next) = collect_block_scalar(lines, pos + 1, key_indent, false, value);
            (Value::String(text), next)
        }
        ">" | ">+" | ">-" => {
            let (text, next) = collect_block_scalar(lines, pos + 1, key_indent, true, value);
            (Value::String(text), next)
        }
        _ if value.starts_with('[') || value.starts_with('{') => {
            let mut parser = FlowParser::new(value, depth + 1);
            let collection = if value.starts_with('[') {
                parse_flow_sequence(&mut parser)?
            } else {
                parse_flow_map(&mut parser)?
            };
            let before_rest = parser.remaining().len();
            parser.skip_whitespace();
            let rest = parser.remaining();
            // A comment may follow, after a space.
            let comment = rest.starts_with('#') && rest.len() < before_rest;
            if !rest.is_empty() && !comment {
                return Err(format!(
                    "unexpected text after a flow collection: {}",
                    snippet(rest)
                ));
            }
            (collection, pos + 1)
        }
        _ => (parse_scalar(value)?, pos + 1),
    })
}

fn parse_map(
    lines: &[Line<'_>],
    start: usize,
    base_indent: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    let mut map = Map::new();
    let mut pos = start;

    while pos < lines.len() && lines[pos].indent >= base_indent {
        if lines[pos].indent > base_indent {
            // A nested value is read by the call that takes it, so a deeper line
            // here is one nothing took.
            return Err(over_indented(lines, pos));
        }

        let content = lines[pos].content.trim_start();

        // Must be a key-value line at this indent
        let (key, value_part) = match split_key_value(content) {
            Some(kv) => kv,
            None => break,
        };

        let value_trimmed = value_part.trim();

        if value_trimmed.is_empty() {
            // Value is a nested block on the next line(s)
            pos += 1;
            if pos < lines.len() && takes_nested_value(&lines[pos], base_indent) {
                let (val, new_pos) = parse_block(lines, pos, lines[pos].indent, depth + 1)?;
                map.insert(key_text(key)?, val);
                pos = new_pos;
            } else {
                map.insert(key_text(key)?, Value::Null);
            }
        } else {
            let (val, new_pos) = parse_inline_value(lines, pos, base_indent, value_trimmed, depth)?;
            map.insert(key_text(key)?, val);
            pos = new_pos;
        }
    }

    Ok((Value::Object(map), pos))
}

/// Is `line` the start of the nested value of a `key:` at `key_indent`? A
/// deeper line is, and so is a sequence item at the key's own indent
/// (`key:` then `- item`), which YAML allows for a map's value.
fn takes_nested_value(line: &Line<'_>, key_indent: usize) -> bool {
    let content = line.content.trim_start();
    line.indent > key_indent
        || (line.indent == key_indent && (content.starts_with("- ") || content == "-"))
}

fn parse_sequence(
    lines: &[Line<'_>],
    start: usize,
    base_indent: usize,
    depth: usize,
) -> Result<(Value, usize), String> {
    let mut arr = Vec::new();
    let mut pos = start;

    while pos < lines.len() && lines[pos].indent >= base_indent {
        if lines[pos].indent > base_indent {
            return Err(over_indented(lines, pos));
        }

        let content = lines[pos].content.trim_start();
        if !content.starts_with("- ") && content != "-" {
            break;
        }

        let after_dash = if content == "-" { "" } else { &content[2..] };
        // A map in this item starts where its first key does, which may be more
        // than one space after the dash.
        let item_indent = base_indent + content.len() - after_dash.trim_start().len();
        let after_trimmed = after_dash.trim();

        if after_trimmed.is_empty() {
            // Nested block under this sequence item
            pos += 1;
            if pos < lines.len() && lines[pos].indent > base_indent {
                let (val, new_pos) = parse_block(lines, pos, lines[pos].indent, depth + 1)?;
                arr.push(val);
                pos = new_pos;
            } else {
                arr.push(Value::Null);
            }
        } else if after_trimmed.starts_with('[')
            || after_trimmed.starts_with('{')
            || is_block_indicator(after_trimmed)
        {
            // `- [1]`, `- {a: 1}`, `- |`: the item's value is written after the
            // dash, and a block scalar's text is deeper than the dash.
            let (val, new_pos) = parse_inline_value(lines, pos, base_indent, after_trimmed, depth)?;
            arr.push(val);
            pos = new_pos;
        } else if let Some((key, value_part)) = split_key_value(after_trimmed) {
            // Inline map in sequence item — collect as nested map. A quoted
            // `- "a: b"` is a scalar, not a key.
            let mut inline_map = Map::new();
            let val_trimmed = value_part.trim();
            if val_trimmed.is_empty() {
                pos += 1;
                // A key at the item's map indent is a sibling, not this key's value.
                if pos < lines.len() && takes_nested_value(&lines[pos], item_indent) {
                    let (val, new_pos) = parse_block(lines, pos, lines[pos].indent, depth + 1)?;
                    inline_map.insert(key_text(key)?, val);
                    pos = new_pos;
                } else {
                    inline_map.insert(key_text(key)?, Value::Null);
                }
            } else {
                let (val, new_pos) =
                    parse_inline_value(lines, pos, item_indent, val_trimmed, depth)?;
                inline_map.insert(key_text(key)?, val);
                pos = new_pos;
            }
            // Collect remaining map entries at same indent as the dash content
            while pos < lines.len() && lines[pos].indent >= item_indent {
                if lines[pos].indent > item_indent {
                    // Nothing took this deeper line (`- a: &x` then `b: 1`).
                    return Err(over_indented(lines, pos));
                }
                let sub_content = lines[pos].content.trim_start();
                if let Some((k, v)) = split_key_value(sub_content) {
                    let v_trimmed = v.trim();
                    if v_trimmed.is_empty() {
                        pos += 1;
                        if pos < lines.len() && takes_nested_value(&lines[pos], item_indent) {
                            let (val, new_pos) =
                                parse_block(lines, pos, lines[pos].indent, depth + 1)?;
                            inline_map.insert(key_text(k)?, val);
                            pos = new_pos;
                        } else {
                            inline_map.insert(key_text(k)?, Value::Null);
                        }
                    } else {
                        let (val, new_pos) =
                            parse_inline_value(lines, pos, item_indent, v_trimmed, depth)?;
                        inline_map.insert(key_text(k)?, val);
                        pos = new_pos;
                    }
                } else {
                    break;
                }
            }
            arr.push(Value::Object(inline_map));
        } else {
            arr.push(parse_scalar(after_trimmed)?);
            pos += 1;
        }
    }

    Ok((Value::Array(arr), pos))
}

fn collect_block_scalar(
    lines: &[Line<'_>],
    start: usize,
    parent_indent: usize,
    folded: bool,
    indicator: &str,
) -> (String, usize) {
    // The text is cut at the indent of its first line that is not blank. A
    // line no deeper than the key is not the scalar's: the scalar is empty,
    // and that line is the next entry's.
    let first = lines[start.min(lines.len())..]
        .iter()
        .position(|line| line.indent != BLANK)
        .map(|offset| start + offset);
    let block_indent = match first.map(|at| lines[at].indent) {
        Some(indent) if indent > parent_indent => indent,
        _ => {
            // No text: `+` keeps the blank lines, the others drop them.
            let end = first.unwrap_or(lines.len());
            let kept = if indicator.ends_with('+') {
                let blank = &lines[start.min(end)..end];
                "\n".repeat(blank.iter().filter(|line| line.ends_line).count())
            } else {
                String::new()
            };
            return (kept, end);
        }
    };

    let mut pos = start;
    // Each line's text and whether a line break ends it.
    let mut text_lines = Vec::new();
    while pos < lines.len() && lines[pos].indent >= block_indent {
        let line = &lines[pos];
        let text = if line.indent == BLANK {
            line.content.get(block_indent..).unwrap_or("")
        } else {
            &line.content[block_indent..]
        };
        text_lines.push((text, line.ends_line));
        pos += 1;
    }

    // Trailing blank lines belong to the chomping, not to the text.
    let kept = text_lines
        .iter()
        .rposition(|(text, _)| !text.is_empty())
        .map_or(0, |last| last + 1);
    let trailing_breaks = text_lines[kept..].iter().filter(|(_, ends)| *ends).count();
    let final_break = kept > 0 && text_lines[kept - 1].1;
    let text_lines: Vec<&str> = text_lines[..kept].iter().map(|(text, _)| *text).collect();

    let mut result = String::new();
    if folded {
        // A line break between two lines of text folds to a space, and one
        // followed by blank lines is dropped for them. A line indented more
        // than the text keeps the breaks around it.
        let mut previous_more: Option<bool> = None;
        let mut blanks = 0;
        for line in &text_lines {
            if line.is_empty() {
                blanks += 1;
                continue;
            }
            let more = line.starts_with([' ', '\t']);
            if let Some(previous_more) = previous_more {
                let folds = !previous_more && !more;
                if blanks == 0 {
                    result.push(if folds { ' ' } else { '\n' });
                } else if !folds {
                    result.push('\n');
                }
            }
            result.push_str(&"\n".repeat(blanks));
            result.push_str(line);
            previous_more = Some(more);
            blanks = 0;
        }
    } else {
        result = text_lines.join("\n");
    }

    // `-` strips the final line break, clip (the default) keeps one, and `+`
    // keeps it and the blank lines after it. Text that ends the input with no
    // line break has none to keep.
    if !final_break || indicator.ends_with('-') {
        return (result, pos);
    }
    result.push('\n');
    if indicator.ends_with('+') {
        result.push_str(&"\n".repeat(trailing_breaks));
    }
    (result, pos)
}

fn split_key_value(content: &str) -> Option<(&str, &str)> {
    // Handle quoted keys: the key is returned with its quotes, for `key_text`,
    // and with any tag or anchor before them.
    let scalar = skip_properties(content);
    if scalar.starts_with(['"', '\'']) {
        let end = content.len() - scalar.len() + quoted_end(scalar)?;
        let key = &content[..end];
        // Spaces may stand between a key and its colon: `"a" : 1`.
        let rest = content[end..].trim_start_matches([' ', '\t']);
        let value = rest.strip_prefix(':')?;
        return (value.is_empty() || value.starts_with([' ', '\t'])).then_some((key, value));
    }

    // Unquote key. Spaces may stand between it and its colon (`a : 1`); `a :b`
    // has no colon that ends a key.
    let colon = content
        .as_bytes()
        .windows(2)
        .position(|pair| matches!(pair, b": " | b":\t"));
    let (key, value) = if let Some(colon_pos) = colon {
        (&content[..colon_pos], &content[colon_pos + 2..])
    } else if content.ends_with(':') && content.len() > 1 {
        (&content[..content.len() - 1], "")
    } else {
        return None;
    };
    Some((key.trim_end_matches([' ', '\t']), value))
}

fn parse_scalar(s: &str) -> Result<Value, String> {
    // Quoted strings
    if s.len() >= 2 && quoted_end(s) == Some(s.len()) {
        return Ok(Value::String(unquote(s)?));
    }

    // Null
    if s == "null" || s == "~" || s == "Null" || s == "NULL" {
        return Ok(Value::Null);
    }

    // Boolean
    match s {
        "true" | "True" | "TRUE" => return Ok(Value::Bool(true)),
        "false" | "False" | "FALSE" => return Ok(Value::Bool(false)),
        _ => {}
    }

    // Integer
    if let Ok(n) = s.parse::<i64>() {
        return Ok(Value::Number(n.into()));
    }

    // Float
    if let Ok(f) = s.parse::<f64>() {
        if let Some(n) = serde_json::Number::from_f64(f) {
            return Ok(Value::Number(n));
        }
    }

    Ok(Value::String(s.to_string()))
}

/// The end (just past the closing quote) of the quoted scalar `s` starts with.
/// In double quotes a backslash escapes the next character; in single quotes
/// `''` is a quote.
fn quoted_end(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let quote = *bytes.first()?;
    if !matches!(quote, b'"' | b'\'') {
        return None;
    }
    let mut at = 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' if quote == b'"' => at += 2,
            c if c == quote => {
                if quote == b'\'' && bytes.get(at + 1) == Some(&b'\'') {
                    at += 2;
                } else {
                    return Some(at + 1);
                }
            }
            _ => at += 1,
        }
    }
    None
}

/// The text of the quoted scalar `s` (quotes included). A single-quoted one
/// keeps its backslashes; a double-quoted one is decoded in one pass with the
/// YAML 1.2 escape set, so one escape cannot make another. An escape it does
/// not know, a bad `\x` / `\u` / `\U` or a lone surrogate is an error, not text
/// passed through.
fn unquote(s: &str) -> Result<String, String> {
    let inner = &s[1..s.len() - 1];
    if s.starts_with('\'') {
        return Ok(inner.replace("''", "'"));
    }
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let escape = chars.next().ok_or("a double-quoted scalar ends in a lone backslash")?;
        if escape == '\n' {
            // An escaped line break joins the lines, without the next line's
            // indent. A blank line after it is a line break of the text.
            loop {
                chars = chars.as_str().trim_start_matches([' ', '\t']).chars();
                let Some(rest) = chars.as_str().strip_prefix('\n') else { break };
                out.push('\n');
                chars = rest.chars();
            }
            continue;
        }
        out.push(match escape {
            '0' => '\0',
            'a' => '\u{7}',
            'b' => '\u{8}',
            't' | '\t' => '\t',
            'n' => '\n',
            'v' => '\u{b}',
            'f' => '\u{c}',
            'r' => '\r',
            'e' => '\u{1b}',
            ' ' | '"' | '/' | '\\' => escape,
            'N' => '\u{85}',
            '_' => '\u{a0}',
            'L' => '\u{2028}',
            'P' => '\u{2029}',
            'x' => char_from(hex_escape(&mut chars, 'x', 2)?)?,
            'u' => {
                let unit = hex_escape(&mut chars, 'u', 4)?;
                match unit {
                    // A JSON-style pair: `\ud83d\ude00` is one character.
                    0xD800..=0xDBFF => {
                        if chars.next() != Some('\\') || chars.next() != Some('u') {
                            return Err(lone_surrogate(unit));
                        }
                        let low = hex_escape(&mut chars, 'u', 4)?;
                        if !(0xDC00..=0xDFFF).contains(&low) {
                            return Err(lone_surrogate(unit));
                        }
                        char_from(0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00))?
                    }
                    0xDC00..=0xDFFF => return Err(lone_surrogate(unit)),
                    _ => char_from(unit)?,
                }
            }
            'U' => char_from(hex_escape(&mut chars, 'U', 8)?)?,
            other => {
                return Err(format!(
                    "unknown escape `\\{other}` in a double-quoted scalar"
                ))
            }
        });
    }
    Ok(out)
}

/// The `count` hex digits after `\x`, `\u` or `\U`, as a number.
fn hex_escape(chars: &mut std::str::Chars<'_>, escape: char, count: usize) -> Result<u32, String> {
    let mut value = 0;
    for _ in 0..count {
        let digit = chars.next().and_then(|c| c.to_digit(16)).ok_or_else(|| {
            format!("`\\{escape}` in a double-quoted scalar needs {count} hex digits")
        })?;
        value = value * 16 + digit;
    }
    Ok(value)
}

fn char_from(code: u32) -> Result<char, String> {
    char::from_u32(code).ok_or_else(|| {
        format!("escape `{code:#X}` in a double-quoted scalar is not a character")
    })
}

fn lone_surrogate(unit: u32) -> String {
    format!("escape `\\u{unit:04X}` in a double-quoted scalar is half of a surrogate pair")
}

/// A block map key as text: a quoted one is decoded, a plain one is as written.
fn key_text(key: &str) -> Result<String, String> {
    if (key.starts_with('"') || key.starts_with('\'')) && quoted_end(key) == Some(key.len()) {
        unquote(key)
    } else {
        Ok(key.to_string())
    }
}

// --- Flow parser (inline [a, b] and {a: 1}) ---

struct FlowParser<'a> {
    input: &'a str,
    pos: usize,
    depth: usize,
}

impl<'a> FlowParser<'a> {
    /// `depth` is how many levels of nesting enclose `input` already, so a flow
    /// collection inside block mappings counts those too.
    fn new(input: &'a str, depth: usize) -> Self {
        Self {
            input,
            pos: 0,
            depth,
        }
    }

    fn remaining(&self) -> &'a str {
        &self.input[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    fn advance(&mut self, n: usize) {
        self.pos += n;
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.input.len() && self.input.as_bytes()[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
}

fn parse_flow_sequence(p: &mut FlowParser<'_>) -> Result<Value, String> {
    p.depth += 1;
    let result = parse_flow_sequence_body(p);
    p.depth -= 1;
    result
}

fn parse_flow_sequence_body(p: &mut FlowParser<'_>) -> Result<Value, String> {
    limits::check_depth(p.depth)?;
    if p.peek() != Some('[') {
        return Err("Expected '['".into());
    }
    p.advance(1);
    p.skip_whitespace();

    let mut arr = Vec::new();

    if p.peek() == Some(']') {
        p.advance(1);
        return Ok(Value::Array(arr));
    }

    loop {
        p.skip_whitespace();
        let val = parse_flow_value(p)?;
        arr.push(val);
        p.skip_whitespace();
        match p.peek() {
            Some(',') => {
                p.advance(1);
                p.skip_whitespace();
                if p.peek() == Some(']') {
                    p.advance(1);
                    break;
                }
            }
            Some(']') => {
                p.advance(1);
                break;
            }
            _ => return Err("Expected ',' or ']' in flow sequence".into()),
        }
    }

    Ok(Value::Array(arr))
}

fn parse_flow_map(p: &mut FlowParser<'_>) -> Result<Value, String> {
    p.depth += 1;
    let result = parse_flow_map_body(p);
    p.depth -= 1;
    result
}

fn parse_flow_map_body(p: &mut FlowParser<'_>) -> Result<Value, String> {
    limits::check_depth(p.depth)?;
    if p.peek() != Some('{') {
        return Err("Expected '{'".into());
    }
    p.advance(1);
    p.skip_whitespace();

    let mut map = Map::new();

    if p.peek() == Some('}') {
        p.advance(1);
        return Ok(Value::Object(map));
    }

    loop {
        p.skip_whitespace();
        let key = parse_flow_key(p)?;
        p.skip_whitespace();
        if p.peek() != Some(':') {
            return Err("Expected ':' in flow map".into());
        }
        p.advance(1);
        p.skip_whitespace();
        let val = parse_flow_value(p)?;
        map.insert(key, val);
        p.skip_whitespace();
        match p.peek() {
            Some(',') => {
                p.advance(1);
                p.skip_whitespace();
                if p.peek() == Some('}') {
                    p.advance(1);
                    break;
                }
            }
            Some('}') => {
                p.advance(1);
                break;
            }
            _ => return Err("Expected ',' or '}' in flow map".into()),
        }
    }

    Ok(Value::Object(map))
}

/// The quoted scalar at the parser's position, quotes included, so a comma or
/// bracket inside it is not read as the collection's.
fn scan_quoted<'a>(p: &mut FlowParser<'a>) -> Result<&'a str, String> {
    let rest = p.remaining();
    let end = quoted_end(rest).ok_or("Unclosed quote in flow collection")?;
    p.pos += end;
    Ok(&rest[..end])
}

fn parse_flow_key(p: &mut FlowParser<'_>) -> Result<String, String> {
    p.skip_whitespace();
    if matches!(p.peek(), Some('"' | '\'')) {
        return unquote(scan_quoted(p)?);
    }
    let start = p.pos;
    while p.pos < p.input.len() {
        let ch = p.input.as_bytes()[p.pos];
        if ch == b':' || ch == b',' || ch == b'}' || ch == b']' {
            break;
        }
        p.pos += 1;
    }
    let key = p.input[start..p.pos].trim();
    if key.is_empty() {
        return Err("Empty key in flow map".into());
    }
    Ok(key.to_string())
}

fn parse_flow_value(p: &mut FlowParser<'_>) -> Result<Value, String> {
    p.skip_whitespace();
    match p.peek() {
        Some('[') => parse_flow_sequence(p),
        Some('{') => parse_flow_map(p),
        Some('"' | '\'') => parse_scalar(scan_quoted(p)?),
        _ => {
            let start = p.pos;
            while p.pos < p.input.len() {
                let ch = p.input.as_bytes()[p.pos];
                if ch == b',' || ch == b']' || ch == b'}' {
                    break;
                }
                p.pos += 1;
            }
            let raw = p.input[start..p.pos].trim();
            parse_scalar(raw)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_map() {
        let val = yaml_to_value("name: John\nage: 30").unwrap();
        assert_eq!(val["name"], "John");
        assert_eq!(val["age"], 30);
    }

    #[test]
    fn nested_map() {
        let val = yaml_to_value("a:\n  b:\n    c: 1").unwrap();
        assert_eq!(val["a"]["b"]["c"], 1);
    }

    #[test]
    fn sequence() {
        let val = yaml_to_value("items:\n  - 1\n  - 2\n  - 3").unwrap();
        assert_eq!(val["items"][0], 1);
        assert_eq!(val["items"][2], 3);
    }

    #[test]
    fn block_literal() {
        let val = yaml_to_value("text: |\n  line one\n  line two").unwrap();
        let text = val["text"].as_str().unwrap();
        assert!(text.contains("line one"));
        assert!(text.contains("line two"));
    }

    #[test]
    fn flow_sequence() {
        let val = yaml_to_value("items: [1, 2, 3]").unwrap();
        assert_eq!(val["items"][0], 1);
    }

    #[test]
    fn empty_input() {
        assert!(yaml_to_value("").is_err());
    }

    #[test]
    fn boolean_and_null() {
        let val = yaml_to_value("a: true\nb: false\nc: null").unwrap();
        assert_eq!(val["a"], true);
        assert_eq!(val["b"], false);
        assert!(val["c"].is_null());
    }

    #[test]
    fn unicode() {
        let val = yaml_to_value("emoji: 🎉\ncjk: 日本語").unwrap();
        assert_eq!(val["emoji"], "🎉");
        assert_eq!(val["cjk"], "日本語");
    }

    #[test]
    fn invalid_flow_sequence() {
        assert!(yaml_to_value("key: [unclosed").is_err());
    }
}
