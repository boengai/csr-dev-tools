//! One definition of the body of a `CREATE TABLE`: a column, or a constraint of
//! the table (`parseColumnDef`).

use super::scan::{
    after_constraint, foreign_key, inline_reference, primary_key_columns, unique_columns,
};
use super::types::map_sql_type;
use crate::codecs::text::{is_js_space, trim, unquote_name};
use crate::minters::IdMinters;
use crate::schema::{ColumnConstraint, Extra, TableColumn};

/// A column a key points at (`FkRef`), by the names the SQL gave.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ForeignKey {
    pub(super) referenced_column: String,
    pub(super) referenced_table: String,
    pub(super) source_column: String,
}

/// What a definition is.
pub(super) enum Definition {
    /// A column, and the key its own `REFERENCES` makes.
    Column(Box<TableColumn>, Option<ForeignKey>),
    ForeignKey(ForeignKey),
    PrimaryKey(String),
    Unique(String),
    /// Nothing the diagram holds: an `ENGINE=…` or `DEFAULT …` tail, or no type.
    Skipped,
}

/// `extractType`: its text, and how many tokens after the first the type takes. A parenthesis
/// that opens in the next token (`VARCHAR (255)`, `DECIMAL (10, 2)`) runs on to
/// the token that closes it.
fn extract_type(base: &str, rest: &[&str]) -> (String, usize) {
    if !rest.first().is_some_and(|next| next.starts_with('(')) {
        return (base.to_owned(), 0);
    }
    let mut raw = base.to_owned();
    let mut consumed = 0;
    for token in rest {
        raw.push_str(token);
        consumed += 1;
        // The tokens before it have no `)`, or the loop would have ended.
        if token.contains(')') {
            break;
        }
    }
    (raw, consumed)
}

fn column(def: &str, minters: &mut dyn IdMinters) -> Definition {
    let tokens: Vec<&str> = def.split(is_js_space).filter(|t| !t.is_empty()).collect();
    let [name_token, base_type, after_type @ ..] = tokens.as_slice() else {
        return Definition::Skipped;
    };
    let name = unquote_name(name_token);
    let upper_name = name.to_uppercase();
    if upper_name.starts_with("ENGINE") || upper_name.starts_with("DEFAULT") {
        return Definition::Skipped;
    }

    let (raw_type, consumed) = extract_type(base_type, after_type);
    let rest = after_type.iter().skip(consumed).copied();
    let rest = rest.collect::<Vec<_>>().join(" ").to_uppercase();
    let is_primary_key = rest.contains("PRIMARY");
    let is_not_null = rest.contains("NOT NULL") || is_primary_key;
    let key = inline_reference(def).map(|reference| ForeignKey {
        referenced_column: unquote_name(reference.column),
        referenced_table: unquote_name(reference.table),
        source_column: name.clone(),
    });
    let column = TableColumn {
        constraints: ColumnConstraint {
            is_foreign_key: key.is_some(),
            is_nullable: !is_not_null,
            is_primary_key,
            is_unique: rest.contains("UNIQUE") || is_primary_key,
            extra: Extra::new(),
        },
        id: minters.column(),
        name,
        column_type: map_sql_type(&raw_type),
        extra: Extra::new(),
    };
    Definition::Column(Box::new(column), key)
}

/// `parseColumnDef`. A `CONSTRAINT <name>` in front is read past, and what
/// follows is read as a definition. `main` reads past it again and again where
/// it cannot (`CONSTRAINT`, a name with nothing after it, or a column name that
/// starts with it, such as `constraints`) until the stack is full, and throws;
/// here such a definition is read as a column (DIFFERENCES).
pub(super) fn parse_definition(def: &str, minters: &mut dyn IdMinters) -> Definition {
    let mut current = trim(def);
    loop {
        let upper = current.to_uppercase();
        if let Some(columns) = primary_key_columns(&upper) {
            return Definition::PrimaryKey(unquote_name(columns));
        }
        if let Some((source, reference)) = foreign_key(current) {
            return Definition::ForeignKey(ForeignKey {
                referenced_column: unquote_name(reference.column),
                referenced_table: unquote_name(reference.table),
                source_column: unquote_name(source),
            });
        }
        if let Some(columns) = unique_columns(&upper) {
            return Definition::Unique(unquote_name(columns));
        }
        match after_constraint(current).filter(|_| upper.starts_with("CONSTRAINT")) {
            Some(rest) => current = rest,
            None => return column(current, minters),
        }
    }
}
