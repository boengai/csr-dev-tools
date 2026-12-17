//! Where a template literal ends in `js::format` and `js::minify`: what
//! follows it is code, and what it holds is copied as it is. The `${ ... }`
//! holes are code, so a backtick, a quote, a comment or a brace in one does not
//! end the literal.

use logic_formatter::js::{format, minify};

/// `template` is one literal: its whitespace and the `;` in it are kept, and
/// the `;` after it ends a statement.
fn assert_ends_where_it_closes(template: &str) {
    assert_eq!(
        format(&format!("{template};y"), 2, false),
        format!("{template};\ny"),
        "format {template:?}"
    );
    assert_eq!(
        minify(&format!("{template};  y")),
        format!("{template}; y"),
        "minify {template:?}"
    );
}

/// `source` ends inside a literal that never closes, so all of it is copied.
fn assert_never_closes(source: &str) {
    assert_eq!(format(source, 2, false), source, "format {source:?}");
    assert_eq!(minify(source), source, "minify {source:?}");
}

#[test]
fn a_template_ends_at_its_closing_backtick() {
    for template in ["``", "`${}`", "`a}  ;`", "`a$  b;`", "`$`", "`${a}  b;`"] {
        assert_ends_where_it_closes(template);
    }
    assert_ends_where_it_closes("`a${  b  }c${  d  }e;`");
}

#[test]
fn a_backslash_takes_the_character_after_it() {
    assert_ends_where_it_closes(r"`a\`  b;`");
    assert_ends_where_it_closes(r"`a\\`");
    assert_ends_where_it_closes(r"`a\$  {;`");
    assert_never_closes(r"`a\");
    assert_never_closes(r"`a\`");
}

#[test]
fn a_hole_ends_at_its_closing_brace() {
    assert_ends_where_it_closes("`${ {a:{b:1}}.a  }  ;`");
    assert_ends_where_it_closes("`${ {  } }  ;`");
    // A backtick after the braces is still in the hole.
    assert_ends_where_it_closes("`${ {a:1} + `x  ;` }  ;`");
    assert_ends_where_it_closes("`${ {a:{b:1}} + `x  ;` }  ;`");
    assert_ends_where_it_closes("`${ `${ `x  ;` }  ;` }  ;`");
    assert_never_closes("`${ a  ;y");
    assert_never_closes("`${`");
}

#[test]
fn a_quote_in_a_hole_is_a_string() {
    assert_ends_where_it_closes(r#"`${ "}`" + '}`' }  ;`"#);
    assert_ends_where_it_closes(r#"`${ "\"}" }  ;`"#);
    assert_never_closes("`${ ' }  ;`;y");
}

#[test]
fn a_line_comment_in_a_hole_ends_at_a_line_break() {
    for end in ["\n", "\r", "\u{2028}", "\u{2029}"] {
        assert_ends_where_it_closes(&format!("`${{ a // }}{end} }}  ;`"));
    }
    assert_ends_where_it_closes("`${ // }\n}`");
    assert_never_closes("`${ a // } }  ;`;y");
}

#[test]
fn a_block_comment_in_a_hole_ends_at_its_star_slash() {
    assert_ends_where_it_closes("`${ a /* } */ }  ;`");
    assert_never_closes("`${ /* never  ; `;y");
    // A slash that opens no comment is code.
    assert_ends_where_it_closes("`${ a / b }  ;`");
    assert_ends_where_it_closes("`${ a / * b }  ;`");
}

#[test]
fn a_backslash_in_a_hole_is_code_and_a_backtick_after_it_opens_a_template() {
    assert_ends_where_it_closes(r"`${ a\ }  ;`");
    assert_never_closes(r"`${ \`  }`;y`;z");
}
