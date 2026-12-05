//! JSON Schema Validator, `main`'s
//! `src/components/feature/code/JsonSchemaValidator.tsx`: JSON data under a JSON
//! Schema. Data that conforms comes back indented, with a notice that it is
//! valid; data that does not lists each violation in the status slot. It saves
//! its data and its schema, and moves a value saved as `{jsonData, jsonSchema}`
//! to `{source, schema}` when it opens, as `main` does.

use logic_json_schema::check;
use registry::{StorageKey, ToolKey};
use serde::{Deserialize, Serialize};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{SecondSource, Stored, TransformerSecondShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    JsonSchemaValidator,
    extern "json_schema_validator" fn JsonSchemaValidatorEntry() -> ToolView<Transformer>
);

const DATA_PLACEHOLDER: &str = r#"{"name": "John", "age": 30}"#;
const SCHEMA_PLACEHOLDER: &str =
    r#"{"type": "object", "properties": {"name": {"type": "string"}}}"#;

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonSchemaValidatorEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_second_saved::<Fields>(
        TransformerSecondShellProps {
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
            notices: |_| vec![VALID.to_owned()],
            compute: check,
        },
        StorageKey::JSON_SCHEMA_VALIDATOR,
    )
}

/// What a valid result says, `main`'s `notices`.
const VALID: &str = "Valid — the JSON conforms to the schema";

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
