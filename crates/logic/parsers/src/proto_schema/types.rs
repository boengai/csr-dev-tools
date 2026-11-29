//! The schema as JSON. React reads these shapes, and field order is the order
//! of the JSON keys.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtobufFieldInfo {
    pub(crate) description: Option<String>,
    pub(crate) id: u32,
    pub(crate) is_map: bool,
    pub(crate) name: String,
    pub(crate) resolved_kind: String, // "scalar", "message", "enum"
    pub(crate) resolved_type_name: Option<String>,
    pub(crate) rule: Option<String>, // "optional", "repeated", "required"
    #[serde(rename = "type")]
    pub(crate) field_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtobufEnumInfo {
    pub(crate) full_name: String,
    pub(crate) name: String,
    pub(crate) values: BTreeMap<String, i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtobufMessageInfo {
    pub(crate) fields: Vec<ProtobufFieldInfo>,
    pub(crate) full_name: String,
    pub(crate) name: String,
    pub(crate) nested_enums: Vec<ProtobufEnumInfo>,
    pub(crate) nested_messages: Vec<ProtobufMessageInfo>,
    pub(crate) oneofs: Vec<OneofInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OneofInfo {
    pub(crate) field_names: Vec<String>,
    pub(crate) name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtobufSchemaInfo {
    pub(crate) enums: Vec<ProtobufEnumInfo>,
    pub(crate) messages: Vec<ProtobufMessageInfo>,
    pub(crate) package: Option<String>,
    pub(crate) syntax: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub(crate) enum ProtobufParseResult {
    #[serde(rename_all = "camelCase")]
    Success {
        schema: ProtobufSchemaInfo,
        success: bool,
    },
    #[serde(rename_all = "camelCase")]
    Error {
        error: String,
        line: Option<u32>,
        success: bool,
    },
}

impl ProtobufParseResult {
    pub(crate) fn ok(schema: ProtobufSchemaInfo) -> Self {
        Self::Success {
            schema,
            success: true,
        }
    }

    pub(crate) fn err(error: String, line: Option<u32>) -> Self {
        Self::Error {
            error,
            line,
            success: false,
        }
    }
}
