use crate::codecs::Codecs;
use crate::document::{DbmlSource, DiagramDocument, ImportResult};
use crate::minters::IdMinters;
use crate::operations::lifecycle::schema_to_document;

/// `setDbmlText`: the text as typed, which is now the user's draft.
pub fn set_dbml_text(doc: &DiagramDocument, text: &str) -> DiagramDocument {
    DiagramDocument {
        dbml_text: text.to_owned(),
        dbml_source: DbmlSource::Editor,
        ..doc.clone()
    }
}

/// `syncDbmlFromDocument`: the diagram's own DBML as the draft, whatever the
/// draft was, and the errors of the draft gone with it.
pub fn sync_dbml_from_document(doc: &DiagramDocument, dbml: &str) -> DiagramDocument {
    DiagramDocument {
        dbml_errors: Vec::new(),
        ..set_dbml_text(doc, dbml)
    }
}

/// `regenerateDbmlFromDocument`: the DBML of the diagram, or none for a diagram
/// with no tables, which is the diagram's own again.
pub fn regenerate_dbml(doc: &DiagramDocument, codecs: &dyn Codecs) -> DiagramDocument {
    let text = if doc.table_order.is_empty() {
        String::new()
    } else {
        codecs.generate_dbml(&doc.to_schema())
    };
    DiagramDocument {
        dbml_text: text,
        dbml_source: DbmlSource::Diagram,
        dbml_errors: Vec::new(),
        ..doc.clone()
    }
}

/// `applyDbmlNow`: the tables and relations the DBML text names, in place of
/// the diagram's own, and the text kept as typed. A text with no table in it
/// changes only the errors shown.
pub fn apply_dbml(
    doc: &DiagramDocument,
    codecs: &dyn Codecs,
    minters: &mut dyn IdMinters,
) -> (DiagramDocument, ImportResult) {
    let parsed = codecs.parse_dbml(&doc.dbml_text, minters);
    if parsed.tables.is_empty() {
        let document = DiagramDocument {
            dbml_errors: parsed.errors.clone(),
            ..doc.clone()
        };
        let result = ImportResult {
            table_count: 0,
            errors: parsed.errors,
        };
        return (document, result);
    }
    let document = DiagramDocument {
        dbml_source: DbmlSource::Editor,
        dbml_errors: parsed.errors.clone(),
        // The text stays as typed: `schema_to_document` keeps the base's.
        ..schema_to_document(&parsed.schema(), doc)
    };
    let result = ImportResult {
        table_count: parsed.tables.len(),
        errors: parsed.errors,
    };
    (document, result)
}
