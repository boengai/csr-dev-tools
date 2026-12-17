//! JSON Schema Validator, `main`'s
//! `src/components/feature/code/JsonSchemaValidator.tsx`: JSON data under a JSON
//! Schema. Data that conforms comes back indented, with a notice that it is
//! valid; data that does not lists each violation in the status slot. It saves
//! its data and its schema, and moves a value saved as `{jsonData, jsonSchema}`
//! to `{source, schema}` when it opens, as `main` does.
//!
//! # Differences from `main`
//!
//! The check runs in a worker (`worker-json-schema`), with a deadline of
//! [`worker::DEADLINE`]. A schema and data that ask for more than that are
//! stopped, the worker is terminated and the status slot says so, and a result
//! that is no longer wanted, because the input changed or the Tool closed, stops
//! the worker too. `main` runs `ajv` on the page's thread with no limit, so a
//! schema that never finishes freezes its tab.

mod worker;

use std::future::Future;

use registry::{StorageKey, ToolKey};
use serde::{Deserialize, Serialize};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{Checked, SecondSource, Stored, TransformerCheckedShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    JsonSchemaValidator,
    extern "json_schema_validator" fn JsonSchemaValidatorEntry() -> ToolView<Transformer>
);

const DATA_PLACEHOLDER: &str = r#"{"name": "John", "age": 30}"#;
const SCHEMA_PLACEHOLDER: &str =
    r#"{"type": "object", "properties": {"name": {"type": "string"}}}"#;

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonSchemaValidatorEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_second_checked_saved::<Validate, Fields>(
        TransformerCheckedShellProps {
            title: ToolKey::JsonSchemaValidator.tool().name.to_owned(),
            description: Some(ToolKey::JsonSchemaValidator.tool().description.to_owned()),
            trigger_label: "Validate",
            source_label: "JSON Data".to_owned(),
            source_placeholder: DATA_PLACEHOLDER.to_owned(),
            result_label: "Validated JSON".to_owned(),
            result_placeholder:
                "Paste JSON data and a JSON Schema on the left to validate the data".to_owned(),
            second: SecondSource {
                label: "JSON Schema",
                name: "dialog-source-schema",
                placeholder: SCHEMA_PLACEHOLDER,
            },
        },
        StorageKey::JSON_SCHEMA_VALIDATOR,
    )
}

/// What a valid result says, `main`'s `notices`.
const VALID: &str = "Valid — the JSON conforms to the schema";

/// The Tool's check: the worker's, under its deadline.
struct Validate;

impl Checked for Validate {
    const VALID: &'static str = VALID;

    fn check(source: String, second: String) -> impl Future<Output = Result<String, String>> {
        worker::validate(source, second)
    }
}

/// What the Tool saves: `main`'s `JsonSchemaValidatorInput`.
#[derive(Default, Deserialize, Serialize)]
struct Fields {
    schema: String,
    source: String,
}

impl Stored for Fields {
    fn restored(self) -> (String, Option<String>) {
        (self.source, Some(self.schema))
    }

    fn of(source: &str, second: &str) -> Self {
        Self {
            schema: second.to_owned(),
            source: source.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
