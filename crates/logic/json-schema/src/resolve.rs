//! Where a `$ref` goes in the schema it is in.

use std::collections::BTreeMap;

use serde_json::Value;

/// The subschemas that have a name of their own: by the `$id` (or `id`) of one
/// inside the schema, and `#name` by an `$anchor`. The engine resolves a `$ref`
/// to either, so a count that did not follow them would not know what a
/// request costs.
pub(crate) fn names(schema: &Value) -> BTreeMap<String, &Value> {
    let mut found = BTreeMap::new();
    let mut pending = vec![(schema, true)];
    while let Some((value, is_root)) = pending.pop() {
        match value {
            Value::Array(items) => pending.extend(items.iter().map(|item| (item, false))),
            Value::Object(members) => {
                if !is_root {
                    for key in ["$id", "id"] {
                        if let Some(Value::String(id)) = members.get(key) {
                            found
                                .entry(id.trim_end_matches('#').to_owned())
                                .or_insert(value);
                        }
                    }
                }
                for key in ["$anchor", "$dynamicAnchor"] {
                    if let Some(Value::String(name)) = members.get(key) {
                        found.entry(format!("#{name}")).or_insert(value);
                    }
                }
                pending.extend(members.values().map(|item| (item, false)));
            }
            _ => {}
        }
    }
    found
}

/// Whether `id` is `base`, or ends with it after a `/` (a relative reference).
pub(crate) fn names_it(id: &str, base: &str) -> bool {
    id == base
        || id
            .strip_suffix(base)
            .is_some_and(|before| before.ends_with('/'))
}

/// A reference to one of the meta-schemas the build bundles.
pub(crate) fn is_meta_schema(reference: &str) -> bool {
    ["http://json-schema.org/", "https://json-schema.org/"]
        .iter()
        .any(|prefix| reference.starts_with(prefix))
}

/// `%2F` and the like read back to the characters they stand for, as the
/// engine reads a pointer in a reference.
pub(crate) fn percent_decoded(text: &str) -> String {
    let mut parts = text.split('%');
    let mut out: Vec<u8> = parts.next().unwrap_or_default().bytes().collect();
    for part in parts {
        if let Some((byte, rest)) = hex_pair(part) {
            out.push(byte);
            out.extend(rest.bytes());
        } else {
            out.push(b'%');
            out.extend(part.bytes());
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The byte two hex digits spell at the start of `text`, and what follows them.
fn hex_pair(text: &str) -> Option<(u8, &str)> {
    let (digits, rest) = text.split_at_checked(2)?;
    let plain = digits.bytes().all(|byte| byte.is_ascii_hexdigit());
    plain
        .then(|| u8::from_str_radix(digits, 16).ok())
        .flatten()
        .map(|byte| (byte, rest))
}
