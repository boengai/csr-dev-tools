use serde_json::Value;

use crate::codecs::{Codecs, ParseResult};
use crate::document::{DbmlError, DiagramDocument, ImportResult};
use crate::json::parse_text;
use crate::minters::IdMinters;
use crate::operations::lifecycle::{merge_schema_into_document, schema_to_document};
use crate::schema::SqlDialect;

/// What an import did: the next document, or `None` where it read no table and
/// the document stays as it is, and what it read.
pub type Imported = (Option<DiagramDocument>, ImportResult);

/// How a parse result lands in the document: replacing its tables and
/// relations, or added to them.
fn land(doc: &DiagramDocument, parsed: &ParseResult, merge: bool) -> Imported {
    let result = ImportResult {
        table_count: parsed.tables.len(),
        errors: parsed.errors.clone(),
    };
    if parsed.tables.is_empty() {
        return (None, result);
    }
    let schema = parsed.schema();
    let document = if merge {
        merge_schema_into_document(&schema, doc)
    } else {
        schema_to_document(&schema, doc)
    };
    (Some(document), result)
}

/// `importFromSql`.
pub fn import_from_sql(
    doc: &DiagramDocument,
    text: &str,
    dialect: SqlDialect,
    codecs: &dyn Codecs,
    minters: &mut dyn IdMinters,
    merge: bool,
) -> Imported {
    land(doc, &codecs.parse_sql(text, dialect, minters), merge)
}

/// `importFromJsonSchema`. Text that is not JSON reads no table, with the
/// error `Invalid JSON: ` and why.
pub fn import_from_json_schema(
    doc: &DiagramDocument,
    text: &str,
    codecs: &dyn Codecs,
    minters: &mut dyn IdMinters,
    merge: bool,
) -> Imported {
    match parse_text::<Value>(text) {
        Ok(schema) => land(doc, &codecs.parse_json_schema(&schema, minters), merge),
        Err(why) => {
            let error = DbmlError {
                line: 0,
                message: format!("Invalid JSON: {why}"),
            };
            let result = ImportResult {
                table_count: 0,
                errors: vec![error],
            };
            (None, result)
        }
    }
}
