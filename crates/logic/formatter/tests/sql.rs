//! `sql::format`, compared on its whole output. The quirks pinned here are what
//! React shows today; a split keeps them.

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
fn keywords_are_uppercased_and_other_words_are_kept() {
    assert_eq!(
        beautify("set Active = True nulls Last @Var #Tmp $1 a_Select selects Café Ünion"),
        "SET\n  Active = TRUE NULLS LAST @Var #Tmp $1 a_Select selects Café Ünion"
    );
    // A long s uppercases to `S`.
    assert_eq!(beautify("\u{17f}elect a"), "SELECT\n  a");
}

#[test]
fn string_literals_are_kept_whole() {
    assert_eq!(
        beautify("set 'John  Doe' 'it''s (select; from' '' '''' x"),
        "SET\n  'John  Doe' 'it''s (select; from' '' '''' x"
    );
    assert_eq!(beautify("set 'a, from "), "SET\n  'a, from");
    assert_eq!(beautify("set 'a'', b"), "SET\n  'a'', b");
    assert_eq!(beautify("set 'a\\' from"), "SET\n  'a\\'\nFROM");
}

#[test]
fn quoted_identifiers_are_kept_whole() {
    assert_eq!(
        beautify("set \"From, x\" `and  (` y"),
        "SET\n  \"From, x\" `and  (` y"
    );
    assert_eq!(beautify("set \"a, from"), "SET\n  \"a, from");
    assert_eq!(beautify("set `a, from"), "SET\n  `a, from");
    assert_eq!(beautify("set \"\"a``b"), "SET\n  \"\" a `` b");
}

#[test]
fn numbers_end_at_the_first_other_character() {
    assert_eq!(
        beautify("set 10 1.2.3 .5 1x a1 x .y 7."),
        "SET\n  10 1.2.3 .5 1 x a1 x.y 7."
    );
    // Only ASCII digits are numbers; others read as words.
    assert_eq!(beautify("set \u{663}a 3a"), "SET\n  \u{663}a 3 a");
}

#[test]
fn a_dot_joins_what_is_on_both_sides() {
    assert_eq!(beautify("set u . id, s.t.* ."), "SET\n  u.id, s.t.*.");
    assert_eq!(beautify("."), ".");
    assert_eq!(beautify("set u..v ..5"), "SET\n  u..v..5");
}

#[test]
fn operators_are_spaced() {
    assert_eq!(
        beautify("set a<=b>=c!=d==e<>f||g<h>i+j-k/l=m|n&o^p~q%r!s?t:u"),
        "SET\n  a <= b >= c != d == e <> f || g < h > i + j - k / l = m | n & o ^ p ~ q % r ! s ? t : u"
    );
    assert_eq!(
        beautify("set a<<b>>c&&d+=e*=f!"),
        "SET\n  a < < b > > c & & d + = e * = f !"
    );
}

// A line comment keeps its text but not its newline, so what follows on the
// next line is commented out unless it is a clause.
#[test]
fn line_comments_end_at_the_newline() {
    assert_eq!(
        beautify("select a -- note, x\nfrom t"),
        "SELECT\n  a -- note, x\nFROM\n  t"
    );
    assert_eq!(beautify("set a -- c\nb"), "SET\n  a -- c b");
    assert_eq!(beautify("-- c\nselect a"), "-- cSELECT\n  a");
    assert_eq!(beautify("set 1 - 2 -"), "SET\n  1 - 2 -");
    assert_eq!(beautify("set a --"), "SET\n  a --");
}

#[test]
fn block_comments_are_kept_whole() {
    assert_eq!(
        beautify("set /* from;  ( */ a /**/ b /*/ c */ d"),
        "SET\n  /* from;  ( */ a /**/ b /*/ c */ d"
    );
    assert_eq!(beautify("set 1 / 2 /"), "SET\n  1 / 2 /");
}

#[test]
fn a_block_comment_that_never_closes_leaves_its_last_character_out() {
    assert_eq!(beautify("set /*abc"), "SET\n  /*ab c");
    assert_eq!(beautify("set /*from where"), "SET\n  /*from wher e");
    assert_eq!(beautify("set /*a"), "SET\n  /* a");
    assert_eq!(beautify("set /*"), "SET\n  /*");
    assert_eq!(beautify("set /*a*"), "SET\n  /*a *");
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
