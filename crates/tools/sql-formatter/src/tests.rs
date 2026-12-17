//! What `main`'s `SqlFormatter.tsx`, `formatter.spec.ts` and the journeys do
//! with the source, through the Tool's own `compute`.

use ui::shells::transformer::Stored;

use super::fields::Dialect;
use super::*;

mod javascript;
mod saved;

/// What the Dialect and Indent selects hold, as the shell saves them.
fn picks(dialect: &str, indent: &str) -> String {
    Picks::encode(&[dialect, indent])
}

/// The query as the Tool opens: the standard dialect, two spaces.
fn laid_out(query: &str) -> String {
    format(query, &picks("sql", "2"))
}

/// `formatter.spec.ts` › formatSql › should format a simple SELECT.
#[test]
fn a_simple_select_is_laid_out() {
    let result = laid_out("select id, name from users where id = 1");
    assert!(result.contains("SELECT"));
    assert!(result.contains("FROM"));
    assert!(result.contains("WHERE"));
    assert_eq!(
        result,
        "SELECT\n  id,\n  name\nFROM\n  users\nWHERE\n  id = 1"
    );
}

/// `formatter.spec.ts` › formatSql › should support different dialects.
#[test]
fn a_dialect_formats_the_query() {
    for dialect in ["sql", "postgresql", "mysql", "sqlite", "bigquery"] {
        let result = format("select * from users limit 10", &picks(dialect, "2"));
        assert!(result.contains("SELECT"), "{dialect}");
        assert_eq!(
            result, "SELECT\n  *\nFROM\n  users\nLIMIT\n  10",
            "{dialect}"
        );
    }
}

/// `formatter.spec.ts` › formatSql › should return empty string for empty
/// input. The shell shows the empty state for a source that is blank to
/// JavaScript's `trim`; the logic answers `""` as `main` does.
#[test]
fn an_empty_source_is_an_empty_output() {
    assert_eq!(laid_out(""), "");
    assert_eq!(laid_out("   "), "");
    assert_eq!(laid_out(" \n\t"), "");
}

/// `formatter.spec.ts` › formatSql › should keep a line comment from swallowing
/// the next line.
#[test]
fn a_line_comment_does_not_swallow_the_next_line() {
    assert_eq!(
        laid_out("a = 1 -- note\nwhere_x = 2"),
        "a = 1 -- note\n  where_x = 2"
    );
}

/// `formatter.spec.ts` › formatSql › should keep an unterminated block comment
/// in one piece.
#[test]
fn an_unterminated_block_comment_stays_in_one_piece() {
    assert_eq!(laid_out("select /*abc"), "SELECT\n  /*abc");
}

/// `formatter.spec.ts` › formatSql › should keep a bare carriage return inside
/// a line comment.
#[test]
fn a_bare_carriage_return_stays_in_a_line_comment() {
    assert_eq!(
        laid_out("select 1 -- note\r+ 2"),
        "SELECT\n  1 -- note\r+ 2"
    );
}

/// `e2e/code-tools-extended.spec.ts` › SQL Formatter › formats SQL input, and
/// › formats SQL with dialect change (`select * from users limit 10` under
/// PostgreSQL).
#[test]
fn the_journeys_inputs_format() {
    assert_eq!(
        laid_out("SELECT id,name FROM users WHERE active=1 ORDER BY name"),
        "SELECT\n  id,\n  name\nFROM\n  users\nWHERE\n  active = 1\nORDER BY\n  name"
    );
    assert_eq!(
        format("select * from users limit 10", &picks("postgresql", "2")),
        "SELECT\n  *\nFROM\n  users\nLIMIT\n  10"
    );
}

/// The Indent select has 2 spaces and 4 spaces: the width is the one it holds.
#[test]
fn the_indent_select_sets_the_width() {
    assert_eq!(
        format("select a from t", &picks("sql", "4")),
        "SELECT\n    a\nFROM\n    t"
    );
    assert_eq!(
        format("select a from t", &picks("sql", "2")),
        "SELECT\n  a\nFROM\n  t"
    );
}

/// A saved indent the select does not list (`main` takes `Number(value)`) is
/// the width it holds, and one that is no number is two spaces.
#[test]
fn an_unlisted_indent_is_its_own_width_and_no_number_is_two() {
    assert_eq!(format("select a", &picks("sql", "3")), "SELECT\n   a");
    assert_eq!(format("select a", &picks("sql", "0")), "SELECT\na");
    assert_eq!(format("select a", &picks("sql", "zz")), "SELECT\n  a");
    assert_eq!(format("select a", ""), "SELECT\n  a");
}

/// The selects are `main`'s, in its order and with its labels: the Dialect
/// select opens on the standard dialect, and the Indent select on two spaces.
#[test]
fn the_selects_are_mains_and_open_where_main_does() {
    let labels: Vec<_> = SELECTS.iter().map(|select| select.label).collect();
    assert_eq!(labels, ["Dialect", "Indent"]);
    let options = |at: usize| -> Vec<(&str, &str)> {
        SELECTS[at]
            .options
            .iter()
            .map(|choice| (choice.value, choice.label))
            .collect()
    };
    assert_eq!(
        options(0),
        [
            ("sql", "Standard SQL"),
            ("postgresql", "PostgreSQL"),
            ("mysql", "MySQL"),
            ("sqlite", "SQLite"),
            ("bigquery", "BigQuery"),
        ]
    );
    assert_eq!(options(1), [("2", "2 spaces"), ("4", "4 spaces")]);
    assert_eq!((SELECTS[0].initial, SELECTS[1].initial), ("sql", "2"));
    assert!(SELECTS.iter().all(|select| select.only_while.is_none()));
}

/// Each option of the Dialect select is a dialect the saved fields know, and
/// the other way round, so a pick is saved as it is picked.
#[test]
fn each_dialect_option_is_a_saved_dialect() {
    let values: Vec<_> = SELECTS[0].options.iter().map(|o| o.value).collect();
    for value in &values {
        assert_eq!(Dialect::from_key(value).map(Dialect::key), Some(*value));
    }
    assert_eq!(values.len(), 5);
    assert_eq!(Dialect::from_key("zzz"), None);
    assert_eq!(
        Fields::of("x", &picks(values[2], "4")).restored().1,
        Some(picks("mysql", "4"))
    );
}

/// The entry runs `COMPUTE`: it lays the query out with the indent the select
/// says, and never fails.
#[test]
fn the_entry_formats_as_the_selects_say() {
    assert_eq!(
        COMPUTE("select a from t", &picks("mysql", "4")),
        Ok("SELECT\n    a\nFROM\n    t".to_owned())
    );
}

/// Query text is text to the Tool, never a page: what it makes of a script, an
/// event handler or a frame is more text, and the code field shows it as text.
#[test]
fn markup_in_a_query_is_only_text() {
    let attack = "select '<img src=x onerror=alert(1)>', \"<script>alert(2)</script>\" from t -- <iframe src=javascript:alert(3)>";
    let out = laid_out(attack);
    assert!(out.contains("<img src=x onerror=alert(1)>"));
    assert!(out.contains("<script>alert(2)</script>"));
    assert!(out.contains("javascript:alert(3)"));
}

/// A source that nests or repeats far deeper than a line is read stays linear:
/// the layout keeps no per-level indentation, so the output grows with the
/// input and not with its depth.
#[test]
fn a_deep_source_makes_bounded_output() {
    let deep = format!("select {}a{}", "(".repeat(50_000), ")".repeat(50_000));
    assert!(laid_out(&deep).len() < 2 * deep.len());
    let wide = "select a, ".repeat(20_000);
    assert!(laid_out(&wide).len() < 4 * wide.len());
    let broken = "and ".repeat(20_000);
    assert!(laid_out(&broken).len() < 4 * broken.len());
}

#[test]
fn the_entry_returns_the_transformer_shells_view() {
    assert!(SqlFormatterEntry(()).into_element().is_ok());
}
