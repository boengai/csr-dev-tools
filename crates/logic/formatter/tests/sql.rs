//! The lines `sql::format` lays out, compared on its whole output. The quirks
//! pinned here are what React shows today; a split keeps them.

use logic_formatter::sql::format;

fn beautify(input: &str) -> String {
    format(input, "sql", 2)
}

#[test]
fn clauses_and_select_items_get_their_own_lines() {
    assert_eq!(
        beautify("select id, name from users where id = 1"),
        "SELECT\n  id,\n  name\nFROM\n  users\nWHERE\n  id = 1"
    );
}

#[test]
fn every_clause_starts_a_line() {
    for clause in [
        "INSERT INTO",
        "DELETE FROM",
        "GROUP BY",
        "ORDER BY",
        "LEFT OUTER JOIN",
        "RIGHT OUTER JOIN",
        "FULL OUTER JOIN",
        "INNER JOIN",
        "LEFT JOIN",
        "RIGHT JOIN",
        "FULL JOIN",
        "CROSS JOIN",
        "NATURAL JOIN",
        "UNION ALL",
        "CREATE TABLE",
        "ALTER TABLE",
        "DROP TABLE",
        "SELECT",
        "FROM",
        "WHERE",
        "HAVING",
        "LIMIT",
        "OFFSET",
        "SET",
        "VALUES",
        "UNION",
        "EXCEPT",
        "INTERSECT",
        "JOIN",
        "ON",
        "RETURNING",
        "WITH",
        "UPDATE",
    ] {
        let input = format!("set a {} b", clause.to_lowercase().replace(' ', " \n "));
        assert_eq!(beautify(&input), format!("SET\n  a\n{clause}\n  b"));
    }
}

#[test]
fn and_and_or_get_an_indented_line() {
    assert_eq!(
        beautify("where a=1 and b=2 or c"),
        "WHERE\n  a = 1\n  AND\n  b = 2\n  OR\n  c"
    );
    // They end a select list, so the comma after one does not break.
    assert_eq!(beautify("select a and b, c"), "SELECT\n  a\n  AND\n  b, c");
}

#[test]
fn only_a_whole_clause_is_one() {
    assert_eq!(
        beautify("set a group c left outer x"),
        "SET\n  a GROUP c LEFT OUTER x"
    );
    assert_eq!(beautify("set a order"), "SET\n  a ORDER");
    // A comment between the words keeps them apart.
    assert_eq!(
        beautify("set a union /* c */ all b"),
        "SET\n  a\nUNION\n  /* c */ ALL b"
    );
}

#[test]
fn only_a_select_list_breaks_at_its_commas() {
    assert_eq!(beautify("from a, b"), "FROM\n  a, b");
    assert_eq!(
        beautify("select f(a,b), c from d, e"),
        "SELECT\n  f(a, b),\n  c\nFROM\n  d, e"
    );
}

#[test]
fn nothing_inside_parentheses_starts_a_line() {
    assert_eq!(
        beautify("select count(*) from t where id in (select user_id from orders and x)"),
        "SELECT\n  COUNT(*)\nFROM\n  t\nWHERE\n  id IN(SELECT user_id FROM orders AND x)"
    );
    assert_eq!(beautify("values (1, (2)) set"), "VALUES\n  (1, (2))\nSET");
}

#[test]
fn a_parenthesis_right_after_a_clause_gets_the_new_line() {
    assert_eq!(beautify("select (a), b"), "SELECT\n  (a),\n  b");
}

#[test]
fn an_extra_closing_parenthesis_does_not_go_below_the_top_level() {
    assert_eq!(beautify("set a)) from b"), "SET\n  a))\nFROM\n  b");
    assert_eq!(beautify("set a) (from) b"), "SET\n  a)(FROM) b");
}

// A semicolon starts over without a new line.
#[test]
fn a_semicolon_runs_the_next_statement_onto_its_line() {
    assert_eq!(
        beautify("select a, b; select c, d"),
        "SELECT\n  a,\n  b;SELECT\n  c,\n  d"
    );
    assert_eq!(beautify("select; a, b"), "SELECT; a, b");
    assert_eq!(beautify("select a; b from c"), "SELECT\n  a; bFROM\n  c");
}

// Only a clause ends the "first clause" state, so what comes before it is not
// separated from it.
#[test]
fn a_first_clause_gets_no_new_line_before_it() {
    assert_eq!(beautify("x select y"), "xSELECT\n  y");
    assert_eq!(beautify("and select y"), "ANDSELECT\n  y");
}

#[test]
fn indents_by_the_width_it_is_given() {
    assert_eq!(
        format("select a, b where c and d", "sql", 4),
        "SELECT\n    a,\n    b\nWHERE\n    c\n    AND\n    d"
    );
    assert_eq!(
        format("select a, b where c and d", "sql", 0),
        "SELECT\na,\nb\nWHERE\nc\nAND\nd"
    );
}

#[test]
fn every_dialect_formats_the_same_way() {
    let input = "select * from `project.dataset.table` limit 10 returning id";
    let expected = "SELECT\n  *\nFROM\n  `project.dataset.table`\nLIMIT\n  10\nRETURNING\n  id";
    for dialect in ["sql", "mysql", "postgresql", "sqlite", "bigquery", "", "x"] {
        assert_eq!(format(input, dialect, 2), expected);
    }
}

#[test]
fn trims_the_result_and_returns_nothing_for_blank_input() {
    assert_eq!(beautify("and a"), "AND\n  a");
    assert_eq!(beautify(""), "");
    assert_eq!(beautify("   \n\t  "), "");
}

// The inputs of the crate's first tests and of React's `formatter.spec.ts`.
#[test]
fn formats_everyday_queries() {
    for (input, dialect, expected) in [
        (
            "select * from users limit 10",
            "mysql",
            "SELECT\n  *\nFROM\n  users\nLIMIT\n  10",
        ),
        (
            "select id from users where active = true",
            "sql",
            "SELECT\n  id\nFROM\n  users\nWHERE\n  active = TRUE",
        ),
        (
            "select id, name from users",
            "sql",
            "SELECT\n  id,\n  name\nFROM\n  users",
        ),
        (
            "select u.id, o.total from users u inner join orders o on u.id = o.user_id",
            "sql",
            "SELECT\n  u.id,\n  o.total\nFROM\n  users u\nINNER JOIN\n  orders o\nON\n  u.id = o.user_id",
        ),
        (
            "select status, count(*) from orders group by status order by status",
            "sql",
            "SELECT\n  status,\n  COUNT(*)\nFROM\n  orders\nGROUP BY\n  status\nORDER BY\n  status",
        ),
        (
            "select * from users where name = 'John Doe'",
            "sql",
            "SELECT\n  *\nFROM\n  users\nWHERE\n  name = 'John Doe'",
        ),
        (
            "select id from users returning id",
            "postgresql",
            "SELECT\n  id\nFROM\n  users\nRETURNING\n  id",
        ),
        (
            "select * from `project.dataset.table` limit 10",
            "bigquery",
            "SELECT\n  *\nFROM\n  `project.dataset.table`\nLIMIT\n  10",
        ),
        (
            "select * from users limit 10",
            "sqlite",
            "SELECT\n  *\nFROM\n  users\nLIMIT\n  10",
        ),
        (
            "select * from users where id in (select user_id from orders)",
            "sql",
            "SELECT\n  *\nFROM\n  users\nWHERE\n  id IN(SELECT user_id FROM orders)",
        ),
        (
            "select * from users where id = 1 and name = 'test' or active = true",
            "sql",
            "SELECT\n  *\nFROM\n  users\nWHERE\n  id = 1\n  AND\n  name = 'test'\n  OR\n  active = TRUE",
        ),
    ] {
        assert_eq!(format(input, dialect, 2), expected);
    }
}

// From #322: a line comment keeps the line break that ends it.
#[test]
fn a_line_comment_does_not_swallow_the_next_line() {
    assert_eq!(
        format("a = 1 -- note\nwhere_x = 2", "sql", 2),
        "a = 1 -- note\n  where_x = 2"
    );
    assert_eq!(
        format("select a -- c\nfrom t", "sql", 2),
        "SELECT\n  a -- c\nFROM\n  t"
    );
    assert_eq!(
        format("select a, -- c\nb from t", "sql", 2),
        "SELECT\n  a,\n  -- c\n  b\nFROM\n  t"
    );
    assert_eq!(
        format("select a from t where x = 1 -- c\nand y = 2", "sql", 2),
        "SELECT\n  a\nFROM\n  t\nWHERE\n  x = 1 -- c\n  AND\n  y = 2"
    );
    assert_eq!(
        format("select 1 -- c\r\n, 2", "sql", 2),
        "SELECT\n  1 -- c\n  ,\n  2"
    );
    assert_eq!(format("select 1 -- last", "sql", 2), "SELECT\n  1 -- last");
    assert_eq!(
        format("select f(a -- c\n) from t", "sql", 2),
        "SELECT\n  f(a -- c\n  )\nFROM\n  t"
    );
}
