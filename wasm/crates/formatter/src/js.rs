fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// Index just past the `'` or `"` string that opens at `start` (or the end of input).
fn string_end(chars: &[char], start: usize) -> usize {
    let quote = chars[start];
    let mut i = start + 1;
    while i < chars.len() {
        if chars[i] == '\\' {
            i += 2;
        } else if chars[i] == quote {
            return i + 1;
        } else {
            i += 1;
        }
    }
    chars.len()
}

/// Index just past the template literal that opens at `start` (or the end of input).
/// `${ ... }` holes are walked, so a backtick, quote or brace inside one doesn't end
/// the literal. Iterative: nesting depth is bounded by memory, not by the call stack.
fn template_end(chars: &[char], start: usize) -> usize {
    #[derive(Clone, Copy)]
    enum Mode {
        Text,
        Hole(usize), // brace depth
    }
    let len = chars.len();
    let mut stack = vec![Mode::Text];
    let mut i = start + 1;
    while i < len && !stack.is_empty() {
        let c = chars[i];
        let top = stack.len() - 1;
        match stack[top] {
            Mode::Text => match c {
                '\\' => i += 2,
                '`' => {
                    stack.pop();
                    i += 1;
                }
                '$' if chars.get(i + 1) == Some(&'{') => {
                    stack.push(Mode::Hole(1));
                    i += 2;
                }
                _ => i += 1,
            },
            Mode::Hole(depth) => match c {
                '{' => {
                    stack[top] = Mode::Hole(depth + 1);
                    i += 1;
                }
                '}' => {
                    if depth == 1 {
                        stack.pop();
                    } else {
                        stack[top] = Mode::Hole(depth - 1);
                    }
                    i += 1;
                }
                '`' => {
                    stack.push(Mode::Text);
                    i += 1;
                }
                '\'' | '"' => i = string_end(chars, i),
                '/' if chars.get(i + 1) == Some(&'/') => {
                    while i < len && !is_line_terminator(chars[i]) {
                        i += 1;
                    }
                }
                '/' if chars.get(i + 1) == Some(&'*') => {
                    i += 2;
                    while i < len && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                        i += 1;
                    }
                    i += 2;
                }
                _ => i += 1,
            },
        }
    }
    i.min(len)
}

/// Index just past the string or template literal that opens at `start`.
fn literal_end(chars: &[char], start: usize) -> usize {
    if chars[start] == '`' {
        template_end(chars, start)
    } else {
        string_end(chars, start)
    }
}

pub fn format(input: &str, indent: u32, use_tabs: bool) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let indent_str = if use_tabs {
        "\t".to_string()
    } else {
        " ".repeat(indent as usize)
    };

    let mut result = String::new();
    let mut depth: usize = 0;
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;

    // Skip leading whitespace
    while i < len && (chars[i] == ' ' || chars[i] == '\t' || chars[i] == '\n' || chars[i] == '\r') {
        i += 1;
    }

    while i < len {
        let ch = chars[i];

        // Handle string and template literals: copied as they are
        if ch == '\'' || ch == '"' || ch == '`' {
            let end = literal_end(&chars, i);
            result.extend(&chars[i..end]);
            i = end;
            continue;
        }

        // Handle line comments
        if ch == '/' && i + 1 < len && chars[i + 1] == '/' {
            while i < len && !is_line_terminator(chars[i]) {
                result.push(chars[i]);
                i += 1;
            }
            // The comment ends at the line break; what follows starts a new line.
            while i < len && chars[i].is_whitespace() {
                i += 1;
            }
            if i < len {
                result.push('\n');
                for _ in 0..depth {
                    result.push_str(&indent_str);
                }
            }
            continue;
        }

        // Handle block comments
        if ch == '/' && i + 1 < len && chars[i + 1] == '*' {
            result.push('/');
            result.push('*');
            i += 2;
            while i < len {
                if chars[i] == '*' && i + 1 < len && chars[i + 1] == '/' {
                    result.push('*');
                    result.push('/');
                    i += 2;
                    break;
                }
                result.push(chars[i]);
                i += 1;
            }
            continue;
        }

        if ch == '{' {
            depth += 1;
            result.push_str(" {\n");
            for _ in 0..depth {
                result.push_str(&indent_str);
            }
            i += 1;
            // Skip whitespace after {
            while i < len && (chars[i] == ' ' || chars[i] == '\t' || chars[i] == '\n' || chars[i] == '\r') {
                i += 1;
            }
            continue;
        }

        if ch == '}' {
            if depth > 0 {
                depth -= 1;
            }
            // Remove trailing whitespace/indent before }
            let trimmed = result.trim_end().len();
            result.truncate(trimmed);
            result.push('\n');
            for _ in 0..depth {
                result.push_str(&indent_str);
            }
            result.push('}');
            result.push('\n');
            // Add indent for next line if there's more content
            i += 1;
            // Skip whitespace after }
            while i < len && (chars[i] == ' ' || chars[i] == '\t' || chars[i] == '\n' || chars[i] == '\r') {
                i += 1;
            }
            if i < len {
                for _ in 0..depth {
                    result.push_str(&indent_str);
                }
            }
            continue;
        }

        if ch == ';' {
            result.push(';');
            i += 1;
            // Skip whitespace after ;
            while i < len && (chars[i] == ' ' || chars[i] == '\t' || chars[i] == '\n' || chars[i] == '\r') {
                i += 1;
            }
            // If next char is not } and not end, add newline + indent
            if i < len && chars[i] != '}' {
                result.push('\n');
                for _ in 0..depth {
                    result.push_str(&indent_str);
                }
            }
            continue;
        }

        // Collapse whitespace
        if ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r' {
            // Emit a single space
            if !result.is_empty() && !result.ends_with(' ') && !result.ends_with('\n') && !result.ends_with('\t') {
                result.push(' ');
            }
            i += 1;
            while i < len && (chars[i] == ' ' || chars[i] == '\t' || chars[i] == '\n' || chars[i] == '\r') {
                i += 1;
            }
            continue;
        }

        result.push(ch);
        i += 1;
    }

    // Trim trailing whitespace
    let trimmed = result.trim_end().to_string();
    trimmed
}

pub fn minify(input: &str) -> String {
    if input.trim().is_empty() {
        return String::new();
    }

    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut result = String::with_capacity(len);
    // Whitespace and comments between tokens collapse into one space, written
    // only when something follows (so none at either end).
    let mut pending_space = false;
    let mut i = 0;

    while i < len {
        let ch = chars[i];

        // Line comments - strip them
        if ch == '/' && i + 1 < len && chars[i + 1] == '/' {
            i += 2;
            while i < len && !is_line_terminator(chars[i]) {
                i += 1;
            }
            pending_space = true;
            continue;
        }

        // Block comments - strip them
        if ch == '/' && i + 1 < len && chars[i + 1] == '*' {
            i += 2;
            while i < len {
                if chars[i] == '*' && i + 1 < len && chars[i + 1] == '/' {
                    i += 2;
                    break;
                }
                i += 1;
            }
            pending_space = true;
            continue;
        }

        if ch.is_whitespace() {
            pending_space = true;
            i += 1;
            continue;
        }

        if pending_space && !result.is_empty() {
            result.push(' ');
        }
        pending_space = false;

        // String and template literals: copied as they are
        if ch == '\'' || ch == '"' || ch == '`' {
            let end = literal_end(&chars, i);
            result.extend(&chars[i..end]);
            i = end;
            continue;
        }

        result.push(ch);
        i += 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_basic_function() {
        let result = format("function foo(){return 1}", 2, false);
        println!("format result: {:?}", result);
        assert!(result.contains("  return 1"), "Expected '  return 1' in: {}", result);
    }

    #[test]
    fn test_format_empty() {
        assert_eq!(format("", 2, false), "");
    }

    #[test]
    fn test_minify_strips_line_comment() {
        let result = minify("var a = 1; // comment\nvar b = 2;");
        println!("minify result: {:?}", result);
        assert!(!result.contains("comment"), "Should not contain 'comment' in: {}", result);
    }

    #[test]
    fn test_minify_strips_block_comment() {
        let result = minify("/* block */var a = 1;");
        println!("minify result: {:?}", result);
        assert!(!result.contains("block"), "Should not contain 'block' in: {}", result);
    }

    #[test]
    fn test_minify_empty() {
        assert_eq!(minify(""), "");
    }

    #[test]
    fn test_minify_preserves_double_quoted_url() {
        let result = minify("var url = \"http://example.com\";");
        println!("minify result: {:?}", result);
        assert!(result.contains("\"http://example.com\""), "Should contain URL in: {}", result);
    }

    #[test]
    fn test_minify_preserves_single_quoted_fake_comment() {
        let result = minify("var s = '/* not a comment */';");
        println!("minify result: {:?}", result);
        assert!(result.contains("'/* not a comment */'"), "Should contain fake comment in: {}", result);
    }

    #[test]
    fn test_minify_replaces_newlines_with_spaces() {
        let result = minify("var a = 1;\nvar b = 2;");
        println!("minify result: {:?}", result);
        assert!(result.contains("var a = 1; var b = 2;"), "Should join lines in: {}", result);
    }

    // --- #322 items 3 and 4 ---

    #[test]
    fn format_line_comment_ends_at_the_line_break() {
        assert_eq!(format("x=1// c\ny=2", 2, false), "x=1// c\ny=2");
        assert_eq!(format("x=1// c\r\ny=2", 2, false), "x=1// c\ny=2");
        assert_eq!(
            format("function f(){// c\nreturn 1}", 2, false),
            "function f() {\n  // c\n  return 1\n}"
        );
        assert_eq!(format("a=1 // last", 2, false), "a=1 // last");
    }

    #[test]
    fn format_keeps_template_literal_with_nested_template_whole() {
        let input = "x=`a ${ `}` + \"`\" }  b`;y=2";
        assert_eq!(format(input, 2, false), input.replace(";y", ";\ny"));
    }

    #[test]
    fn minify_keeps_spaces_inside_strings() {
        assert_eq!(minify("x = \"a    b\""), "x = \"a    b\"");
        assert_eq!(minify("x = 'a    b'  ;"), "x = 'a    b' ;");
    }

    #[test]
    fn minify_reads_template_literals_as_strings() {
        assert_eq!(minify("u = `http://host`; v()"), "u = `http://host`; v()");
        assert_eq!(
            minify("u = `a\n  b  ${x  +  1}`;  v()"),
            "u = `a\n  b  ${x  +  1}`; v()"
        );
        assert_eq!(
            minify("u = `a ${ `}` /* x */ } b`; // gone\nv()"),
            "u = `a ${ `}` /* x */ } b`; v()"
        );
    }

    #[test]
    fn minify_comment_still_separates_tokens() {
        assert_eq!(minify("return/**/x"), "return x");
        assert_eq!(minify("a // c\nb"), "a b");
    }

    #[test]
    fn minify_unterminated_template_is_kept_to_the_end() {
        assert_eq!(minify("x = `abc  d"), "x = `abc  d");
    }

    #[test]
    fn template_hole_comments_do_not_end_the_hole() {
        let src = "u = `${ /* } */ `a  b` }`; v()";
        assert_eq!(minify(src), src);
        assert_eq!(
            format("u = `${ /* } */ `a  b` }`;", 2, false),
            "u = `${ /* } */ `a  b` }`;"
        );
        let src = "u = `${ a // }\n `c  d` }`; v()";
        assert_eq!(minify(src), src);
    }

    #[test]
    fn minify_treats_unicode_line_breaks_like_newlines() {
        // Every line break becomes one space (`return\nx` too); U+2028/2029 are no different.
        assert_eq!(minify("return\u{2028}x"), minify("return\nx"));
        assert_eq!(minify("a // c\u{2029}b"), "a b");
    }
}
