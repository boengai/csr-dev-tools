//! What the page lists of a schema, and what it shows of one entry.

use std::cmp::Ordering;

use serde_json::{Map, Value};

use super::annotate::annotate;
use super::sample::generate_sample_json;
use super::types::{ProtobufEnumInfo, ProtobufMessageInfo, ProtobufSchemaInfo};
use super::{flat_enums, flat_messages};
use crate::json;

/// Whether `source` is nothing but what `String.prototype.trim` removes, which is
/// what `main` reads as no input: there is nothing to show, and no error. That
/// holds U+FEFF, which Rust's `str::trim` keeps, and leaves out U+0085, which it
/// removes.
pub fn is_blank(source: &str) -> bool {
    source
        .chars()
        .all(|c| c == '\u{feff}' || (c != '\u{85}' && c.is_whitespace()))
}

/// What an entry of the list is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Message,
    Enum,
}

/// A message or an enum of the schema, nested ones included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kind: EntryKind,
    /// The name as written, which the list shows.
    pub name: String,
    /// The name with its scopes, which picks the entry.
    pub full_name: String,
}

/// What the page shows of an entry: the text on screen, and the JSON that Copy
/// takes, which has no hints in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    pub display: String,
    pub copy: String,
}

/// Every message and enum of `schema`, sorted by name with `order` (the sort is
/// stable, so names that compare equal stay in the order the schema has them:
/// each message, then its nested messages, then its nested enums, and the
/// top-level enums last).
pub fn entries(schema: &ProtobufSchemaInfo, order: impl Fn(&str, &str) -> Ordering) -> Vec<Entry> {
    let mut list = Vec::new();
    add_messages(&schema.messages, &mut list);
    for info in &schema.enums {
        list.push(enum_entry(info));
    }
    list.sort_by(|a, b| order(&a.name, &b.name));
    list
}

fn add_messages(messages: &[ProtobufMessageInfo], list: &mut Vec<Entry>) {
    for message in messages {
        list.push(Entry {
            kind: EntryKind::Message,
            name: message.name.clone(),
            full_name: message.full_name.clone(),
        });
        add_messages(&message.nested_messages, list);
        list.extend(message.nested_enums.iter().map(enum_entry));
    }
}

fn enum_entry(info: &ProtobufEnumInfo) -> Entry {
    Entry {
        kind: EntryKind::Enum,
        name: info.name.clone(),
        full_name: info.full_name.clone(),
    }
}

/// What `entry` shows: an enum as its name and values, a message as a sample
/// with every field at its default. It is an error if the sample is past the
/// output limit, or `None` if the schema has no such entry.
pub fn detail(schema: &ProtobufSchemaInfo, entry: &Entry) -> Option<Result<Detail, String>> {
    match entry.kind {
        EntryKind::Message => {
            let message = flat_messages(&schema.messages)
                .into_iter()
                .find(|message| message.full_name == entry.full_name)?;
            Some(message_detail(schema, message))
        }
        EntryKind::Enum => {
            let info = flat_enums(&schema.messages, &schema.enums)
                .into_iter()
                .find(|info| info.full_name == entry.full_name)?;
            Some(enum_detail(info))
        }
    }
}

fn message_detail(
    schema: &ProtobufSchemaInfo,
    message: &ProtobufMessageInfo,
) -> Result<Detail, String> {
    let sample = generate_sample_json(message, &schema.messages, &schema.enums)?;
    Ok(Detail {
        display: annotate(&sample, message, schema)?,
        copy: json::to_pretty(&sample)?,
    })
}

fn enum_detail(info: &ProtobufEnumInfo) -> Result<Detail, String> {
    let values = info
        .values
        .iter()
        .map(|(name, number)| (name.clone(), Value::from(*number)))
        .collect();
    let mut object = Map::new();
    object.insert("name".into(), Value::from(info.name.as_str()));
    object.insert("values".into(), Value::Object(values));
    let text = json::to_pretty(&Value::Object(object))?;
    Ok(Detail {
        display: text.clone(),
        copy: text,
    })
}
