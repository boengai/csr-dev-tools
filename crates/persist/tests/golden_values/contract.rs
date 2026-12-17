//! The #38 data, read as it is committed.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

const GOLDEN: &str = include_str!("../../../../e2e/stored-values/golden.json");

#[derive(Deserialize)]
pub(crate) struct Golden {
    pub(crate) defaults: BTreeMap<String, Value>,
    pub(crate) entries: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entry {
    pub(crate) id: String,
    pub(crate) key: String,
    pub(crate) reader: String,
    pub(crate) shape: String,
    pub(crate) stored: BTreeMap<String, String>,
    pub(crate) expected: Value,
    pub(crate) deliberate: Option<String>,
    pub(crate) storage_after_open: Option<BTreeMap<String, String>>,
}

pub(crate) fn golden() -> serde_json::Result<Golden> {
    serde_json::from_str(GOLDEN)
}
