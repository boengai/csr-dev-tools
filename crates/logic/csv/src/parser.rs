//! RFC 4180 state machines: splitting CSV into rows, and checking its quotes.

/// Error message for input that ends inside a quoted field.
pub(crate) const UNTERMINATED_QUOTE_ERROR: &str = "Unterminated quoted field";

/// Parse CSV text into a vector of rows, each row being a vector of field
/// strings, and report whether the input ended while still inside a quoted
/// field. In that case the last field swallowed the rest of the input, so a
/// caller that must not lose data can reject it from this single pass instead
/// of scanning the input a second time with `validate_csv`.
pub(crate) fn parse_csv_rows_checked(input: &str) -> (Vec<Vec<String>>, bool) {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut current_row: Vec<String> = Vec::new();
    let mut current_field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch != '"' {
                current_field.push(ch);
            } else if chars.next_if_eq(&'"').is_some() {
                current_field.push('"');
            } else {
                in_quotes = false;
            }
        } else if ch == '"' && current_field.is_empty() {
            in_quotes = true;
        } else if ch == ',' {
            current_row.push(std::mem::take(&mut current_field));
        } else if ch == '\n' || (ch == '\r' && chars.next_if_eq(&'\n').is_some()) {
            current_row.push(std::mem::take(&mut current_field));
            rows.push(std::mem::take(&mut current_row));
        } else {
            current_field.push(ch);
        }
    }

    current_row.push(current_field);
    if current_row.len() > 1 || !current_row[0].is_empty() {
        rows.push(current_row);
    }

    (rows, in_quotes)
}

/// Validate CSV syntax. Returns None if valid, or an error message string.
pub fn validate_csv(input: &str) -> Option<String> {
    if input.trim().is_empty() {
        return Some("Empty input".to_string());
    }

    let mut in_quotes = false;
    let mut field_start = true;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            // A doubled quote is consumed whole and keeps the field open.
            if ch == '"' && chars.next_if_eq(&'"').is_none() {
                in_quotes = false;
            }
        } else if ch == '"' && field_start {
            in_quotes = true;
            field_start = false;
        } else {
            field_start = ch == ',' || ch == '\n';
        }
    }

    in_quotes.then(|| UNTERMINATED_QUOTE_ERROR.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNTERMINATED: &str = "Unterminated quoted field";

    fn parse_csv_rows(input: &str) -> Vec<Vec<String>> {
        parse_csv_rows_checked(input).0
    }

    fn assert_rows(cases: &[(&str, &[&[&str]])]) {
        for (input, expected) in cases {
            assert_eq!(parse_csv_rows(input), *expected, "{input:?}");
        }
    }

    #[test]
    fn rows_split_on_commas_and_line_endings() {
        assert_rows(&[
            ("", &[]),
            ("a", &[&["a"]]),
            ("a,b\nc,d", &[&["a", "b"], &["c", "d"]]),
            ("a\r\nb", &[&["a"], &["b"]]),
            ("a\n", &[&["a"]]),
            ("a\r\n", &[&["a"]]),
            ("\n", &[&[""]]),
            ("a\n\nb", &[&["a"], &[""], &["b"]]),
            ("a\n\n", &[&["a"], &[""]]),
            ("a,", &[&["a", ""]]),
            (",", &[&["", ""]]),
            (",a", &[&["", "a"]]),
            ("a,\nb", &[&["a", ""], &["b"]]),
        ]);
    }

    #[test]
    fn a_carriage_return_alone_is_text() {
        assert_rows(&[
            ("a\rb", &[&["a\rb"]]),
            ("a\r", &[&["a\r"]]),
            ("\r\r\n", &[&["\r"]]),
            ("a\r,b", &[&["a\r", "b"]]),
        ]);
    }

    #[test]
    fn a_quoted_field_keeps_separators_and_doubled_quotes() {
        assert_rows(&[
            ("\"a,\r\nb\",c", &[&["a,\r\nb", "c"]]),
            ("\"a\"\"b\"", &[&["a\"b"]]),
            ("\"\"\"\",x", &[&["\"", "x"]]),
            ("a,\"\"", &[&["a", ""]]),
            ("\"ab", &[&["ab"]]),
            ("\"é🎉\"\n日", &[&["é🎉"], &["日"]]),
        ]);
    }

    #[test]
    fn a_quote_inside_a_field_is_text() {
        assert_rows(&[
            ("a\"b", &[&["a\"b"]]),
            ("a\"\"b", &[&["a\"\"b"]]),
            (" \"a\"", &[&[" \"a\""]]),
            ("\"a\"b\"", &[&["ab\""]]),
            ("\"\"a\"", &[&["a\""]]),
        ]);
    }

    // A last line that is one empty field is no row, quoted or not.
    #[test]
    fn a_last_line_of_one_empty_field_is_dropped() {
        assert_rows(&[
            ("\"\"", &[]),
            ("a\n\"\"", &[&["a"]]),
            ("a\n\"\"\n", &[&["a"], &[""]]),
        ]);
    }

    #[test]
    fn checked_reports_unterminated_quote() {
        let (rows, unterminated) = parse_csv_rows_checked("a\n\"b");
        assert!(unterminated);
        assert_eq!(rows, vec![vec!["a".to_string()], vec!["b".to_string()]]);
    }

    #[test]
    fn checked_reports_unterminated_quote_after_escaped_quote() {
        let (_, unterminated) = parse_csv_rows_checked("\"a\"\"b");
        assert!(unterminated);
    }

    #[test]
    fn checked_does_not_flag_terminated_quote_at_eof() {
        let (rows, unterminated) = parse_csv_rows_checked("a\n\"b\"");
        assert!(!unterminated);
        assert_eq!(rows, vec![vec!["a".to_string()], vec!["b".to_string()]]);
    }

    #[test]
    fn checked_does_not_flag_mid_field_quote() {
        let (_, unterminated) = parse_csv_rows_checked("a\nfoo\"bar");
        assert!(!unterminated);
    }

    #[test]
    fn validate_csv_valid() {
        assert_eq!(validate_csv("name,age\nAlice,30"), None);
    }

    #[test]
    fn validate_csv_empty() {
        assert_eq!(validate_csv("").unwrap(), "Empty input");
    }

    #[test]
    fn validate_csv_whitespace() {
        assert_eq!(validate_csv("   ").unwrap(), "Empty input");
        assert_eq!(validate_csv("\r\n\t\u{a0}").unwrap(), "Empty input");
    }

    #[test]
    fn validate_csv_unterminated() {
        assert_eq!(validate_csv("name\n\"Alice").unwrap(), UNTERMINATED);
    }

    #[test]
    fn validate_csv_mid_field_quotes() {
        assert_eq!(validate_csv("name\nfoo\"bar"), None);
    }

    #[test]
    fn a_quote_opens_a_field_only_at_its_start() {
        for input in ["\"", "a,\"", "a\n\"", "a\r\n\"", ",\"b"] {
            assert_eq!(
                validate_csv(input).as_deref(),
                Some(UNTERMINATED),
                "{input:?}"
            );
        }
        for input in ["a\"", "a\r\"", " \"", "\"a\"b\"", "\"a\" \"", "\"\" \""] {
            assert_eq!(validate_csv(input), None, "{input:?}");
        }
    }

    #[test]
    fn doubled_quotes_do_not_close_a_field() {
        for input in ["\"\"\"", "\"a\"\"", "\"a\"\",", "\"a\",\""] {
            assert_eq!(
                validate_csv(input).as_deref(),
                Some(UNTERMINATED),
                "{input:?}"
            );
        }
        for input in ["\"\"", "\"\"\"\"", "\"a\"\"\"", "\"a\"\"b\"", "\"a\",\"b\""] {
            assert_eq!(validate_csv(input), None, "{input:?}");
        }
    }
}
