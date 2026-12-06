use crate::codecs::Codecs;
use crate::document::DiagramDocument;
use crate::schema::SqlDialect;

/// `toDbml`.
pub fn to_dbml(doc: &DiagramDocument, codecs: &dyn Codecs) -> String {
    codecs.generate_dbml(&doc.to_schema())
}

/// `toSql`.
pub fn to_sql(doc: &DiagramDocument, dialect: SqlDialect, codecs: &dyn Codecs) -> String {
    codecs.generate_sql(&doc.to_schema(), dialect)
}

/// `toMermaid`.
pub fn to_mermaid(doc: &DiagramDocument, codecs: &dyn Codecs) -> String {
    codecs.generate_mermaid(&doc.to_schema())
}

/// `toTypeScript`.
pub fn to_typescript(doc: &DiagramDocument, codecs: &dyn Codecs) -> String {
    codecs.generate_typescript(&doc.to_schema())
}
