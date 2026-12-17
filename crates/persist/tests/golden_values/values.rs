//! Every key a Tool restores as one value: `fields`, `input`, `value`,
//! `codec-mode`, `codec-source` and `markdown-table`.

use std::collections::BTreeMap;

use persist::{MemoryStore, Saved};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::contract::{Entry, golden};
use crate::shapes::*;

/// What one golden entry gave, with `T` standing for the key's fields struct.
struct Run {
    on_read: BTreeMap<String, String>,
    written: String,
    /// What the Tool was handed, as JSON.
    received: serde_json::Result<Value>,
    /// The contract's value decoded by serde alone, with no restore path, as
    /// JSON.
    wanted: serde_json::Result<Value>,
}

/// `react` is what the contract says React holds for the key.
fn run<T: Serialize + DeserializeOwned + Default>(entry: &Entry, react: &Value) -> Run {
    let store: MemoryStore = entry.stored.clone().into_iter().collect();
    let (mut saved, value) = match entry.reader.as_str() {
        // Only the settings store comes here; the layout is `layout.rs`.
        "zustand" => Saved::<T>::read_envelope(&store, &entry.key, 0),
        _ => Saved::<T>::read(&store, &entry.key),
    };
    let on_read = store.snapshot();
    // The contract keeps a Zustand value in its envelope.
    let react = match entry.reader.as_str() {
        "zustand" => &react["state"],
        _ => react,
    };
    let wanted = T::deserialize(react).and_then(serde_json::to_value);
    let received = serde_json::to_value(&value);
    assert_eq!(saved.write(&store, &value), Ok(()), "{}", entry.id);
    Run {
        on_read,
        written: store.snapshot().remove(&entry.key).unwrap_or_default(),
        received,
        wanted,
    }
}

/// `None` when no model is written for the entry's key.
fn run_key(entry: &Entry, react: &Value) -> Option<Run> {
    if entry.key == "settings" {
        return Some(run::<SettingsState>(entry, react));
    }
    let name = entry
        .key
        .strip_prefix("csr-dev-tools-")
        .unwrap_or(&entry.key);
    let run = match name {
        "json-formatter"
        | "cron-expression-parser"
        | "mermaid-renderer"
        | "text-case-converter"
        | "user-agent-parser"
        | "word-counter" => run::<Source>(entry, react),
        "json-diff" | "text-diff" => run::<Diff>(entry, react),
        "css-formatter" | "html-formatter" => run::<CssLike>(entry, react),
        "javascript-minifier" => run::<Javascript>(entry, react),
        "sql-formatter" => run::<Sql>(entry, react),
        "yaml-formatter" => run::<Yaml>(entry, react),
        "json-to-typescript" => run::<JsonToTypescript>(entry, react),
        "json-schema-validator" => run::<JsonSchema>(entry, react),
        "text-sort-dedupe" => run::<TextSort>(entry, react),
        "timezone-converter" => run::<Timezone>(entry, react),
        "jsonpath-evaluator-v2" => run::<JsonPath>(entry, react),
        "color-palette-generator" => run::<ColorPalette>(entry, react),
        "crontab-generator" => run::<Crontab>(entry, react),
        "lorem-ipsum-generator" => run::<LoremIpsum>(entry, react),
        "markdown-table-generator" => run::<MarkdownTable>(entry, react),
        "password-generator" => run::<Password>(entry, react),
        "placeholder-image-generator" => run::<PlaceholderImage>(entry, react),
        "rsa-key-generator" => run::<Rsa>(entry, react),
        "uuid-generator" => run::<Uuid>(entry, react),
        "protobuf-codec-input" => run::<ProtobufCodec>(entry, react),
        "timezone-favorites" => run::<Vec<String>>(entry, react),
        "html-to-pdf"
        | "markdown-to-pdf"
        | "graphql-schema-viewer-input"
        | "protobuf-to-json-input" => run::<String>(entry, react),
        "base64-mode" | "url-encoder-mode" | "html-entity-mode" => run::<Base64Mode>(entry, react),
        "escaped-json-mode" => run::<StringifyMode>(entry, react),
        "string-escape-unescape-mode" => run::<EscapeMode>(entry, react),
        "json-to-csv-mode" => run::<CsvMode>(entry, react),
        "json-to-toml-mode" => run::<TomlMode>(entry, react),
        "json-to-xml-mode" => run::<XmlMode>(entry, react),
        "json-to-yaml-mode" => run::<YamlMode>(entry, react),
        "html-to-markdown-mode" => run::<MarkdownMode>(entry, react),
        "env-file-converter-mode" => run::<EnvMode>(entry, react),
        "aes-encrypt-decrypt-mode" => run::<AesMode>(entry, react),
        _ if entry.reader == "codec-source" => run::<String>(entry, react),
        _ => return None,
    };
    Some(run)
}

const READERS: [&str; 6] = [
    "fields",
    "input",
    "value",
    "codec-mode",
    "codec-source",
    "markdown-table",
];

/// An entry a read alone restores. One whose Tool writes when it opens (a
/// migration, or the handoff) is not one.
pub(crate) fn is_plain(entry: &Entry) -> bool {
    let reads = READERS.contains(&entry.reader.as_str()) || entry.key == "settings";
    reads && entry.storage_after_open.is_none()
}

fn plain_entries() -> serde_json::Result<Vec<Entry>> {
    Ok(golden()?.entries.into_iter().filter(is_plain).collect())
}

/// The values React wrote: one for every key but the layout's and DB
/// Diagram's.
fn current_entries() -> serde_json::Result<Vec<Entry>> {
    let entries = plain_entries()?.into_iter();
    Ok(entries.filter(|entry| entry.shape == "current").collect())
}

#[test]
fn every_value_reads_as_the_contract_says_and_reading_writes_nothing() {
    for entry in plain_entries().unwrap() {
        let run = run_key(&entry, &entry.expected).expect(&entry.id);
        assert_eq!(run.on_read, entry.stored, "{}: reading wrote", entry.id);
        // The write above does not show this: an unchanged value leaves
        // storage as it was, whatever the fields are.
        let (received, wanted) = (run.received.unwrap(), run.wanted.unwrap());
        assert_eq!(received, wanted, "{}: the Tool's fields", entry.id);
        let written: Value = serde_json::from_str(&run.written).unwrap();
        assert_eq!(written, entry.expected, "{}", entry.id);
        // A hand-written value (a deliberate difference) says nothing about key order.
        if entry.deliberate.is_none() {
            let react = entry.expected.to_string();
            assert_eq!(run.written, react, "{}: not React's text", entry.id);
        }
    }
}

#[test]
fn what_react_wrote_is_written_back_byte_for_byte() {
    let entries = current_entries().unwrap();
    assert!(entries.len() > 60, "{} current entries", entries.len());
    for entry in entries {
        let written = run_key(&entry, &entry.expected).expect(&entry.id).written;
        assert_eq!(Some(&written), entry.stored.get(&entry.key), "{}", entry.id);
    }
}

#[test]
fn every_model_defaults_to_what_react_defaults_to() {
    let defaults = golden().unwrap().defaults;
    for entry in current_entries().unwrap() {
        let empty = Entry {
            stored: BTreeMap::new(),
            ..entry
        };
        // Compared as text: it shows the model's field order is React's, and
        // that its `3.0` is written as React's `3`.
        let react = defaults.get(&empty.key).expect(&empty.id);
        let run = run_key(&empty, react).expect(&empty.id);
        let (received, wanted) = (run.received.unwrap(), run.wanted.unwrap());
        assert_eq!(received, wanted, "{}: the Tool's fields", empty.id);
        assert_eq!(run.written, react.to_string(), "{}", empty.id);
    }
}
