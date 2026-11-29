//! Every key a Tool restores as one value: `fields`, `input`, `value`,
//! `codec-mode`, `codec-source` and `markdown-table`.

use std::collections::BTreeMap;

use persist::{MemoryStore, Saved, Store};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::contract::{Entry, golden};
use crate::shapes::*;

/// What one golden entry gave, with `T` standing for the key's fields struct.
struct Run {
    on_read: BTreeMap<String, String>,
    written: String,
}

fn run<T: Serialize + DeserializeOwned + Default>(entry: &Entry) -> Run {
    let store: MemoryStore = entry.stored.clone().into_iter().collect();
    let (mut saved, value) = match entry.reader.as_str() {
        // Only the settings store comes here; the layout is `layout.rs`.
        "zustand" => Saved::<T>::read_envelope(&store, &entry.key, 0),
        _ => Saved::<T>::read(&store, &entry.key),
    };
    let on_read = store.snapshot();
    assert_eq!(saved.write(&store, &value), Ok(()), "{}", entry.id);
    Run {
        on_read,
        written: store.get(&entry.key).unwrap_or_default(),
    }
}

/// `None` when no model is written for the entry's key.
fn run_key(entry: &Entry) -> Option<Run> {
    if entry.key == "settings" {
        return Some(run::<SettingsState>(entry));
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
        | "word-counter" => run::<Source>(entry),
        "json-diff" | "text-diff" => run::<Diff>(entry),
        "css-formatter" | "html-formatter" => run::<CssLike>(entry),
        "javascript-minifier" => run::<Javascript>(entry),
        "sql-formatter" => run::<Sql>(entry),
        "yaml-formatter" => run::<Yaml>(entry),
        "json-to-typescript" => run::<JsonToTypescript>(entry),
        "json-schema-validator" => run::<JsonSchema>(entry),
        "text-sort-dedupe" => run::<TextSort>(entry),
        "timezone-converter" => run::<Timezone>(entry),
        "jsonpath-evaluator-v2" => run::<JsonPath>(entry),
        "color-palette-generator" => run::<ColorPalette>(entry),
        "crontab-generator" => run::<Crontab>(entry),
        "lorem-ipsum-generator" => run::<LoremIpsum>(entry),
        "markdown-table-generator" => run::<MarkdownTable>(entry),
        "password-generator" => run::<Password>(entry),
        "placeholder-image-generator" => run::<PlaceholderImage>(entry),
        "rsa-key-generator" => run::<Rsa>(entry),
        "uuid-generator" => run::<Uuid>(entry),
        "protobuf-codec-input" => run::<ProtobufCodec>(entry),
        "timezone-favorites" => run::<Vec<String>>(entry),
        "html-to-pdf"
        | "markdown-to-pdf"
        | "graphql-schema-viewer-input"
        | "protobuf-to-json-input" => run::<String>(entry),
        "base64-mode" | "url-encoder-mode" | "html-entity-mode" => run::<Base64Mode>(entry),
        "escaped-json-mode" => run::<StringifyMode>(entry),
        "string-escape-unescape-mode" => run::<EscapeMode>(entry),
        "json-to-csv-mode" => run::<CsvMode>(entry),
        "json-to-toml-mode" => run::<TomlMode>(entry),
        "json-to-xml-mode" => run::<XmlMode>(entry),
        "json-to-yaml-mode" => run::<YamlMode>(entry),
        "html-to-markdown-mode" => run::<MarkdownMode>(entry),
        "env-file-converter-mode" => run::<EnvMode>(entry),
        "aes-encrypt-decrypt-mode" => run::<AesMode>(entry),
        _ if entry.reader == "codec-source" => run::<String>(entry),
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
        let run = run_key(&entry).expect(&entry.id);
        assert_eq!(run.on_read, entry.stored, "{}: reading wrote", entry.id);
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
        let written = run_key(&entry).expect(&entry.id).written;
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
        let written = run_key(&empty).expect(&empty.id).written;
        let react = defaults.get(&empty.key).map(Value::to_string);
        assert_eq!(Some(written), react, "{}", empty.id);
    }
}
