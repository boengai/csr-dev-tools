/// Index of the char that ends the statement starting at `from`: the first `{`, `;` or
/// `}` outside strings, comments and parentheses (`chars.len()` if there is none).
fn statement_end(chars: &[char], from: usize) -> usize {
    let len = chars.len();
    let mut i = from;
    let mut parens = 0usize;
    while i < len {
        let c = chars[i];
        match c {
            '\\' => i += 1,
            '"' | '\'' => {
                i += 1;
                while i < len && chars[i] != c {
                    if chars[i] == '\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            '/' if chars.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < len && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 1;
            }
            'u' | 'U' if starts_url(chars, i) => {
                // An unquoted url's text (`x/*y`) is not a comment.
                if let Some(end) = unquoted_url_end(chars, i) {
                    i = end;
                    continue;
                }
            }
            '(' => parens += 1,
            ')' => parens = parens.saturating_sub(1),
            '{' | ';' | '}' if parens == 0 => return i,
            _ => {}
        }
        i += 1;
    }
    len
}

/// Index past the `)` of an unquoted `url(` that opens at `i` (`chars[i..]` starts with
/// `url(`), or `None` when the argument is quoted - those go through the string path.
fn unquoted_url_end(chars: &[char], i: usize) -> Option<usize> {
    let mut j = i + 4;
    while j < chars.len() && chars[j].is_whitespace() {
        j += 1;
    }
    if matches!(chars.get(j), Some('"' | '\'')) {
        return None;
    }
    while j < chars.len() {
        match chars[j] {
            '\\' => j += 1,
            ')' => return Some(j + 1),
            _ => {}
        }
        j += 1;
    }
    Some(chars.len())
}

/// The paren depth that counts for a feature colon: 0 inside a `selector(...)` test.
fn feature_parens(parens: usize, selector_parens: usize) -> usize {
    if selector_parens > 0 && parens >= selector_parens {
        0
    } else {
        parens
    }
}

/// Whether `text` ends in the function name `selector` (the `@supports selector(...)` test).
fn ends_with_selector_name(text: &str) -> bool {
    let before = match text.len().checked_sub("selector".len()) {
        Some(at) if text.is_char_boundary(at) => (&text[..at], &text[at..]),
        _ => return false,
    };
    before.1.eq_ignore_ascii_case("selector")
        && !before
            .0
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

fn starts_url(chars: &[char], i: usize) -> bool {
    chars.len() >= i + 4
        && chars[i..i + 4]
            .iter()
            .map(|c| c.to_ascii_lowercase())
            .eq("url(".chars())
        && (i == 0
            || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '-' || chars[i - 1] == '_'))
}

pub fn format(input: &str, indent: u32, use_tabs: bool) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let indent_str: String = if use_tabs {
        "\t".to_string()
    } else {
        " ".repeat(indent as usize)
    };

    let mut result = String::with_capacity(input.len() * 2);
    let mut depth: usize = 0;
    let mut in_string: Option<char> = None;
    let mut in_comment = false;
    let mut in_line_start = true; // tracks if we're at the start of a line (for collapsing whitespace)

    // The current statement (what's since the last `{`, `}` or `;`) is an at-rule,
    // and how deep in parentheses we are in it.
    let mut stmt_started = false;
    let mut stmt_at_rule = false;
    let mut parens = 0usize;
    // The paren depth of an open `selector(` in this at-rule (0: none). Its colons are
    // pseudo-class colons, not feature colons.
    let mut selector_parens = 0usize;
    // A declaration's first colon has been spaced; later ones are part of the value.
    let mut decl_colon_seen = false;
    // `(end, is_selector)`: the statement that ends at `end` is a selector (`{` ends it).
    let mut statement_cache: Option<(usize, bool)> = None;
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;

    // Is the colon at `at` the one between a property and its value (or inside an
    // at-rule's parenthesised condition), as opposed to a pseudo-class/-element colon?
    let mut spaced_colon =
        |at: usize, stmt_at_rule: bool, parens: usize, decl_colon_seen: bool| -> bool {
            if stmt_at_rule {
                return parens > 0;
            }
            if decl_colon_seen {
                return false;
            }
            let (end, is_selector) = match statement_cache {
                Some((end, is_selector)) if at < end => (end, is_selector),
                _ => {
                    let end = statement_end(&chars, at + 1);
                    (end, chars.get(end) == Some(&'{'))
                }
            };
            statement_cache = Some((end, is_selector));
            !is_selector
        };

    while i < len {
        let c = chars[i];

        // Handle string literals
        if let Some(quote) = in_string {
            result.push(c);
            if c == '\\' && i + 1 < len {
                i += 1;
                result.push(chars[i]);
            } else if c == quote {
                in_string = None;
            }
            i += 1;
            continue;
        }

        // Check for comment start
        if c == '/' && i + 1 < len && chars[i + 1] == '*' {
            in_comment = true;
            i += 2;
            continue;
        }

        // Check for comment end
        if in_comment {
            if c == '*' && i + 1 < len && chars[i + 1] == '/' {
                in_comment = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }

        // String start
        if c == '"' || c == '\'' {
            in_string = Some(c);
            in_line_start = false;
            stmt_started = true;
            result.push(c);
            i += 1;
            continue;
        }

        // Whitespace collapsing
        if c.is_whitespace() {
            i += 1;
            // Skip all contiguous whitespace
            while i < len && chars[i].is_whitespace() {
                i += 1;
            }
            // Only emit a single space if we're not at line start and not before/after structural chars
            if !in_line_start && !result.is_empty() && !result.ends_with(char::is_whitespace) {
                // Peek at next char - don't emit space before { } ; or a property's colon
                if i < len {
                    let next = chars[i];
                    let before_colon = next == ':'
                        && spaced_colon(
                            i,
                            stmt_at_rule,
                            feature_parens(parens, selector_parens),
                            decl_colon_seen,
                        );
                    if next != '{' && next != '}' && next != ';' && !before_colon {
                        result.push(' ');
                    }
                }
            }
            continue;
        }

        in_line_start = false;

        // An unquoted url( ... ) is one token: it can hold `:`, `;` and `//`
        if starts_url(&chars, i) {
            if let Some(end) = unquoted_url_end(&chars, i) {
                stmt_started = true;
                result.extend(&chars[i..end]);
                i = end;
                continue;
            }
        }

        if !stmt_started {
            stmt_started = true;
            stmt_at_rule = c == '@';
        }

        match c {
            '{' => {
                // Trim trailing whitespace from result before emitting
                let trimmed_len = result.trim_end().len();
                result.truncate(trimmed_len);
                depth += 1;
                result.push_str(" {\n");
                for _ in 0..depth {
                    result.push_str(&indent_str);
                }
                in_line_start = true;
                stmt_started = false;
                decl_colon_seen = false;
                parens = 0;
                selector_parens = 0;
            }
            '}' => {
                // Trim trailing whitespace
                let trimmed_len = result.trim_end().len();
                result.truncate(trimmed_len);
                if depth > 0 {
                    depth -= 1;
                }
                result.push('\n');
                for _ in 0..depth {
                    result.push_str(&indent_str);
                }
                result.push_str("}\n");
                if depth > 0 {
                    for _ in 0..depth {
                        result.push_str(&indent_str);
                    }
                }
                in_line_start = true;
                stmt_started = false;
                decl_colon_seen = false;
                parens = 0;
                selector_parens = 0;
            }
            ';' => {
                result.push_str(";\n");
                for _ in 0..depth {
                    result.push_str(&indent_str);
                }
                in_line_start = true;
                stmt_started = false;
                decl_colon_seen = false;
                parens = 0;
                selector_parens = 0;
            }
            ':' => {
                if spaced_colon(
                    i,
                    stmt_at_rule,
                    feature_parens(parens, selector_parens),
                    decl_colon_seen,
                ) {
                    // Property context: emit ": " (the whitespace after it is skipped)
                    result.push_str(": ");
                    decl_colon_seen = true;
                    while i + 1 < len && chars[i + 1].is_whitespace() {
                        i += 1;
                    }
                } else {
                    result.push(':');
                }
            }
            '(' => {
                parens += 1;
                if selector_parens == 0 && ends_with_selector_name(&result) {
                    selector_parens = parens;
                }
                result.push(c);
            }
            ')' => {
                parens = parens.saturating_sub(1);
                if parens < selector_parens {
                    selector_parens = 0;
                }
                result.push(c);
            }
            _ => {
                result.push(c);
            }
        }

        i += 1;
    }

    // Trim trailing whitespace/newlines, then add final newline
    let trimmed = result.trim_end();
    if trimmed.is_empty() {
        String::new()
    } else {
        let mut final_result = trimmed.to_string();
        final_result.push('\n');
        final_result
    }
}

pub fn minify(input: &str) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut result = String::with_capacity(len);
    let mut i = 0;
    let mut in_string: Option<char> = None;
    // The last thing written is a `;` outside any string (so a `}` may drop it).
    let mut last_is_semicolon = false;

    while i < len {
        let c = chars[i];

        // Handle string literals - preserve them exactly
        if let Some(quote) = in_string {
            result.push(c);
            if c == '\\' && i + 1 < len {
                i += 1;
                result.push(chars[i]);
            } else if c == quote {
                in_string = None;
            }
            i += 1;
            continue;
        }

        // Strip /* */ comments (an unterminated one runs to the end)
        if c == '/' && i + 1 < len && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < len && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = if i + 1 < len { i + 2 } else { len };
            continue;
        }

        // String start
        if c == '"' || c == '\'' {
            in_string = Some(c);
            result.push(c);
            last_is_semicolon = false;
            i += 1;
            continue;
        }

        // Collapse whitespace
        if c.is_whitespace() {
            i += 1;
            while i < len && chars[i].is_whitespace() {
                i += 1;
            }
            // Only emit space if needed (not around structural chars)
            if !result.is_empty() && i < len {
                let last = result.chars().last().unwrap();
                let next = chars[i];
                let structural = ['{', '}', ':', ';', ','];
                if !structural.contains(&last) && !structural.contains(&next) {
                    result.push(' ');
                    last_is_semicolon = false;
                }
            }
            continue;
        }

        match c {
            // Remove a trailing ; before }
            '}' => {
                if last_is_semicolon {
                    result.pop();
                }
                result.push('}');
                last_is_semicolon = false;
            }
            ';' => {
                result.push(';');
                last_is_semicolon = true;
            }
            // An escaped char is never structural
            '\\' if i + 1 < len => {
                result.push(c);
                i += 1;
                result.push(chars[i]);
                last_is_semicolon = false;
            }
            _ => {
                result.push(c);
                last_is_semicolon = false;
            }
        }
        i += 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_basic() {
        let result = format("body{color:red;margin:0}", 2, false);
        assert!(
            result.contains("  color: red;"),
            "Expected '  color: red;' in:\n{}",
            result
        );
    }

    #[test]
    fn test_format_indent_4() {
        let result = format("body{color:red}", 4, false);
        assert!(
            result.contains("    color: red"),
            "Expected '    color: red' in:\n{}",
            result
        );
    }

    #[test]
    fn test_format_empty() {
        assert_eq!(format("", 2, false), "");
    }

    #[test]
    fn test_minify_basic() {
        let result = minify("body {\n  color: red;\n  margin: 0;\n}");
        assert_eq!(result, "body{color:red;margin:0}");
    }

    #[test]
    fn test_minify_strips_comments() {
        let result = minify("/* comment */body { color: red; }");
        assert!(
            !result.contains("comment"),
            "Should not contain 'comment', got: {}",
            result
        );
    }

    #[test]
    fn test_minify_empty() {
        assert_eq!(minify(""), "");
    }

    #[test]
    fn test_minify_preserves_string_with_braces() {
        let result = minify(".foo { content: \"hello { world }\"; }");
        assert!(
            result.contains("\"hello { world }\""),
            "Should contain '\"hello {{ world }}\"', got: {}",
            result
        );
    }

    #[test]
    fn test_minify_preserves_url_string() {
        let result = minify(".bar { background: url(\"data:image/svg+xml;base64,abc\"); }");
        assert!(
            result.contains("\"data:image/svg+xml;base64,abc\""),
            "Should contain URL string, got: {}",
            result
        );
    }

    // --- #322 items 5 and 6 ---

    #[test]
    fn format_keeps_pseudo_class_selectors_whole() {
        assert_eq!(format("a:hover{b:c}", 2, false), "a:hover {\n  b: c\n}\n");
        assert_eq!(
            format("a::before{b:c}", 2, false),
            "a::before {\n  b: c\n}\n"
        );
        assert_eq!(
            format("a:not(:hover) , li:nth-child(2n+1){b:c}", 2, false),
            "a:not(:hover) , li:nth-child(2n+1) {\n  b: c\n}\n"
        );
    }

    #[test]
    fn format_keeps_the_space_before_a_descendant_pseudo_class() {
        assert_eq!(format("a :hover{b:c}", 2, false), "a :hover {\n  b: c\n}\n");
    }

    #[test]
    fn format_supports_selector_function_keeps_pseudo_class_colons() {
        assert_eq!(
            format("@supports selector(a:hover){b{c:d}}", 2, false),
            "@supports selector(a:hover) {\n  b {\n    c: d\n  }\n}\n"
        );
        // a feature colon next to a selector() test is still spaced
        assert_eq!(
            format(
                "@supports (a:b) and selector(c:focus-within){d{e:f}}",
                2,
                false
            ),
            "@supports (a: b) and selector(c:focus-within) {\n  d {\n    e: f\n  }\n}\n"
        );
    }

    #[test]
    fn format_nested_rule_selector_is_not_a_declaration() {
        assert_eq!(
            format("a{&:hover{x:y}z:w}", 2, false),
            "a {\n  &:hover {\n    x: y\n  }\n  z: w\n}\n"
        );
    }

    #[test]
    fn format_declarations_still_get_a_space_after_the_colon() {
        assert_eq!(
            format("a{b:c;d : e}", 2, false),
            "a {\n  b: c;\n  d: e\n}\n"
        );
        assert_eq!(
            format("color:red;margin:0", 2, false),
            "color: red;\nmargin: 0\n"
        );
        assert_eq!(format("a{b: c}", 2, false), "a {\n  b: c\n}\n");
    }

    #[test]
    fn format_at_rule_feature_colon_and_pseudo_in_body() {
        assert_eq!(
            format("@media (min-width:100px){a:hover{b:c}}", 2, false),
            "@media (min-width: 100px) {\n  a:hover {\n    b: c\n  }\n}\n"
        );
    }

    #[test]
    fn format_only_the_first_colon_of_a_declaration_is_spaced() {
        assert_eq!(
            format("a{filter:progid:DX.Foo(x=1)}", 2, false),
            "a {\n  filter: progid:DX.Foo(x=1)\n}\n"
        );
    }

    #[test]
    fn format_unquoted_url_is_kept_whole() {
        assert_eq!(
            format("a{background:url(http://x/y.png);b:c}", 2, false),
            "a {\n  background: url(http://x/y.png);\n  b: c\n}\n"
        );
        assert_eq!(
            format("a{background:URL( data:image/png;base64,AA== )}", 2, false),
            "a {\n  background: URL( data:image/png;base64,AA== )\n}\n"
        );
    }

    #[test]
    fn minify_keeps_semicolon_brace_inside_strings() {
        assert_eq!(minify("a{content:\";}\"}"), "a{content:\";}\"}");
        assert_eq!(minify("a{content:\";}\";}"), "a{content:\";}\"}");
        assert_eq!(minify("a { content: '; }' ; }"), "a{content:'; }'}");
    }

    #[test]
    fn minify_still_drops_the_last_semicolon() {
        assert_eq!(minify("a{b:c;d:e;}"), "a{b:c;d:e}");
        assert_eq!(minify("a{b:c; /* x */ }"), "a{b:c}");
        assert_eq!(minify("a{b:c\\;}"), "a{b:c\\;}");
    }

    #[test]
    fn minify_unterminated_comment_is_dropped_whole() {
        assert_eq!(minify("a{b:c}/*abc"), "a{b:c}");
        assert_eq!(minify("a{b:c}/*"), "a{b:c}");
    }

    #[test]
    fn format_unquoted_url_with_comment_opener_does_not_hide_later_selectors() {
        assert_eq!(
            format("a{background:url(x/*y)}b:hover{c:d}", 2, false),
            "a {\n  background: url(x/*y)\n}\nb:hover {\n  c: d\n}\n"
        );
    }
}
