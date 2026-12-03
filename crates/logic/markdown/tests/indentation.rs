//! Four columns of indent, with spaces and with tabs, as `CommonMark` counts
//! them: a line that has them is never an HTML block. It is code when it starts
//! with four spaces or a tab, and text when its tab comes after some spaces.

use logic_markdown::markdown_to_html;

#[test]
fn four_spaces_or_a_tab_make_code_of_a_block_tag() {
    // What is left of the indent, past its first four columns, is in the code.
    for (indent, kept) in [
        ("    ", ""),
        ("\t", ""),
        ("\t ", " "),
        ("\t\t", "\t"),
        ("     ", " "),
    ] {
        let input = format!("{indent}<div>x</div>");
        let expected = format!("<pre><code>{kept}&lt;div&gt;x&lt;/div&gt;</code></pre>\n");
        assert_eq!(markdown_to_html(&input), expected, "{indent:?}");
    }
}

#[test]
fn a_tab_after_spaces_reaches_column_four_and_is_not_html() {
    for indent in [" \t", "  \t", "   \t"] {
        let input = format!("{indent}<div>x</div>");
        let expected = format!("<p>{indent}&lt;div&gt;x&lt;/div&gt;</p>\n");
        assert_eq!(markdown_to_html(&input), expected, "{indent:?}");
    }
}

#[test]
fn up_to_three_spaces_leave_a_block_tag_as_html() {
    for indent in ["", " ", "  ", "   "] {
        let input = format!("{indent}<div>x</div>");
        assert_eq!(markdown_to_html(&input), format!("{input}\n"), "{indent:?}");
    }
}

#[test]
fn a_tab_after_the_text_is_not_an_indent() {
    assert_eq!(markdown_to_html("<div>\tx</div>"), "<div>\tx</div>\n");
    assert_eq!(
        markdown_to_html("a\t<div>x</div>"),
        "<p>a\t&lt;div&gt;x&lt;/div&gt;</p>\n"
    );
}

#[test]
fn an_indented_raw_text_tag_is_code_too() {
    for indent in ["    ", "\t"] {
        let input = format!("{indent}<script>x</script>");
        let expected = "<pre><code>&lt;script&gt;x&lt;/script&gt;</code></pre>\n";
        assert_eq!(markdown_to_html(&input), expected, "{indent:?}");
    }
    assert_eq!(markdown_to_html("   <pre>x</pre>"), "   <pre>x</pre>\n");
    let text = markdown_to_html("  \t<script>x</script>");
    assert_eq!(text, "<p>  \t&lt;script&gt;x&lt;/script&gt;</p>\n");
}
