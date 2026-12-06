//! The brackets of a column line: which pair counts, and what a line of only
//! brackets, or `null` and `not null` together, make of the column.

use super::read::{error_of, read};

#[test]
fn the_last_bracket_that_closes_the_line_holds_the_constraints() {
    let result = read("Table t {\n  a int [] [pk]\n  b int [x] [unique]\n}");
    // The brackets that count are the last ones; `[]` and `[x]` stay in the text before them.
    assert_eq!(result.errors.len(), 0);
    let first = &result.tables[0].columns[0].constraints;
    assert!(first.is_primary_key && !first.is_unique);
    let second = &result.tables[0].columns[1].constraints;
    assert!(second.is_unique && !second.is_primary_key);
}

#[test]
fn a_line_that_is_only_brackets_has_no_name_before_them() {
    let result = read("Table t {\n  [a b]\n  [pk]\n}");
    assert_eq!(
        result.errors,
        [
            error_of(2, "Unknown type \"b]\" for column \"[a\""),
            error_of(3, "Invalid column definition: \"[pk]\""),
        ]
    );
}

#[test]
fn not_null_after_null_makes_the_column_required_and_null_after_not_null_nullable() {
    let result = read("Table t {\n  a int [null, not null]\n  b int [not null, null]\n}");
    let flags: Vec<bool> = result.tables[0]
        .columns
        .iter()
        .map(|c| c.constraints.is_nullable)
        .collect();
    assert_eq!(flags, [false, true]);
}
