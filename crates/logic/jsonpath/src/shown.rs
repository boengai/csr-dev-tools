//! The output's rows, and what Copy all takes of them.

/// One row of the output.
#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    /// Where the match is, as `$['store']['book'][0]`.
    pub label: String,
    /// The match as JSON indented by two, and empty for a value with no JSON.
    pub value: String,
    /// Whether the row has a Copy: the "No matches" row has none.
    pub copy: bool,
}

/// What the output shows.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// None is the empty state.
    pub rows: Vec<Row>,
    /// Every match's value in one JSON array, and empty when there is none to
    /// take.
    pub copy_all: String,
}

/// What `matches`, each a path and its value's JSON, show for `expression`,
/// which is trimmed. A blank one shows nothing, and one that matched nothing
/// says so.
pub fn shown(
    expression: &str,
    matches: impl IntoIterator<Item = (String, Option<String>)>,
) -> Shown {
    if expression.is_empty() {
        return Shown::default();
    }
    let rows: Vec<Row> = matches
        .into_iter()
        .map(|(label, json)| Row {
            label,
            value: json.unwrap_or_default(),
            copy: true,
        })
        .collect();
    if rows.is_empty() {
        return Shown {
            rows: vec![Row {
                label: "No matches".to_owned(),
                value: format!("{expression} matched nothing in this JSON"),
                copy: false,
            }],
            copy_all: String::new(),
        };
    }
    Shown {
        copy_all: array_of(&rows),
        rows,
    }
}

/// The values in one array, as `JSON.stringify(values, null, 2)` writes it:
/// each value, already indented by two, one step further in. A line break in a
/// JSON string is escaped, so every one here is between tokens.
fn array_of(rows: &[Row]) -> String {
    let values: Vec<String> = rows
        .iter()
        .filter(|row| !row.value.is_empty())
        .map(|row| format!("  {}", row.value.replace('\n', "\n  ")))
        .collect();
    if values.is_empty() {
        return String::new();
    }
    format!("[\n{}\n]", values.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(path: &str, json: Option<&str>) -> (String, Option<String>) {
        (path.to_owned(), json.map(str::to_owned))
    }

    fn row(label: &str, value: &str, copy: bool) -> Row {
        Row {
            label: label.to_owned(),
            value: value.to_owned(),
            copy,
        }
    }

    #[test]
    fn each_match_is_a_row_of_its_path_and_its_json() {
        let shown = shown(
            "$.a[*]",
            [
                found("$['a'][0]", Some("1")),
                found("$['a'][1]", Some("\"x\"")),
            ],
        );
        assert_eq!(
            shown.rows,
            [row("$['a'][0]", "1", true), row("$['a'][1]", "\"x\"", true)]
        );
        assert_eq!(shown.copy_all, "[\n  1,\n  \"x\"\n]");
    }

    #[test]
    fn copy_all_indents_a_block_one_step_further() {
        let json = "{\n  \"a\": [\n    1\n  ],\n  \"b\": {}\n}";
        let shown = shown("$", [found("$", Some(json)), found("$", Some("null"))]);
        assert_eq!(
            shown.copy_all,
            "[\n  {\n    \"a\": [\n      1\n    ],\n    \"b\": {}\n  },\n  null\n]"
        );
        assert_eq!(shown.rows[0].value, json, "the row keeps its own indent");
    }

    #[test]
    fn a_value_with_no_json_is_a_row_that_copy_all_leaves_out() {
        let some = shown("$.a", [found("$['a']", None), found("$['b']", Some("1"))]);
        assert_eq!(some.rows[0], row("$['a']", "", true));
        assert_eq!(some.copy_all, "[\n  1\n]");
        let none = shown("$.a", [found("$['a']", None)]);
        assert_eq!(none.copy_all, "");
    }

    #[test]
    fn no_match_says_which_expression_matched_nothing() {
        let shown = shown("$.nothing", []);
        assert_eq!(
            shown.rows,
            [row(
                "No matches",
                "$.nothing matched nothing in this JSON",
                false
            )]
        );
        assert_eq!(shown.copy_all, "");
    }

    #[test]
    fn a_blank_expression_shows_nothing() {
        assert_eq!(shown("", []), Shown::default());
    }
}
