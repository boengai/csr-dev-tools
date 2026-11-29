//! What the sanitizer does to raw HTML blocks. These pin its behaviour,
//! gaps included; they are not a claim that its output is safe HTML.
//!
//! Every expected value is the output of the crate as it was before the split.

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
    ("<div>a<SCRIPT id=\"1\">x</SCRIPT >b</div>", "<div>ab</div>\n"),
    ("<div>a<script\tq>x</script>b</div>", "<div>ab</div>\n"),
    ("<div>a<script\nq>x</script>b</div>", "<div>ab</div>\n"),
    ("<div>a<script/q>x</script>b</div>", "<div>ab</div>\n"),
    ("<div>a<iframe>x</iframe>b</div>", "<div>ab</div>\n"),
    ("<div>a<IFRAME id=\"1\">x</IFRAME >b</div>", "<div>ab</div>\n"),
    ("<div>a<iframe\tq>x</iframe>b</div>", "<div>ab</div>\n"),
    ("<div>a<iframe\nq>x</iframe>b</div>", "<div>ab</div>\n"),
    ("<div>a<iframe/q>x</iframe>b</div>", "<div>ab</div>\n"),
    ("<div>a<object>x</object>b</div>", "<div>ab</div>\n"),
    ("<div>a<OBJECT id=\"1\">x</OBJECT >b</div>", "<div>ab</div>\n"),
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
    ("<div>a<script>x</script</div>", "<div>a\n"),
    ("<div>a<script>x</script junk</div>", "<div>a\n"),
    ("<div>a<script", "<div>a\n"),
    ("<div>a<svg/q", "<div>a\n"),
];

#[test]
fn a_longer_tag_name_is_kept() {
    check(A_LONGER_TAG_NAME_IS_KEPT);
}

const A_LONGER_TAG_NAME_IS_KEPT: &[(&str, &str)] = &[
    ("<div><scripts>keep</scripts></div>", "<div><scripts>keep</scripts></div>\n"),
    ("<div><formx>keep</formx></div>", "<div><formx>keep</formx></div>\n"),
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
    ("<div><scr<script></script>ipts>x</div>", "<div><scripts>x</div>\n"),
    ("<div><ifr<iframe></iframe>ame>x</div>", "<div>x</div>\n"),
    ("<div><sv<svg></svg>g/q>x</div>", "<div>x</div>\n"),
    ("<div><fo<form></form>rm q>x</div>", "<div>x</div>\n"),
    ("<div><obj<object></object>ect>x</div>", "<div>x</div>\n"),
    ("<div><scr<script></script>ipt", "<div><script\n"),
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
    ("<div>a<embedded>b</embedded>c</div>", "<div>a<embedded>bc</div>\n"),
    ("<div>a</embed</div>", "<div>a\n"),
    ("<div>a<embed</div>", "<div>a<embed</div>\n"),
    ("<div>a<embed </div>", "<div>a\n"),
    ("<div>a<embed\tx>b</div>", "<div>a<embed\tx>b</div>\n"),
    ("<div>a<base x=\"1\">b</base>c</div>", "<div>abc</div>\n"),
    ("<div>a<BASE/>b</BASE >c</div>", "<div>abc</div>\n"),
    ("<div>a<base>b</div>", "<div>ab</div>\n"),
    ("<div>a<baseded>b</baseded>c</div>", "<div>a<baseded>bc</div>\n"),
    ("<div>a</base</div>", "<div>a\n"),
    ("<div>a<base</div>", "<div>a<base</div>\n"),
    ("<div>a<base </div>", "<div>a\n"),
    ("<div>a<base\tx>b</div>", "<div>a<base\tx>b</div>\n"),
    ("<div>a<meta x=\"1\">b</meta>c</div>", "<div>abc</div>\n"),
    ("<div>a<META/>b</META >c</div>", "<div>abc</div>\n"),
    ("<div>a<meta>b</div>", "<div>ab</div>\n"),
    ("<div>a<metaded>b</metaded>c</div>", "<div>a<metaded>bc</div>\n"),
    ("<div>a</meta</div>", "<div>a\n"),
    ("<div>a<meta</div>", "<div>a<meta</div>\n"),
    ("<div>a<meta </div>", "<div>a\n"),
    ("<div>a<meta\tx>b</div>", "<div>a<meta\tx>b</div>\n"),
];

#[test]
fn event_handlers_are_removed() {
    check(EVENT_HANDLERS_ARE_REMOVED);
}

const EVENT_HANDLERS_ARE_REMOVED: &[(&str, &str)] = &[
    ("<div onclick=\"a()\">t</div>", "<div >t</div>\n"),
    ("<div onclick='a(\"b\")' id=1>t</div>", "<div id=1>t</div>\n"),
    ("<div onclick=a() id=1>t</div>", "<div id=1>t</div>\n"),
    ("<div onclick=a()>t</div>", "<div >t</div>\n"),
    ("<div onfoo bar>t</div>", "<div bar>t</div>\n"),
    ("<div onfoo>t</div>", "<div >t</div>\n"),
    ("<div ONCLICK=\"a\">t</div>", "<div >t</div>\n"),
    ("<div  onx=\"1\"   onyz=2  id=\"k\">t</div>", "<div  id=\"k\">t</div>\n"),
    ("<div onx=\"unterminated>t</div>", "<div \n"),
    ("<div onx=>t</div>", "<div >t</div>\n"),
    ("<div onx= \"1\">t</div>", "<div \"1\">t</div>\n"),
    ("<div onx =\"1\">t</div>", "<div =\"1\">t</div>\n"),
    ("<div data-onx=1>t</div>", "<div data->t</div>\n"),
    ("<div class=\"button one\">t</div>", "<div class=\"button >t</div>\n"),
    ("<div on1=2 on-x=3 on=4 o n>t</div>", "<div on1=2 on-x=3 on=4 o n>t</div>\n"),
    ("<div>onclick=\"kept in text\"</div>", "<div>onclick=\"kept in text\"</div>\n"),
    ("<div>t</div> onx=1", "<div>t</div> onx=1\n"),
    ("<div><b onx=1><i ony=2>t", "<div><b ><i >t\n"),
    ("<div a=\"<\" onx=1>", "<div a=\"<\" >\n"),
    ("<div <onx=1>", "<div <>\n"),
    ("<div onx", "<div \n"),
    ("<div ona", "<div \n"),
    ("<div on", "<div on\n"),
    ("<div o", "<div o\n"),
    ("<div onx=1", "<div \n"),
    ("<div onx=\"1", "<div \n"),
    ("<div onx=", "<div \n"),
    ("<div onx ", "<div \n"),
    ("<div onx=\"1\"", "<div \n"),
];

#[test]
fn unsafe_uris_in_quoted_attributes_become_a_hash() {
    check(UNSAFE_URIS_IN_QUOTED_ATTRIBUTES_BECOME_A_HASH);
}

const UNSAFE_URIS_IN_QUOTED_ATTRIBUTES_BECOME_A_HASH: &[(&str, &str)] = &[
    ("<div><a href=\"javascript:a()\">t</a></div>", "<div><a href=\"#\">t</a></div>\n"),
    ("<div><img src='data:x'></div>", "<div><img src='#'></div>\n"),
    ("<div><a HREF=\"  JAVASCRIPT:a()\">t</a></div>", "<div><a HREF=\"#\">t</a></div>\n"),
    ("<div><img SRC=\"\tData:x\"></div>", "<div><img SRC=\"#\"></div>\n"),
    ("<div><a href=\"https://a.b\">t</a></div>", "<div><a href=\"https://a.b\">t</a></div>\n"),
    ("<div><a href=\"vbscript:x\">t</a></div>", "<div><a href=\"vbscript:x\">t</a></div>\n"),
    ("<div><a href=\"\">t</a></div>", "<div><a href=\"\">t</a></div>\n"),
    ("<div>href=\"data:x\" in text</div>", "<div>href=\"#\" in text</div>\n"),
    ("<div><a href=\"javascript:x", "<div><a href=\"#\n"),
    ("<div><a href=\"safe", "<div><a href=\"safe\n"),
    ("<div><a href=\"", "<div><a href=\"\n"),
    ("<div><a href='a\"b' src=\"javascript:c'd\">", "<div><a href='a\"b' src=\"#\">\n"),
    ("<div><a data-src=\"data:x\">", "<div><a data-src=\"#\">\n"),
    ("<div><a href =\"javascript:x\">", "<div><a href =\"javascript:x\">\n"),
];

#[test]
fn unquoted_uri_attributes_repeat_their_name() {
    check(UNQUOTED_URI_ATTRIBUTES_REPEAT_THEIR_NAME);
}

const UNQUOTED_URI_ATTRIBUTES_REPEAT_THEIR_NAME: &[(&str, &str)] = &[
    ("<div><a href=x>t</a></div>", "<div><a href=href=x>t</a></div>\n"),
    ("<div><img src=a.png></div>", "<div><img src=src=a.png></div>\n"),
    ("<div><a href=javascript:x>", "<div><a href=href=javascript:x>\n"),
    ("<div href= \"x\">", "<div href=href= \"x\">\n"),
    ("<div src=", "<div src=\n"),
    ("<div href=", "<div href=\n"),
    ("<div src=x", "<div src=src=x\n"),
    ("<div href=src=\"data:x\">", "<div href=href=src=\"#\">\n"),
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

// `İ` lowercases to two characters, and the passes index the text and its
// lowercase copy with the same offsets, so they cut in the wrong place after
// one. Pinned as on `develop`: a split keeps the output byte for byte.
#[test]
fn offsets_drift_after_a_character_that_lowercases_to_two() {
    check(OFFSETS_DRIFT_AFTER_A_CHARACTER_THAT_LOWERCASES_TO_TWO);
}

const OFFSETS_DRIFT_AFTER_A_CHARACTER_THAT_LOWERCASES_TO_TWO: &[(&str, &str)] = &[
    ("<div>\u{130}<form>abc</form>tail</div>", "<div>\u{130}<\n"),
    ("<div>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}<form>abc</form>tail</div>", "<div>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}<form>abc</f\n"),
    ("<div><form>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}</form>tail</div>", "<div>\n"),
    ("<div>\u{130}<meta q>tail</meta>end</div>", "<div>\u{130}<tail<\n"),
    ("<div>\u{130}\u{130}</base>tail>end</div>", "<div>\u{130}\u{130}</end</div>\n"),
    ("<div>\u{130}<a onx=\"1\">tail</div>", "<div>\u{130}<a o>tail</div>\n"),
    ("<div>\u{130}\u{130}\u{130}<a onx=\"1\" id=2>tail</a></div>", "<div>\u{130}\u{130}\u{130}<a onxid=2>tail</a></div>\n"),
    ("<div>\u{130}<a href=\"data:x\">tail</div>", "<div>\u{130}<a href=\"ref=\"data:x\">tail</div>\n"),
    ("<div>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}<a src=\"data:x\">tail</a></div>", "<div>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}<a src=\"data:x\"a:x\">tail</a></div>\n"),
    ("<div>\u{130}<a href=x>tail</div>", "<div>\u{130}<a href=xref=x>tail</div>\n"),
    ("<div>\u{130}<scr<script></script>ipt>x</div>", "<div>\u{130}<scr<x</div>\n"),
    ("<div>\u{130}on<>=on> =x", "<div>\u{130}on<>=on> =x\n"),
    ("<div a>\u{130}\u{130}on=>on x", "<div a>\u{130}\u{130}on=>on x\n"),
    ("<div \u{130}<on =1> on", "<div \u{130}<on =1> on\n"),
    ("<div>\u{130}\u{130}\u{130}\u{130}<form>", "<div>\u{130}\u{130}\u{130}\u{130}<form>\n"),
    ("<div>\u{130}<form>x</form>", "<div>\u{130}<\n"),
    ("<div>ond=\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}</form>", "<div>ond=\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}</form>\n"),
    ("<form>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}</form>", ""),
];
