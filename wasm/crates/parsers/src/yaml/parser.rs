use crate::limits;
use serde_json::{Map, Value};

pub fn yaml_to_value(input: &str) -> Result<Value, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".into());
    }

    // `%YAML` and `%TAG` directives belong to the `---` after them, and are not
    // part of the document.
    let source = skip_directives(trimmed);
    // A `%TAG` handle would be written without its declaration, which no
    // reader could resolve.
    if trimmed[..trimmed.len() - source.len()]
        .lines()
        .any(|line| line.starts_with("%TAG"))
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
        if line.starts_with('%') {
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
}

fn preprocess_lines(input: &str) -> Vec<Line<'_>> {
    input
        .lines()
        .filter_map(|line| {
            let stripped = line.trim_end();
            // Remove comment-only lines
            let content_part = strip_inline_comment(stripped);
            if content_part.trim().is_empty() {
                return None;
            }
            let indent = stripped.len() - stripped.trim_start().len();
            Some(Line {
                indent,
                content: content_part,
            })
        })
        .collect()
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

    // Map
    if content.contains(": ") || content.ends_with(':') {
        return parse_map(lines, start, line.indent, depth);
    }

    // Scalar
    Ok((parse_scalar(content), start + 1))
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
        _ => (parse_scalar(value), pos + 1),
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
                map.insert(key.to_string(), val);
                pos = new_pos;
            } else {
                map.insert(key.to_string(), Value::Null);
            }
        } else {
            let (val, new_pos) = parse_inline_value(lines, pos, base_indent, value_trimmed, depth)?;
            map.insert(key.to_string(), val);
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
        } else if after_trimmed.contains(": ") || after_trimmed.ends_with(':') {
            // Inline map in sequence item — collect as nested map
            // Create a temporary line set for the inline key-value + subsequent indented lines
            let (key, value_part) = split_key_value(after_trimmed).unwrap_or((after_trimmed, ""));
            let mut inline_map = Map::new();
            let val_trimmed = value_part.trim();
            if val_trimmed.is_empty() {
                pos += 1;
                if pos < lines.len() && lines[pos].indent > base_indent {
                    let (val, new_pos) = parse_block(lines, pos, lines[pos].indent, depth + 1)?;
                    inline_map.insert(key.to_string(), val);
                    pos = new_pos;
                } else {
                    inline_map.insert(key.to_string(), Value::Null);
                }
            } else {
                let (val, new_pos) =
                    parse_inline_value(lines, pos, item_indent, val_trimmed, depth)?;
                inline_map.insert(key.to_string(), val);
                pos = new_pos;
            }
            // Collect remaining map entries at same indent as the dash content
            while pos < lines.len() && lines[pos].indent >= item_indent {
                let sub_content = lines[pos].content.trim_start();
                if let Some((k, v)) = split_key_value(sub_content) {
                    let v_trimmed = v.trim();
                    if v_trimmed.is_empty() {
                        pos += 1;
                        if pos < lines.len() && takes_nested_value(&lines[pos], item_indent) {
                            let (val, new_pos) =
                                parse_block(lines, pos, lines[pos].indent, depth + 1)?;
                            inline_map.insert(k.to_string(), val);
                            pos = new_pos;
                        } else {
                            inline_map.insert(k.to_string(), Value::Null);
                        }
                    } else {
                        let (val, new_pos) =
                            parse_inline_value(lines, pos, item_indent, v_trimmed, depth)?;
                        inline_map.insert(k.to_string(), val);
                        pos = new_pos;
                    }
                } else {
                    break;
                }
            }
            arr.push(Value::Object(inline_map));
        } else {
            arr.push(parse_scalar(after_trimmed));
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
    let mut pos = start;
    let mut text_lines = Vec::new();

    // Determine the block indent from first non-empty line. A line no deeper
    // than the key is not the scalar's: the scalar is empty, and that line is
    // the next entry's.
    let block_indent = match lines.get(pos) {
        Some(line) if line.indent > parent_indent => line.indent,
        _ => return (String::new(), pos),
    };

    while pos < lines.len() && lines[pos].indent >= block_indent {
        let content = &lines[pos].content[block_indent.min(lines[pos].content.len())..];
        text_lines.push(content);
        pos += 1;
    }

    let result = if folded {
        text_lines.join(" ")
    } else {
        text_lines.join("\n")
    };

    // `-` strips the final line break; clip (the default) and `+` keep one.
    // Blank lines are not kept in `lines`, so `+` has no more to keep.
    if indicator.ends_with('-') {
        (result, pos)
    } else {
        (result + "\n", pos)
    }
}

fn split_key_value(content: &str) -> Option<(&str, &str)> {
    // Handle quoted keys
    if content.starts_with('"') || content.starts_with('\'') {
        let quote = content.as_bytes()[0];
        if let Some(end) = content[1..].find(quote as char) {
            let key = &content[1..end + 1];
            let rest = &content[end + 2..];
            if rest.starts_with(": ") {
                return Some((key, &rest[2..]));
            } else if rest == ":" {
                return Some((key, ""));
            }
        }
        return None;
    }

    // Unquoted key
    if let Some(colon_pos) = content.find(": ") {
        Some((&content[..colon_pos], &content[colon_pos + 2..]))
    } else if content.ends_with(':') && content.len() > 1 {
        Some((&content[..content.len() - 1], ""))
    } else {
        None
    }
}

fn parse_scalar(s: &str) -> Value {
    // Quoted strings
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        let inner = &s[1..s.len() - 1];
        return Value::String(unescape_yaml_string(inner));
    }

    // Null
    if s == "null" || s == "~" || s == "Null" || s == "NULL" {
        return Value::Null;
    }

    // Boolean
    match s {
        "true" | "True" | "TRUE" => return Value::Bool(true),
        "false" | "False" | "FALSE" => return Value::Bool(false),
        _ => {}
    }

    // Integer
    if let Ok(n) = s.parse::<i64>() {
        return Value::Number(n.into());
    }

    // Float
    if let Ok(f) = s.parse::<f64>() {
        if let Some(n) = serde_json::Number::from_f64(f) {
            return Value::Number(n);
        }
    }

    Value::String(s.to_string())
}

fn unescape_yaml_string(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\t", "\t")
        .replace("\\\\", "\\")
        .replace("\\\"", "\"")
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
    let bytes = p.input.as_bytes();
    let quote = bytes[p.pos];
    let start = p.pos;
    p.pos += 1;
    while p.pos < bytes.len() {
        let ch = bytes[p.pos];
        if quote == b'"' && ch == b'\\' {
            p.pos += 2;
            continue;
        }
        if ch == quote {
            // `''` is a quote inside a single-quoted scalar.
            if quote == b'\'' && bytes.get(p.pos + 1) == Some(&b'\'') {
                p.pos += 2;
                continue;
            }
            p.pos += 1;
            return Ok(&p.input[start..p.pos]);
        }
        p.pos += 1;
    }
    Err("Unclosed quote in flow collection".into())
}

fn parse_flow_key(p: &mut FlowParser<'_>) -> Result<String, String> {
    p.skip_whitespace();
    if matches!(p.peek(), Some('"' | '\'')) {
        let raw = scan_quoted(p)?;
        return Ok(match parse_scalar(raw) {
            Value::String(key) => key,
            other => other.to_string(),
        });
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
        Some('"' | '\'') => Ok(parse_scalar(scan_quoted(p)?)),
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
            Ok(parse_scalar(raw))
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
