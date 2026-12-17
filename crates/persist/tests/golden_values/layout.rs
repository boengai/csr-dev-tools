//! The dashboard layout's golden values. Loading migrates and writes as React's
//! store does when the app starts.

use persist::{Layout, LayoutTools, MemoryStore, Store};
use serde_json::Value;

use crate::contract::{Entry, golden};

/// `RENAMED_KEYS` in `scripts/dioxus/site.ts`; the app passes the registry's.
const RENAMED: [(&str, &str); 9] = [
    ("BASE64_ENCODER", "base64-codec"),
    ("COLOR_CONVERTER", "color-converter"),
    ("IMAGE_CONVERTOR", "image-converter"),
    ("IMAGE_RESIZER", "image-resizer"),
    ("PX_TO_REM", "px-to-rem"),
    ("UNIX_TIMESTAMP", "unix-timestamp"),
    ("base64-encoder", "base64-codec"),
    ("toml-to-json-converter", "json-to-toml-converter"),
    ("xml-to-json-converter", "json-to-xml-converter"),
];

/// The Tools the layout goldens name; the app passes every registry key.
const KNOWN: [&str; 12] = [
    "json-formatter",
    "uuid-generator",
    "base64-codec",
    "jwt-decoder",
    "unix-timestamp",
    "regex-tester",
    "color-converter",
    "px-to-rem",
    "image-resizer",
    "image-converter",
    "json-to-toml-converter",
    "json-to-xml-converter",
];

/// `usePersistFeatureLayout`'s own value.
const DEFAULTS: [&str; 6] = [
    "json-formatter",
    "uuid-generator",
    "base64-codec",
    "jwt-decoder",
    "unix-timestamp",
    "regex-tester",
];

const TOOLS: LayoutTools<'static> = LayoutTools {
    known: &KNOWN,
    renamed: &RENAMED,
    defaults: &DEFAULTS,
};

pub(crate) const KEY: &str = "feature_layout";

fn entries() -> serde_json::Result<Vec<Entry>> {
    let entries = golden()?.entries.into_iter();
    Ok(entries.filter(|entry| entry.key == KEY).collect())
}

#[test]
fn every_layout_loads_as_the_contract_says_and_writes_what_react_writes() {
    let entries = entries().unwrap();
    assert_eq!(entries.len(), 15);
    for entry in entries {
        let store: MemoryStore = entry.stored.clone().into_iter().collect();
        let mut layout = Layout::load(&store, &entry.key, &TOOLS);
        let after_load = entry.storage_after_open.as_ref().unwrap_or(&entry.stored);
        assert_eq!(
            &store.snapshot(),
            after_load,
            "{}: storage after loading",
            entry.id
        );

        assert_eq!(layout.save(&store), Ok(()));
        let saved = store.snapshot().remove(&entry.key).unwrap_or_default();
        let value: Value = serde_json::from_str(&saved).expect("saved JSON");
        assert_eq!(value, entry.expected, "{}", entry.id);
        if entry.deliberate.is_none() {
            assert_eq!(
                saved,
                entry.expected.to_string(),
                "{}: not React's text",
                entry.id
            );
        }
        if entry.shape == "current" {
            assert_eq!(Some(&saved), entry.stored.get(&entry.key), "{}", entry.id);
        }
        // What was saved loads as it is, a `NaN` slot included: nothing is lost on rollback.
        layout = Layout::load(&store, &entry.key, &TOOLS);
        assert_eq!(layout.save(&store), Ok(()));
        assert_eq!(
            store.get(&entry.key),
            Ok(Some(saved)),
            "{}: reloaded",
            entry.id
        );
    }
}
