//! The three migrations that run once, when their Tool opens, before it reads
//! its saved value (ADR-0032 decision 3). Each does what `main`'s does: one
//! that cannot read a key it asks for changes nothing. The caller passes the
//! keys: they belong in the registry's storage-key table. The fourth migration
//! is the layout's, in [`crate::Layout::load`].

use serde_json::{Value, json};

use crate::json;
use crate::restore::lay_over;
use crate::store::Store;

/// Mermaid Renderer's draft was a bare JSON string under `legacy_key`; it
/// moves to `{source}` under `key`, where there is none. Anything but a string
/// is dropped, and unreadable text is left where it is.
pub fn migrate_mermaid_draft(store: &dyn Store, legacy_key: &str, key: &str) {
    if may_hold_a_value(store, key) {
        return;
    }
    let Some(draft) = json::read(store, legacy_key) else {
        return;
    };
    if draft.is_string() && json::write(store, key, &json!({ "source": draft })).is_err() {
        return;
    }
    // A draft that cannot be deleted stays beside the new one, which the next
    // open finds and leaves alone.
    store.remove(legacy_key).ok();
}

/// JSON Schema Validator's `{jsonData, jsonSchema}` becomes
/// `{schema, source}` under the same key. A new field with text in it wins.
pub fn migrate_json_schema_bag(store: &dyn Store, key: &str) {
    let default = json!({ "schema": "", "source": "", "jsonData": "", "jsonSchema": "" });
    let bag = read_over(store, key, &default);
    let (data, schema) = (text(&bag, "jsonData"), text(&bag, "jsonSchema"));
    if data.is_empty() && schema.is_empty() {
        return;
    }
    let migrated = json!({
        "schema": first_text(text(&bag, "schema"), schema),
        "source": first_text(text(&bag, "source"), data),
    });
    // A failed write leaves the old bag, which the next open migrates again.
    json::write(store, key, &migrated).ok();
}

/// The `JSONPath` Evaluator's `{expression, jsonInput}` under `legacy_key`
/// moves to `{expression, source}` under `key`, where there is none. One that
/// is junk, or what the Tool opens with anyway, is left where it is.
pub fn migrate_jsonpath_bag(
    store: &dyn Store,
    legacy_key: &str,
    key: &str,
    default_expression: &str,
) {
    let Ok(Some(stored)) = store.get(legacy_key) else {
        return;
    };
    if may_hold_a_value(store, key) {
        return;
    }
    let default = json!({ "expression": default_expression, "jsonInput": "" });
    let bag = read_over(store, legacy_key, &default);
    let (expression, source) = (text(&bag, "expression"), text(&bag, "jsonInput"));
    if expression == default_expression && source.is_empty() {
        return;
    }
    // Removed first: storage may not have room for both copies. One that
    // cannot be deleted is written over by nothing, and the write below says
    // whether there is room.
    store.remove(legacy_key).ok();
    let migrated = json!({ "expression": expression, "source": source });
    if json::write(store, key, &migrated).is_err() {
        // Put back as it was. If that fails too there is nowhere to keep it.
        store.set(legacy_key, &stored).ok();
    }
}

/// Only a key read as absent may be written to.
fn may_hold_a_value(store: &dyn Store, key: &str) -> bool {
    !matches!(store.get(key), Ok(None))
}

/// JavaScript's `first || second`, for text.
fn first_text<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.is_empty() { second } else { first }
}

/// `readJsonStorage`: what is stored, laid over `default`.
fn read_over(store: &dyn Store, key: &str, default: &Value) -> Value {
    let stored = json::read(store, key);
    stored.map_or_else(|| default.clone(), |stored| lay_over(stored, default))
}

/// A field [`read_over`] guarantees is text.
fn text<'a>(bag: &'a Value, name: &str) -> &'a str {
    bag.get(name).and_then(Value::as_str).unwrap_or_default()
}
