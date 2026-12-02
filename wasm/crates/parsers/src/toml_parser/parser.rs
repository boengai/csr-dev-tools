use crate::limits;
use serde_json::{Map, Value};

pub fn toml_to_value(input: &str) -> Result<Value, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".into());
    }

    let mut root = Map::new();
    let mut current_table: Vec<String> = Vec::new();
    let lines = input.lines().enumerate();

    for (line_num, line) in lines {
        let trimmed_line = line.trim();

        // Skip empty lines and comments
        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            continue;
        }

        // Table header [table] or [[array_of_tables]]
        if trimmed_line.starts_with("[[") {
            let end = trimmed_line
                .find("]]")
                .ok_or_else(|| format!("Line {}: unterminated array of tables", line_num + 1))?;
            let key_path = parse_table_key(&trimmed_line[2..end])?;
            current_table = key_path.clone();
            // Ensure array exists and add new table
            let target = navigate_to_parent_mut(&mut root, &key_path[..key_path.len() - 1])?;
            let last_key = key_path.last().unwrap();
            let entry = target
                .entry(last_key.clone())
                .or_insert_with(|| Value::Array(Vec::new()));
            if let Value::Array(arr) = entry {
                arr.push(Value::Object(Map::new()));
            } else {
                return Err(format!(
                    "Line {}: expected array for [[{}]]",
                    line_num + 1,
                    last_key
                ));
            }
            continue;
        }

        if trimmed_line.starts_with('[') {
            let end = trimmed_line
                .find(']')
                .ok_or_else(|| format!("Line {}: unterminated table header", line_num + 1))?;
            let key_path = parse_table_key(&trimmed_line[1..end])?;
            current_table = key_path;
            // Ensure nested tables exist
            ensure_table_path(&mut root, &current_table)?;
            continue;
        }

        // Key-value pair
        let (key_path, value) = parse_key_value(trimmed_line, line_num, current_table.len())?;
        let target = get_current_table_mut(&mut root, &current_table)?;
        set_dotted_key(target, &key_path, value)?;
    }

    Ok(Value::Object(root))
}

fn parse_table_key(key_str: &str) -> Result<Vec<String>, String> {
    let keys = key_str
        .split('.')
        .map(|part| {
            let trimmed = part.trim();
            if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
                // Basic keys decode escapes like basic strings do.
                unescape_basic_string(&trimmed[1..trimmed.len() - 1])
            } else if trimmed.len() >= 2 && trimmed.starts_with('\'') && trimmed.ends_with('\'') {
                // Literal keys are taken as written.
                Ok(trimmed[1..trimmed.len() - 1].to_string())
            } else {
                Ok(trimmed.to_string())
            }
        })
        .collect::<Result<Vec<_>, String>>()?;
    // A dotted key is that many levels of tables.
    limits::check_depth(keys.len())?;
    Ok(keys)
}

fn ensure_table_path(root: &mut Map<String, Value>, path: &[String]) -> Result<(), String> {
    let mut current = root;
    for key in path {
        let entry = current
            .entry(key.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        match entry {
            Value::Object(map) => current = map,
            Value::Array(arr) => {
                // Navigate into last element of array of tables
                if let Some(Value::Object(map)) = arr.last_mut() {
                    current = map;
                } else {
                    return Err(format!("Cannot navigate into array for key '{}'", key));
                }
            }
            _ => return Err(format!("Key '{}' is not a table", key)),
        }
    }
    Ok(())
}

fn navigate_to_parent_mut<'a>(
    root: &'a mut Map<String, Value>,
    path: &[String],
) -> Result<&'a mut Map<String, Value>, String> {
    let mut current = root;
    for key in path {
        let entry = current
            .entry(key.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        match entry {
            Value::Object(map) => current = map,
            _ => return Err(format!("Key '{}' is not a table", key)),
        }
    }
    Ok(current)
}

fn get_current_table_mut<'a>(
    root: &'a mut Map<String, Value>,
    table_path: &[String],
) -> Result<&'a mut Map<String, Value>, String> {
    let mut current = root;
    for key in table_path {
        // Check what kind of value exists (or doesn't) and auto-create if needed
        if !current.contains_key(key) {
            current.insert(key.clone(), Value::Object(Map::new()));
        }
        let entry = current.get_mut(key);
        match entry {
            Some(Value::Object(map)) => current = map,
            Some(Value::Array(arr)) => {
                if let Some(Value::Object(map)) = arr.last_mut() {
                    current = map;
                } else {
                    return Err(format!("Cannot navigate into key '{}'", key));
                }
            }
            _ => {
                return Err(format!("Failed to create table for key '{}'", key));
            }
        }
    }
    Ok(current)
}

fn set_dotted_key(
    target: &mut Map<String, Value>,
    key_path: &[String],
    value: Value,
) -> Result<(), String> {
    if key_path.len() == 1 {
        target.insert(key_path[0].clone(), value);
        return Ok(());
    }

    let entry = target
        .entry(key_path[0].clone())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(map) = entry {
        set_dotted_key(map, &key_path[1..], value)
    } else {
        Err(format!("Key '{}' is not a table", key_path[0]))
    }
}

fn parse_key_value(
    line: &str,
    line_num: usize,
    depth: usize,
) -> Result<(Vec<String>, Value), String> {
    // Find the '=' separator (not inside quotes)
    let eq_pos = find_equals(line)
        .ok_or_else(|| format!("Line {}: expected '=' in key-value pair", line_num + 1))?;

    let key_str = line[..eq_pos].trim();
    let value_str = line[eq_pos + 1..].trim();

    // Strip inline comment from value
    let value_str = strip_value_comment(value_str);

    let key_path = parse_dotted_key(key_str)?;
    // `a.b.c = v` puts `v` two levels deeper than `a = v`.
    let depth = depth + key_path.len().saturating_sub(1);
    limits::check_depth(depth)?;
    let value = parse_toml_value(value_str, line_num, depth)?;

    Ok((key_path, value))
}

fn find_equals(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' | b'\'' => i = skip_string(line, i),
            b'=' => return Some(i),
            _ => i += 1,
        }
    }
    None
}

fn strip_value_comment(value: &str) -> &str {
    // Don't strip # inside strings
    let trimmed = value.trim();
    if trimmed.starts_with('"')
        || trimmed.starts_with('\'')
        || trimmed.starts_with('[')
        || trimmed.starts_with('{')
    {
        return trimmed;
    }
    if let Some(hash_pos) = trimmed.find(" #") {
        trimmed[..hash_pos].trim()
    } else {
        trimmed
    }
}

fn parse_dotted_key(key_str: &str) -> Result<Vec<String>, String> {
    parse_table_key(key_str)
}

fn parse_toml_value(s: &str, _line_num: usize, depth: usize) -> Result<Value, String> {
    limits::check_depth(depth)?;
    let trimmed = s.trim();

    if trimmed.is_empty() {
        return Err("Empty value".into());
    }

    // Triple-quoted strings, when the whole value is on this line.
    if let Some(inner) = trimmed.strip_prefix("\"\"\"") {
        let end = find_triple_end(inner, true).ok_or("Unterminated string")?;
        check_after_string(&inner[end + 3..])?;
        return Ok(Value::String(unescape_basic_string(&inner[..end])?));
    }
    if let Some(inner) = trimmed.strip_prefix("'''") {
        let end = find_triple_end(inner, false).ok_or("Unterminated literal string")?;
        check_after_string(&inner[end + 3..])?;
        return Ok(Value::String(inner[..end].to_string()));
    }

    // String
    if let Some(inner) = trimmed.strip_prefix('"') {
        let (end, closed) = find_basic_string_end(inner);
        if !closed {
            return Err("Unterminated string".into());
        }
        check_after_string(&inner[end + 1..])?;
        return Ok(Value::String(unescape_basic_string(&inner[..end])?));
    }

    if let Some(inner) = trimmed.strip_prefix('\'') {
        if let Some(end) = inner.find('\'') {
            check_after_string(&inner[end + 1..])?;
            return Ok(Value::String(inner[..end].to_string()));
        }
        return Err("Unterminated literal string".into());
    }

    // Boolean
    if trimmed == "true" {
        return Ok(Value::Bool(true));
    }
    if trimmed == "false" {
        return Ok(Value::Bool(false));
    }

    // Array
    if trimmed.starts_with('[') {
        return parse_toml_array(trimmed, depth);
    }

    // Inline table
    if trimmed.starts_with('{') {
        return parse_toml_inline_table(trimmed, depth);
    }

    // Integer (may have underscores)
    let cleaned = trimmed.replace('_', "");
    if let Ok(n) = cleaned.parse::<i64>() {
        return Ok(Value::Number(n.into()));
    }

    // Float
    if let Ok(f) = cleaned.parse::<f64>() {
        if let Some(n) = serde_json::Number::from_f64(f) {
            return Ok(Value::Number(n));
        }
    }

    // Datetime -- store as string
    if trimmed.contains('T') || trimmed.contains(':') {
        return Ok(Value::String(trimmed.to_string()));
    }

    Ok(Value::String(trimmed.to_string()))
}

/// Where a basic string ends: the index of the first `"` that a backslash does
/// not escape, in `inner` (the text after the opening quote).
fn find_basic_string_end(inner: &str) -> (usize, bool) {
    let mut chars = inner.char_indices();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '\\' => {
                chars.next();
            }
            '"' => return (i, true),
            _ => {}
        }
    }
    (inner.len(), false)
}

/// Where a triple-quoted string ends in `inner` (the text after the opening
/// delimiter): the index of the closing delimiter. One or two quotes right
/// before the delimiter belong to the string, so the run of quotes is taken
/// whole and the last three are the delimiter.
fn find_triple_end(inner: &str, basic: bool) -> Option<usize> {
    let quote = if basic { b'"' } else { b'\'' };
    let bytes = inner.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if basic && bytes[i] == b'\\' {
            i += 2;
        } else if bytes[i] == quote {
            let run = bytes[i..].iter().take_while(|&&b| b == quote).count();
            if run >= 3 {
                // at most two extra quotes may be content
                return Some(i + (run - 3).min(2));
            }
            i += run;
        } else {
            i += 1;
        }
    }
    None
}

/// Only whitespace or a comment may follow a string's closing quote; anything
/// else would be dropped without a word.
fn check_after_string(rest: &str) -> Result<(), String> {
    let rest = rest.trim();
    if rest.is_empty() || rest.starts_with('#') {
        Ok(())
    } else {
        Err(format!("Unexpected text after string: {rest:?}"))
    }
}

/// Unknown escapes are kept as written (backslash and character), as they were
/// before, so a Windows path in a basic string is not rejected.
fn unescape_basic_string(raw: &str) -> Result<String, String> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('b') => out.push('\u{8}'),
            Some('f') => out.push('\u{c}'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some(marker @ ('u' | 'U')) => {
                // Exactly 4 (`\u`) or 8 (`\U`) hex digits, no sign, naming a
                // Unicode scalar value.
                let width = if marker == 'u' { 4 } else { 8 };
                let hex: String = chars.clone().take(width).collect();
                let decoded = if hex.len() == width && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32)
                } else {
                    None
                };
                let Some(c) = decoded else {
                    return Err(format!("Invalid \\{marker} escape in string"));
                };
                chars.by_ref().take(width).for_each(drop);
                out.push(c);
            }
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    Ok(out)
}

fn parse_toml_array(s: &str, depth: usize) -> Result<Value, String> {
    if !s.starts_with('[') || !s.ends_with(']') {
        return Err("Invalid array".into());
    }
    let inner = s[1..s.len() - 1].trim();
    if inner.is_empty() {
        return Ok(Value::Array(Vec::new()));
    }

    let mut arr = Vec::new();
    for part in split_top_level(inner, ',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        arr.push(parse_toml_value(trimmed, 0, depth + 1)?);
    }
    Ok(Value::Array(arr))
}

fn parse_toml_inline_table(s: &str, depth: usize) -> Result<Value, String> {
    if !s.starts_with('{') || !s.ends_with('}') {
        return Err("Invalid inline table".into());
    }
    let inner = s[1..s.len() - 1].trim();
    if inner.is_empty() {
        return Ok(Value::Object(Map::new()));
    }

    let mut map = Map::new();
    for part in split_top_level(inner, ',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (key_path, value) = parse_key_value(trimmed, 0, depth + 1)?;
        set_dotted_key(&mut map, &key_path, value)?;
    }
    Ok(Value::Object(map))
}

fn split_top_level(input: &str, delimiter: char) -> Vec<&str> {
    let bytes = input.as_bytes();
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    let mut i = 0;

    // Every byte tested below is ASCII, so each `i` is a char boundary.
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'"' || byte == b'\'' {
            i = skip_string(input, i);
            continue;
        }
        if byte == b'[' || byte == b'{' {
            depth += 1;
        }
        if byte == b']' || byte == b'}' {
            depth -= 1;
        }
        if byte as char == delimiter && depth == 0 {
            parts.push(&input[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    if start < input.len() {
        parts.push(&input[start..]);
    }
    parts
}

/// The index just past the string that opens at `open` (a `"` or `'`), or the
/// end of `input` when it never closes. A tripled quote opens a triple-quoted
/// string, which ends at its own closing delimiter, not at the next quote.
fn skip_string(input: &str, open: usize) -> usize {
    let bytes = input.as_bytes();
    let quote = bytes[open];
    let basic = quote == b'"';
    let after = open + 1;
    if bytes[after..].starts_with(&[quote, quote]) {
        let body = after + 2;
        return find_triple_end(&input[body..], basic).map_or(input.len(), |end| body + end + 3);
    }
    if basic {
        let (end, closed) = find_basic_string_end(&input[after..]);
        if closed {
            after + end + 1
        } else {
            input.len()
        }
    } else {
        input[after..]
            .find('\'')
            .map_or(input.len(), |end| after + end + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_kv() {
        let val = toml_to_value("name = \"John\"\nage = 30").unwrap();
        assert_eq!(val["name"], "John");
        assert_eq!(val["age"], 30);
    }

    #[test]
    fn table() {
        let val = toml_to_value("[server]\nhost = \"localhost\"\nport = 8080").unwrap();
        assert_eq!(val["server"]["host"], "localhost");
        assert_eq!(val["server"]["port"], 8080);
    }

    #[test]
    fn empty_input() {
        assert_eq!(toml_to_value("").unwrap_err(), "Empty input");
    }

    #[test]
    fn boolean_values() {
        let val = toml_to_value("a = true\nb = false").unwrap();
        assert_eq!(val["a"], true);
        assert_eq!(val["b"], false);
    }

    #[test]
    fn inline_array() {
        let val = toml_to_value("tags = [\"a\", \"b\", \"c\"]").unwrap();
        assert_eq!(val["tags"][0], "a");
        assert_eq!(val["tags"][2], "c");
    }

    #[test]
    fn unterminated_table_header() {
        assert!(toml_to_value("[invalid").is_err());
    }
}
