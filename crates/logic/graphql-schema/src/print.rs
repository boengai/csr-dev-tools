//! A value printed as `graphql-js`'s `print` prints it, which is how `main`
//! shows the default of an argument: `[1, 2]`, `{ a: 1 }`, a block string as a
//! block string, and a list or an object over 80 characters one item to a
//! line.

use apollo_compiler::Node;
use apollo_compiler::ast::Value;

/// What the printer breaks a list or an object over, in UTF-16 units.
const MAX_LINE_LENGTH: usize = 80;

/// A block string is a string `printBlockString` prints: it is the one the
/// source writes with `"""`, which the AST does not keep.
pub(crate) fn value(node: &Node<Value>, source: &str) -> String {
    match &**node {
        Value::Null => "null".to_owned(),
        Value::Enum(name) => name.to_string(),
        Value::Variable(name) => format!("${name}"),
        Value::String(text) if is_block(node, source) => block_string(text),
        Value::String(text) => string(text),
        Value::Float(float) => float.to_string(),
        Value::Int(int) => int.to_string(),
        Value::Boolean(true) => "true".to_owned(),
        Value::Boolean(false) => "false".to_owned(),
        Value::List(items) => {
            let items: Vec<String> = items.iter().map(|item| value(item, source)).collect();
            let line = format!("[{}]", items.join(", "));
            if length(&line) > MAX_LINE_LENGTH {
                format!("[\n{}\n]", indent(&items.join("\n")))
            } else {
                line
            }
        }
        Value::Object(fields) => {
            let fields: Vec<String> = fields
                .iter()
                .map(|(name, item)| format!("{name}: {}", value(item, source)))
                .collect();
            let line = format!("{{ {} }}", fields.join(", "));
            if length(&line) > MAX_LINE_LENGTH {
                format!("{{\n{}\n}}", indent(&fields.join("\n")))
            } else {
                line
            }
        }
    }
}

/// `String.prototype.length`.
fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

fn is_block(node: &Node<Value>, source: &str) -> bool {
    node.location()
        .and_then(|span| source.get(span.offset()..))
        .is_some_and(|rest| rest.starts_with("\"\"\""))
}

/// `indent`: two spaces before the text and each of its lines.
fn indent(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!("  {}", text.replace('\n', "\n  "))
}

/// `printString`: quoted, with `"`, `\` and the control characters escaped.
fn string(text: &str) -> String {
    let mut printed = String::with_capacity(text.len() + 2);
    printed.push('"');
    for character in text.chars() {
        match character {
            '"' => printed.push_str("\\\""),
            '\\' => printed.push_str("\\\\"),
            '\u{8}' => printed.push_str("\\b"),
            '\t' => printed.push_str("\\t"),
            '\n' => printed.push_str("\\n"),
            '\u{c}' => printed.push_str("\\f"),
            '\r' => printed.push_str("\\r"),
            '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}' => printed.push_str(&unicode_escape(character)),
            other => printed.push(other),
        }
    }
    printed.push('"');
    printed
}

/// `\u001F`: a control character as `printString` writes it.
fn unicode_escape(character: char) -> String {
    format!("\\u{:04X}", u32::from(character))
}

/// `printBlockString`, for a value that was read from a block string. Such a
/// value never ends in a lone `"` or in a `\` (the lexer takes `\"""` for an
/// escape), and a text of several lines is always written on several, so what
/// `printBlockString` forces for those is not needed here.
fn block_string(text: &str) -> String {
    let escaped = text.replace("\"\"\"", "\\\"\"\"");
    let single_line = !escaped.contains(['\n', '\r']);
    let multiple_lines = !single_line || length(text) > 70 || escaped.ends_with("\\\"\"\"");
    let skip_leading_newline = single_line && text.starts_with([' ', '\t']);
    let mut printed = String::from("\"\"\"");
    if multiple_lines && !skip_leading_newline {
        printed.push('\n');
    }
    printed.push_str(&escaped);
    if multiple_lines {
        printed.push('\n');
    }
    printed.push_str("\"\"\"");
    printed
}
