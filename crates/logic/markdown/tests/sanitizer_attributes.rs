//! What the sanitizer does to attributes in raw HTML blocks. These pin its
//! output; they are not a claim that it is safe HTML.
//!
//! Every expected value is the output of React's `markdown` package on `main`,
//! with its fixes for `İ`, unquoted values and hidden schemes (#328), not of
//! the crate as it was before the split. `src/sanitize/tests.rs` holds the
//! properties.

use logic_markdown::markdown_to_html;

fn check(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        assert_eq!(markdown_to_html(input), *expected, "input: {input:?}");
    }
}

#[test]
fn event_handlers_are_removed() {
    check(EVENT_HANDLERS_ARE_REMOVED);
}

const EVENT_HANDLERS_ARE_REMOVED: &[(&str, &str)] = &[
    ("<div onclick=\"a()\">t</div>", "<div >t</div>\n"),
    (
        "<div onclick='a(\"b\")' id=1>t</div>",
        "<div id=1>t</div>\n",
    ),
    ("<div onclick=a() id=1>t</div>", "<div id=1>t</div>\n"),
    ("<div onclick=a()>t</div>", "<div >t</div>\n"),
    ("<div onfoo bar>t</div>", "<div bar>t</div>\n"),
    ("<div onfoo>t</div>", "<div >t</div>\n"),
    ("<div ONCLICK=\"a\">t</div>", "<div >t</div>\n"),
    (
        "<div  onx=\"1\"   onyz=2  id=\"k\">t</div>",
        "<div  id=\"k\">t</div>\n",
    ),
    ("<div onx=\"unterminated>t</div>", ""),
    ("<div onx=>t</div>", "<div >t</div>\n"),
    ("<div onx= \"1\">t</div>", "<div >t</div>\n"),
    ("<div onx =\"1\">t</div>", "<div >t</div>\n"),
    ("<div data-onx=1>t</div>", "<div data-onx=1>t</div>\n"),
    (
        "<div class=\"button one\">t</div>",
        "<div class=\"button one\">t</div>\n",
    ),
    (
        "<div on1=2 on-x=3 on=4 o n>t</div>",
        "<div on1=2 on-x=3 on=4 o n>t</div>\n",
    ),
    (
        "<div>onclick=\"kept in text\"</div>",
        "<div>onclick=\"kept in text\"</div>\n",
    ),
    ("<div>t</div> onx=1", "<div>t</div> onx=1\n"),
    ("<div><b onx=1><i ony=2>t", "<div><b ><i >t\n"),
    ("<div a=\"<\" onx=1>", "<div a=\"<\" >\n"),
    ("<div <onx=1>", "<div <onx=1>\n"),
    ("<div onx", ""),
    ("<div ona", ""),
    ("<div on", ""),
    ("<div o", ""),
    ("<div onx=1", ""),
    ("<div onx=\"1", ""),
    ("<div onx=", ""),
    ("<div onx ", ""),
    ("<div onx=\"1\"", ""),
];

#[test]
fn unsafe_uris_in_quoted_attributes_become_a_hash() {
    check(UNSAFE_URIS_IN_QUOTED_ATTRIBUTES_BECOME_A_HASH);
}

const UNSAFE_URIS_IN_QUOTED_ATTRIBUTES_BECOME_A_HASH: &[(&str, &str)] = &[
    (
        "<div><a href=\"javascript:a()\">t</a></div>",
        "<div><a href=\"#\">t</a></div>\n",
    ),
    (
        "<div><img src='data:x'></div>",
        "<div><img src='#'></div>\n",
    ),
    (
        "<div><a HREF=\"  JAVASCRIPT:a()\">t</a></div>",
        "<div><a HREF=\"#\">t</a></div>\n",
    ),
    (
        "<div><img SRC=\"\tData:x\"></div>",
        "<div><img SRC=\"#\"></div>\n",
    ),
    (
        "<div><a href=\"https://a.b\">t</a></div>",
        "<div><a href=\"https://a.b\">t</a></div>\n",
    ),
    (
        "<div><a href=\"vbscript:x\">t</a></div>",
        "<div><a href=\"#\">t</a></div>\n",
    ),
    (
        "<div><a href=\"\">t</a></div>",
        "<div><a href=\"\">t</a></div>\n",
    ),
    (
        "<div>href=\"data:x\" in text</div>",
        "<div>href=\"data:x\" in text</div>\n",
    ),
    ("<div><a href=\"javascript:x", "<div>\n"),
    ("<div><a href=\"safe", "<div>\n"),
    ("<div><a href=\"", "<div>\n"),
    (
        "<div><a href='a\"b' src=\"javascript:c'd\">",
        "<div><a href='a\"b' src=\"#\">\n",
    ),
    (
        "<div><a data-src=\"data:x\">",
        "<div><a data-src=\"data:x\">\n",
    ),
    ("<div><a href =\"javascript:x\">", "<div><a href =\"#\">\n"),
];

#[test]
fn unquoted_uri_attributes_are_read_like_quoted_ones() {
    check(UNQUOTED_URI_ATTRIBUTES_ARE_READ_LIKE_QUOTED_ONES);
}

const UNQUOTED_URI_ATTRIBUTES_ARE_READ_LIKE_QUOTED_ONES: &[(&str, &str)] = &[
    ("<div><a href=x>t</a></div>", "<div><a href=x>t</a></div>\n"),
    ("<div><img src=a.png></div>", "<div><img src=a.png></div>\n"),
    ("<div><a href=javascript:x>", "<div><a href=#>\n"),
    ("<div href= \"x\">", "<div href= \"x\">\n"),
    ("<div src=", ""),
    ("<div href=", ""),
    ("<div src=x", ""),
    ("<div href=src=\"data:x\">", "<div href=src=\"data:x\">\n"),
];

// `İ` lowercases to two characters. The passes used to index the text and its
// lowercase copy with the same offsets, and cut in the wrong place after one
// (#328). They fold ASCII case only now, so nothing shifts.
#[test]
fn a_character_that_lowercases_to_two_shifts_nothing() {
    check(A_CHARACTER_THAT_LOWERCASES_TO_TWO_SHIFTS_NOTHING);
}

const A_CHARACTER_THAT_LOWERCASES_TO_TWO_SHIFTS_NOTHING: &[(&str, &str)] = &[
    // A `<` inside a tag can be read as the start of a handler.
    (
        "<div \u{130}\u{130}\u{130}onx<yz>",
        "<div \u{130}\u{130}\u{130}onx<yz>\n",
    ),
    // A handler needs three characters of the text, not of the lowercase copy.
    ("<div \u{130}onx", ""),
    // So does an opening tag need one after its name.
    ("<div>\u{130}<embed>", "<div>\u{130}\n"),
    (
        "<div>\u{130}<form>abc</form>tail</div>",
        "<div>\u{130}tail</div>\n",
    ),
    (
        "<div>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}<form>abc</form>tail</div>",
        "<div>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}tail</div>\n",
    ),
    (
        "<div><form>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}</form>tail</div>",
        "<div>tail</div>\n",
    ),
    (
        "<div>\u{130}<meta q>tail</meta>end</div>",
        "<div>\u{130}tailend</div>\n",
    ),
    (
        "<div>\u{130}\u{130}</base>tail>end</div>",
        "<div>\u{130}\u{130}tail>end</div>\n",
    ),
    (
        "<div>\u{130}<a onx=\"1\">tail</div>",
        "<div>\u{130}<a >tail</div>\n",
    ),
    (
        "<div>\u{130}\u{130}\u{130}<a onx=\"1\" id=2>tail</a></div>",
        "<div>\u{130}\u{130}\u{130}<a id=2>tail</a></div>\n",
    ),
    (
        "<div>\u{130}<a href=\"data:x\">tail</div>",
        "<div>\u{130}<a href=\"#\">tail</div>\n",
    ),
    (
        "<div>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}<a src=\"data:x\">tail</a></div>",
        "<div>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}<a src=\"#\">tail</a></div>\n",
    ),
    (
        "<div>\u{130}<a href=x>tail</div>",
        "<div>\u{130}<a href=x>tail</div>\n",
    ),
    (
        "<div>\u{130}<scr<script></script>ipt>x</div>",
        "<div>\u{130}x</div>\n",
    ),
    ("<div>\u{130}on<>=on> =x", "<div>\u{130}on<>=on> =x\n"),
    (
        "<div a>\u{130}\u{130}on=>on x",
        "<div a>\u{130}\u{130}on=>on x\n",
    ),
    ("<div \u{130}<on =1> on", "<div \u{130}<on =1> on\n"),
    (
        "<div>\u{130}\u{130}\u{130}\u{130}<form>",
        "<div>\u{130}\u{130}\u{130}\u{130}\n",
    ),
    ("<div>\u{130}<form>x</form>", "<div>\u{130}\n"),
    (
        "<div>ond=\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}</form>",
        "<div>ond=\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}</form>\n",
    ),
    (
        "<form>\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}\u{130}</form>",
        "",
    ),
];
