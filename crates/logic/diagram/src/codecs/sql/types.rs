//! The column types of SQL and of the diagram, each way.

use crate::codecs::text::strip_word;
use crate::schema::{ColumnType, SqlDialect};

/// `mapColumnType`: the type a column of this type has in the dialect. A type
/// that is none of the thirteen stays as it is.
pub fn map_column_type(column_type: &ColumnType, dialect: SqlDialect) -> String {
    use SqlDialect::{Mysql, Postgresql, Sqlite};
    let (mysql, postgresql, sqlite) = match column_type {
        ColumnType::Bigint => ("BIGINT", "BIGINT", "INTEGER"),
        ColumnType::Blob => ("BLOB", "BYTEA", "BLOB"),
        ColumnType::Boolean => ("TINYINT(1)", "BOOLEAN", "INTEGER"),
        ColumnType::Date => ("DATE", "DATE", "TEXT"),
        ColumnType::Decimal => ("DECIMAL(10,2)", "DECIMAL(10,2)", "REAL"),
        ColumnType::Float => ("FLOAT", "REAL", "REAL"),
        ColumnType::Int => ("INT", "INTEGER", "INTEGER"),
        ColumnType::Json => ("JSON", "JSONB", "TEXT"),
        ColumnType::Serial => ("INT", "SERIAL", "INTEGER"),
        ColumnType::Text => ("TEXT", "TEXT", "TEXT"),
        ColumnType::Timestamp => ("TIMESTAMP", "TIMESTAMP", "TEXT"),
        ColumnType::Uuid => ("CHAR(36)", "UUID", "TEXT"),
        ColumnType::Varchar => ("VARCHAR(255)", "VARCHAR(255)", "TEXT"),
        ColumnType::Other(text) => return text.clone(),
    };
    match dialect {
        Mysql => mysql,
        Postgresql => postgresql,
        Sqlite => sqlite,
    }
    .to_owned()
}

/// `/^(WORD|…)$/i`: the text is one of the words, in any case.
fn is(raw: &str, words: &[&str]) -> bool {
    words.iter().any(|word| raw.eq_ignore_ascii_case(word))
}

/// `/^(WORD|…)/i`: the text starts with one of the words, in any case.
fn starts(raw: &str, words: &[&str]) -> bool {
    words.iter().any(|word| strip_word(raw, word).is_some())
}

/// `/^(VARCHAR|CHAR)\s*(\(.*\))?$/i`: the word alone, or with a parenthesis
/// that opens right after it and closes the text. A type text has no white
/// space or line break in it: it is a type word and the tokens of its
/// parameters.
fn is_char_type(raw: &str) -> bool {
    ["VARCHAR", "CHAR"]
        .iter()
        .filter_map(|word| strip_word(raw, word))
        .any(|rest| rest.is_empty() || (rest.starts_with('(') && rest.ends_with(')')))
}

/// `mapSqlType`: the diagram's type for a SQL one, by the first of
/// `SQL_TYPE_MAP`'s tests that the text meets, and `TEXT` for any other. The
/// text of a type has no white space in it, so `\s*` in the tests is nothing.
pub(super) fn map_sql_type(raw: &str) -> ColumnType {
    let tests = [
        (is(raw, &["BIGSERIAL"]), ColumnType::Bigint),
        (is(raw, &["SERIAL"]), ColumnType::Serial),
        (starts(raw, &["BIGINT"]), ColumnType::Bigint),
        (starts(raw, &["TINYINT(1)"]), ColumnType::Boolean),
        (starts(raw, &["INT"]), ColumnType::Int),
        (is(raw, &["BOOLEAN", "BOOL"]), ColumnType::Boolean),
        (is(raw, &["UUID", "CHAR(36)"]), ColumnType::Uuid),
        (is_char_type(raw), ColumnType::Varchar),
        (
            starts(raw, &["TINYTEXT", "MEDIUMTEXT", "LONGTEXT", "TEXT"]),
            ColumnType::Text,
        ),
        (is(raw, &["DATE"]), ColumnType::Date),
        (
            starts(raw, &["TIMESTAMP", "DATETIME"]),
            ColumnType::Timestamp,
        ),
        (starts(raw, &["FLOAT", "REAL", "DOUBLE"]), ColumnType::Float),
        (starts(raw, &["DECIMAL", "NUMERIC"]), ColumnType::Decimal),
        (is(raw, &["JSON", "JSONB"]), ColumnType::Json),
        (
            starts(raw, &["BLOB", "BYTEA", "BINARY", "VARBINARY"]),
            ColumnType::Blob,
        ),
    ];
    tests
        .into_iter()
        .find_map(|(met, column_type)| met.then_some(column_type))
        .unwrap_or(ColumnType::Text)
}
