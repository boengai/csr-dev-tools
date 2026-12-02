//! The elements the sanitizer removes from raw HTML blocks. These pin its
//! output; they are not a claim that it is safe HTML.
//!
//! Every expected value is the output of React's `markdown` package on `main`
//! after its sanitizer was rewritten (#328), not of the crate as it was before
//! the split. `src/sanitize/tests.rs` holds the properties.

use logic_markdown::markdown_to_html;

fn check(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        assert_eq!(markdown_to_html(input), *expected, "input: {input:?}");
    }
}

#[test]
fn elements_are_removed_with_their_content() {
    check(ELEMENTS_ARE_REMOVED_WITH_THEIR_CONTENT);
}

const ELEMENTS_ARE_REMOVED_WITH_THEIR_CONTENT: &[(&str, &str)] = &[
    ("<div>a<script>x</script>b</div>", "<div>ab</div>\n"),
    (
        "<div>a<SCRIPT id=\"1\">x</SCRIPT >b</div>",
        "<div>ab</div>\n",
    ),
    ("<div>a<script\tq>x</script>b</div>", "<div>ab</div>\n"),
    ("<div>a<script\nq>x</script>b</div>", "<div>ab</div>\n"),
    ("<div>a<script/q>x</script>b</div>", "<div>ab</div>\n"),
    ("<div>a<iframe>x</iframe>b</div>", "<div>ab</div>\n"),
    (
        "<div>a<IFRAME id=\"1\">x</IFRAME >b</div>",
        "<div>ab</div>\n",
    ),
    ("<div>a<iframe\tq>x</iframe>b</div>", "<div>ab</div>\n"),
    ("<div>a<iframe\nq>x</iframe>b</div>", "<div>ab</div>\n"),
    ("<div>a<iframe/q>x</iframe>b</div>", "<div>ab</div>\n"),
    ("<div>a<object>x</object>b</div>", "<div>ab</div>\n"),
    (
        "<div>a<OBJECT id=\"1\">x</OBJECT >b</div>",
        "<div>ab</div>\n",
    ),
    ("<div>a<object\tq>x</object>b</div>", "<div>ab</div>\n"),
    ("<div>a<object\nq>x</object>b</div>", "<div>ab</div>\n"),
    ("<div>a<object/q>x</object>b</div>", "<div>ab</div>\n"),
    ("<div>a<form>x</form>b</div>", "<div>ab</div>\n"),
    ("<div>a<FORM id=\"1\">x</FORM >b</div>", "<div>ab</div>\n"),
    ("<div>a<form\tq>x</form>b</div>", "<div>ab</div>\n"),
    ("<div>a<form\nq>x</form>b</div>", "<div>ab</div>\n"),
    ("<div>a<form/q>x</form>b</div>", "<div>ab</div>\n"),
    ("<div>a<svg>x</svg>b</div>", "<div>ab</div>\n"),
    ("<div>a<SVG id=\"1\">x</SVG >b</div>", "<div>ab</div>\n"),
    ("<div>a<svg\tq>x</svg>b</div>", "<div>ab</div>\n"),
    ("<div>a<svg\nq>x</svg>b</div>", "<div>ab</div>\n"),
    ("<div>a<svg/q>x</svg>b</div>", "<div>ab</div>\n"),
];

#[test]
fn unclosed_elements_lose_only_the_opening_tag() {
    check(UNCLOSED_ELEMENTS_LOSE_ONLY_THE_OPENING_TAG);
}

const UNCLOSED_ELEMENTS_LOSE_ONLY_THE_OPENING_TAG: &[(&str, &str)] = &[
    ("<div>a<script src=\"x\">tail</div>", "<div>atail</div>\n"),
    ("<div>a<iframe>tail</div>", "<div>atail</div>\n"),
    ("<div>a<script</div>", "<div>a<script</div>\n"),
    ("<div>a<script </div>", "<div>a\n"),
    ("<div>a<script>x</script</div>", "<div>ax</script</div>\n"),
    ("<div>a<script>x</script junk</div>", "<div>a\n"),
    ("<div>a<script", "<div>a\n"),
    ("<div>a<svg/q", "<div>a\n"),
];

#[test]
fn a_longer_tag_name_is_kept() {
    check(A_LONGER_TAG_NAME_IS_KEPT);
}

const A_LONGER_TAG_NAME_IS_KEPT: &[(&str, &str)] = &[
    (
        "<div><scripts>keep</scripts></div>",
        "<div><scripts>keep</scripts></div>\n",
    ),
    (
        "<div><formx>keep</formx></div>",
        "<div><formx>keep</formx></div>\n",
    ),
    ("<div><svg-icon>keep</div>", "<div><svg-icon>keep</div>\n"),
];

#[test]
fn tags_rebuilt_by_a_removal_are_removed() {
    check(TAGS_REBUILT_BY_A_REMOVAL_ARE_REMOVED);
}

const TAGS_REBUILT_BY_A_REMOVAL_ARE_REMOVED: &[(&str, &str)] = &[
    ("<div><scr<script></script>ipt>x</div>", "<div>x</div>\n"),
    ("<div><scr<script></script>ipt q>x</div>", "<div>x</div>\n"),
    ("<div><scr<script></script>ipt/q>x</div>", "<div>x</div>\n"),
    (
        "<div><scr<script></script>ipts>x</div>",
        "<div><scripts>x</div>\n",
    ),
    ("<div><ifr<iframe></iframe>ame>x</div>", "<div>x</div>\n"),
    ("<div><sv<svg></svg>g/q>x</div>", "<div>x</div>\n"),
    ("<div><fo<form></form>rm q>x</div>", "<div>x</div>\n"),
    ("<div><obj<object></object>ect>x</div>", "<div>x</div>\n"),
    ("<div><scr<script></script>ipt", "<div>\n"),
    ("<div><scr<script></script>ipt>", "<div>\n"),
];

#[test]
fn void_elements_are_removed_in_every_form() {
    check(VOID_ELEMENTS_ARE_REMOVED_IN_EVERY_FORM);
}

const VOID_ELEMENTS_ARE_REMOVED_IN_EVERY_FORM: &[(&str, &str)] = &[
    ("<div>a<embed x=\"1\">b</embed>c</div>", "<div>abc</div>\n"),
    ("<div>a<EMBED/>b</EMBED >c</div>", "<div>abc</div>\n"),
    ("<div>a<embed>b</div>", "<div>ab</div>\n"),
    (
        "<div>a<embedded>b</embedded>c</div>",
        "<div>a<embedded>b</embedded>c</div>\n",
    ),
    ("<div>a</embed</div>", "<div>a</embed</div>\n"),
    ("<div>a<embed</div>", "<div>a<embed</div>\n"),
    ("<div>a<embed </div>", "<div>a\n"),
    ("<div>a<embed\tx>b</div>", "<div>ab</div>\n"),
    ("<div>a<base x=\"1\">b</base>c</div>", "<div>abc</div>\n"),
    ("<div>a<BASE/>b</BASE >c</div>", "<div>abc</div>\n"),
    ("<div>a<base>b</div>", "<div>ab</div>\n"),
    (
        "<div>a<baseded>b</baseded>c</div>",
        "<div>a<baseded>b</baseded>c</div>\n",
    ),
    ("<div>a</base</div>", "<div>a</base</div>\n"),
    ("<div>a<base</div>", "<div>a<base</div>\n"),
    ("<div>a<base </div>", "<div>a\n"),
    ("<div>a<base\tx>b</div>", "<div>ab</div>\n"),
    ("<div>a<meta x=\"1\">b</meta>c</div>", "<div>abc</div>\n"),
    ("<div>a<META/>b</META >c</div>", "<div>abc</div>\n"),
    ("<div>a<meta>b</div>", "<div>ab</div>\n"),
    (
        "<div>a<metaded>b</metaded>c</div>",
        "<div>a<metaded>b</metaded>c</div>\n",
    ),
    ("<div>a</meta</div>", "<div>a</meta</div>\n"),
    ("<div>a<meta</div>", "<div>a<meta</div>\n"),
    ("<div>a<meta </div>", "<div>a\n"),
    ("<div>a<meta\tx>b</div>", "<div>ab</div>\n"),
];

#[test]
fn blocks_left_empty_are_dropped() {
    check(BLOCKS_LEFT_EMPTY_ARE_DROPPED);
}

const BLOCKS_LEFT_EMPTY_ARE_DROPPED: &[(&str, &str)] = &[
    ("<script>x</script>", ""),
    ("<script>x</script>   ", ""),
    ("<meta a=\"1\">", ""),
    ("<!-- a -->", "<!-- a -->\n"),
    ("<base>\n\nafter", "<p>after</p>\n"),
];
