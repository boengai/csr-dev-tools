//! Stored text to a value and back, as `JSON.parse` and `JSON.stringify` do.

use std::io::{self, Write};

use serde::Serialize;
use serde_json::Value;
use serde_json::ser::{Formatter, Serializer};

use crate::number::to_js_text;
use crate::store::{Store, WriteFailed};
use crate::surrogate::replace_lone_surrogates;

/// The stored text's value. `None` when it is not JSON.
pub(crate) fn parse(text: &str) -> Option<Value> {
    serde_json::from_str(&replace_lone_surrogates(text)).ok()
}

/// `serde_json`'s compact JSON, with numbers as JavaScript writes them. Its
/// strings already match, and it writes `null` for a number that is not
/// finite.
struct AsJavaScript;

impl Formatter for AsJavaScript {
    fn write_f64<W: ?Sized + Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        writer.write_all(to_js_text(value).as_bytes())
    }
}

/// The value under `key`. `None` when it is absent, unreadable or not JSON, as
/// `readJsonStorage` has it.
pub(crate) fn read(store: &dyn Store, key: &str) -> Option<Value> {
    store.get(key).ok().flatten().and_then(|text| parse(&text))
}

/// Saves `value` under `key` as `JSON.stringify` writes it.
pub(crate) fn write(store: &dyn Store, key: &str, value: &Value) -> Result<(), WriteFailed> {
    store.set(key, &to_text(value).ok_or(WriteFailed)?)
}

fn to_text(value: &Value) -> Option<String> {
    let mut text = Vec::new();
    value
        .serialize(&mut Serializer::with_formatter(&mut text, AsJavaScript))
        .ok()?;
    String::from_utf8(text).ok()
}
