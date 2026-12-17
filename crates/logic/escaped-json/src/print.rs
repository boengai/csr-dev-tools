//! `JSON.stringify(value, null, 2)`: what it writes that `serde_json` does
//! not. A number is `Number::prototype.toString` of the double it reads as
//! (`1.0` is `1`, `1e21` is `1e+21`, `-0` is `0`), and the keys that are array
//! indices come first, in ascending order, as an object keeps its properties.

use logic_aspect_ratio::to_js_string;
use logic_string_escape::{Format, escape};
use serde_json::Value;

/// The value written with two spaces of indent.
pub(super) fn pretty(value: &Value) -> String {
    let mut out = String::new();
    write(value, 0, &mut out);
    out
}

fn write(value: &Value, depth: usize, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Value::Number(number) => out.push_str(&to_js_string(number.as_f64().unwrap_or(f64::NAN))),
        Value::String(text) => quote(text, out),
        Value::Array(items) => block(('[', ']'), items, depth, out, |item, out| {
            write(item, depth + 1, out);
        }),
        Value::Object(map) => {
            let mut entries: Vec<_> = map.iter().collect();
            // Stable: the keys that are not indices stay as they came.
            entries
                .sort_by_cached_key(|(key, _)| array_index(key).map_or((1, 0), |index| (0, index)));
            block(('{', '}'), &entries, depth, out, |(key, item), out| {
                quote(key, out);
                out.push_str(": ");
                write(item, depth + 1, out);
            });
        }
    }
}

/// The items between brackets, one to a line, or the two brackets of none.
fn block<T>(
    (open, close): (char, char),
    items: &[T],
    depth: usize,
    out: &mut String,
    mut each: impl FnMut(&T, &mut String),
) {
    out.push(open);
    for (place, item) in items.iter().enumerate() {
        out.push_str(if place == 0 { "\n" } else { ",\n" });
        out.push_str(&"  ".repeat(depth + 1));
        each(item, out);
    }
    if !items.is_empty() {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
    }
    out.push(close);
}

fn quote(text: &str, out: &mut String) {
    out.push('"');
    out.push_str(&escape(text, Format::Json));
    out.push('"');
}

/// The number a key writes, where it is an array index: no sign, no leading
/// zero, and under 2^32 - 1.
fn array_index(key: &str) -> Option<u32> {
    let index: u32 = key.parse().ok()?;
    (index != u32::MAX && index.to_string() == key).then_some(index)
}
