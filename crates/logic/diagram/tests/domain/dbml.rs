//! `operations/dbml.spec.ts`, where the text and the diagram disagree: what
//! each call takes from the document it is given, and what it leaves.

use logic_diagram::operations::dbml::{apply_dbml, regenerate_dbml};
use logic_diagram::{DbmlError, DbmlSource, DiagramCodecs, DiagramDocument, SequentialMinters};

use crate::documents::related_tables;

fn error_of(line: u32, message: &str) -> DbmlError {
    DbmlError {
        line,
        message: message.to_owned(),
    }
}

#[test]
fn regenerating_the_text_clears_the_errors_it_showed() {
    let doc = DiagramDocument {
        dbml_errors: vec![error_of(1, "old")],
        dbml_source: DbmlSource::Editor,
        ..related_tables()
    };
    let next = regenerate_dbml(&doc, &DiagramCodecs);
    assert_eq!(next.dbml_errors.len(), 0);
    assert_eq!(next.dbml_source, DbmlSource::Diagram);
}

#[test]
fn applying_the_text_keeps_it_and_the_lines_it_could_not_read() {
    let text = "Table a {\n}\nOops here\nTable b {\n}\n";
    let doc = DiagramDocument {
        dbml_text: text.to_owned(),
        dbml_source: DbmlSource::Diagram,
        ..DiagramDocument::default()
    };
    let (next, result) = apply_dbml(&doc, &DiagramCodecs, &mut SequentialMinters::default());
    assert_eq!(next.dbml_text, text);
    assert_eq!(next.dbml_source, DbmlSource::Editor);
    assert_eq!(next.dbml_errors, [error_of(3, "Unexpected: \"Oops here\"")]);
    assert_eq!(result.errors, next.dbml_errors);
    assert_eq!(result.table_count, 2);
    assert_eq!(next.table_order.len(), 2);
}
