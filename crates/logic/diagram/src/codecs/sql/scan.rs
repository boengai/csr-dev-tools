//! The regular expressions of `sql.ts`, each as a matcher that reads what it
//! reads. Where the expression backtracks, the matcher says why it does not
//! need to: the text that would follow can only be read one way.

use crate::codecs::text::{is_js_space, is_word, skip_spaces, skip_spaces1, strip_word};

/// A table and column a foreign key points at, and the column it is on.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Reference<'a> {
    pub(super) column: &'a str,
    pub(super) table: &'a str,
}

/// `\(([^)]+)\)` at the start of the text: the text up to the first `)`, which
/// is not empty, and what follows it.
fn group(text: &str) -> Option<(&str, &str)> {
    let (content, rest) = text.strip_prefix('(')?.split_once(')')?;
    (!content.is_empty()).then_some((content, rest))
}

/// `PRIMARY\s+KEY\s*\(([^)]+)\)` at the start of `upper`: the columns.
pub(super) fn primary_key_columns(upper: &str) -> Option<&str> {
    let rest = skip_spaces1(upper.strip_prefix("PRIMARY")?)?;
    group(skip_spaces(rest.strip_prefix("KEY")?)).map(|(columns, _)| columns)
}

/// `UNIQUE\s*\(([^)]+)\)` at the start of `upper`: the columns.
pub(super) fn unique_columns(upper: &str) -> Option<&str> {
    group(skip_spaces(upper.strip_prefix("UNIQUE")?)).map(|(columns, _)| columns)
}

/// `\s+([^\s(]+)\s*\(\s*([^)]+)\s*\)`: after `REFERENCES`, a table that ends
/// at white space or `(`, and the column in the parenthesis.
fn reference(after_keyword: &str) -> Option<Reference<'_>> {
    let text = skip_spaces1(after_keyword)?;
    let end = text
        .find(|c| is_js_space(c) || c == '(')
        .unwrap_or(text.len());
    let (table, rest) = text.split_at_checked(end)?;
    let (column, _) = group(skip_spaces(rest))?;
    (!table.is_empty()).then_some(Reference { column, table })
}

/// `^FOREIGN\s+KEY\s*\(\s*([^)]+)\s*\)\s*REFERENCES…` on a definition: the
/// column the key is on, and the reference. The group may be only white space
/// (`\s*` gives back one character), which trims to nothing.
pub(super) fn foreign_key(def: &str) -> Option<(&str, Reference<'_>)> {
    let rest = skip_spaces1(strip_word(def, "FOREIGN")?)?;
    let (source, rest) = group(skip_spaces(strip_word(rest, "KEY")?))?;
    let after = strip_word(skip_spaces(rest), "REFERENCES")?;
    Some((source, reference(after)?))
}

/// `REFERENCES…` anywhere in a definition: the first place it reads from.
pub(super) fn inline_reference(def: &str) -> Option<Reference<'_>> {
    let bytes = def.as_bytes();
    (0..bytes.len()).find_map(|at| {
        let keyword = bytes.get(at..at + "REFERENCES".len())?;
        if !keyword.eq_ignore_ascii_case(b"REFERENCES") {
            return None;
        }
        reference(def.get(at + keyword.len()..)?)
    })
}

/// `CONSTRAINT\s+\S+\s+` at the start of a definition, removed: what follows.
pub(super) fn after_constraint(def: &str) -> Option<&str> {
    let rest = skip_spaces1(strip_word(def, "CONSTRAINT")?)?;
    let end = rest.find(is_js_space)?;
    skip_spaces1(rest.get(end..)?)
}

/// What follows each `CREATE\s+TABLE` of a statement, in order.
fn after_create_table(statement: &str) -> impl Iterator<Item = &str> {
    let bytes = statement.as_bytes();
    (0..bytes.len()).filter_map(|at| {
        let keyword = bytes.get(at..at + "CREATE".len())?;
        if !keyword.eq_ignore_ascii_case(b"CREATE") {
            return None;
        }
        let rest = skip_spaces1(statement.get(at + keyword.len()..)?)?;
        strip_word(rest, "TABLE")
    })
}

/// `/CREATE\s+TABLE/i.test(statement)`.
pub(super) fn has_create_table(statement: &str) -> bool {
    after_create_table(statement).next().is_some()
}

/// `["'`]?(\w+)["'`]?\s*\(`: a table name, which may be quoted, then the
/// parenthesis. A quote is taken where there is one, since the name and the
/// parenthesis cannot start with it.
fn name_before_paren(text: &str) -> Option<&str> {
    let text = text.strip_prefix(['"', '\'', '`']).unwrap_or(text);
    let end = text.find(|c| !is_word(c)).unwrap_or(text.len());
    let (name, rest) = text.split_at_checked(end)?;
    let rest = rest.strip_prefix(['"', '\'', '`']).unwrap_or(rest);
    (!name.is_empty() && skip_spaces(rest).starts_with('(')).then_some(name)
}

/// `IF\s+NOT\s+EXISTS\s+`: the text after it.
fn after_if_not_exists(text: &str) -> Option<&str> {
    let rest = skip_spaces1(strip_word(text, "IF")?)?;
    let rest = skip_spaces1(strip_word(rest, "NOT")?)?;
    skip_spaces1(strip_word(rest, "EXISTS")?)
}

/// `CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?["'`]?(\w+)["'`]?\s*\(` found
/// anywhere in a statement: the table's name. Where the optional group fails
/// the name may be `IF`, so the text is read both ways, with the group first.
pub(super) fn create_table_name(statement: &str) -> Option<&str> {
    after_create_table(statement).find_map(|after| {
        let text = skip_spaces1(after)?;
        after_if_not_exists(text)
            .and_then(name_before_paren)
            .or_else(|| name_before_paren(text))
    })
}
