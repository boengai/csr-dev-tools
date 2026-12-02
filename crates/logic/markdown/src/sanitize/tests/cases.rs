#[cfg(test)]
mod properties {
    use crate::block::parse_blocks;
    use crate::emit::blocks_to_html;

    #[test]
    fn test_heading_rendering() {
        let blocks = parse_blocks("# Hello");
        let html = blocks_to_html(&blocks);
        assert!(html.contains("<h1>"));
        assert!(html.contains("Hello"));
    }

    #[test]
    fn test_bold_rendering() {
        let blocks = parse_blocks("**bold**");
        let html = blocks_to_html(&blocks);
        assert!(html.contains("<strong>bold</strong>"));
    }

    #[test]
    fn test_link_rendering() {
        let blocks = parse_blocks("[link](https://example.com)");
        let html = blocks_to_html(&blocks);
        assert!(html.contains("<a href=\"https://example.com\">link</a>"));
    }

    #[test]
    fn test_code_block_rendering() {
        let blocks = parse_blocks("```rust\nfn main() {}\n```");
        let html = blocks_to_html(&blocks);
        assert!(html.contains("<pre><code class=\"language-rust\">"));
    }

    #[test]
    fn test_strip_script_tags() {
        let blocks = parse_blocks("<script>alert(\"xss\")</script>");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("<script"));
        assert!(!html.contains("alert"));
    }

    #[test]
    fn test_strip_event_handlers() {
        let blocks = parse_blocks("<div onload=\"alert(1)\">test</div>");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("onload"));
    }

    #[test]
    fn test_empty_input() {
        let blocks = parse_blocks("");
        let html = blocks_to_html(&blocks);
        assert_eq!(html.trim(), "");
    }

    #[test]
    fn test_strip_svg_onload() {
        let blocks = parse_blocks("<svg/onload=alert(1)>");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("onload"));
        assert!(!html.contains("<svg"));
    }

    #[test]
    fn test_neuter_javascript_uri() {
        let blocks = parse_blocks("<img src=\"javascript:alert(1)\">");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("javascript:"));
    }

    #[test]
    fn test_strip_form() {
        let blocks = parse_blocks("<form action=\"https://evil.com\"><input></form>");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("<form"));
    }

    // Issue #328: the sanitizer scanned the original text by char index while
    // reading a `to_lowercase()` copy. `İ` (U+0130) lowercases to two chars, so
    // every later index drifted and a following tag slipped through.
    #[test]
    fn test_issue_328_dotted_capital_i_before_script() {
        let html = markdown_to_html_via_blocks("<div>\u{130}<script>alert(1)</script></div>");
        assert!(!html.to_lowercase().contains("<script"), "got: {html}");
        assert!(!html.contains("alert"), "got: {html}");
    }

    /// Every char whose lower/upper-case mapping changes its char count or UTF-8 length.
    fn case_shifting_chars() -> Vec<char> {
        (0..=0x0010_FFFF_u32)
            .filter_map(char::from_u32)
            .filter(|c| {
                let lo: String = c.to_lowercase().collect();
                let up: String = c.to_uppercase().collect();
                let s = c.to_string();
                lo.chars().count() != 1
                    || up.chars().count() != 1
                    || lo.len() != s.len()
                    || up.len() != s.len()
            })
            .collect()
    }

    fn markdown_to_html_via_blocks(md: &str) -> String {
        blocks_to_html(&parse_blocks(md))
    }

    #[test]
    fn test_issue_328_case_shifting_chars_do_not_hide_dangerous_markup() {
        let chars = case_shifting_chars();
        // Sanity: the class contains the known offenders.
        for known in ['\u{130}', '\u{1E9E}', '\u{23A}', '\u{131}', '\u{212A}'] {
            assert!(chars.contains(&known), "missing {known:?}");
        }
        let payloads: [(&str, &[&str]); 4] = [
            ("<script>alert(1)</script>", &["<script", "alert(1)"]),
            (
                "<iframe src=\"https://evil.example\"></iframe>",
                &["<iframe", "evil.example"],
            ),
            (
                "<img src=\"x.png\" onerror=\"alert(1)\">",
                &["onerror", "alert(1)"],
            ),
            (
                "<a href=\"javascript:alert(1)\">x</a>",
                &["javascript:", "alert(1)"],
            ),
        ];
        let mut failures = Vec::new();
        for &c in &chars {
            for (payload, banned) in payloads {
                // One, three and many shifting chars before the payload, plus
                // the same chars inside the sanitizer input (not just a block start).
                let prefixes = [
                    c.to_string(),
                    c.to_string().repeat(3),
                    c.to_string().repeat(8),
                    c.to_string().repeat(40),
                ];
                for prefix in &prefixes {
                    let input = format!("{prefix}{payload}");
                    let out = crate::sanitize::sanitize_html(&input).to_lowercase();
                    if banned.iter().any(|b| out.contains(b)) {
                        failures.push(format!(
                            "U+{:04X} x{} {payload:?} -> {out:?}",
                            c as u32,
                            prefix.chars().count()
                        ));
                    }
                    // Whole pipeline: the chars sit inside a raw HTML block before the payload.
                    let md = format!("<div>{prefix}{payload}</div>");
                    let out = markdown_to_html_via_blocks(&md).to_lowercase();
                    if banned.iter().any(|b| out.contains(b)) {
                        failures.push(format!(
                            "pipeline U+{:04X} x{} {payload:?} -> {out:?}",
                            c as u32,
                            prefix.chars().count()
                        ));
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{} leaks, first 5:\n{}",
            failures.len(),
            failures
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    /// Run `check(prefix)` for every case-shifting char repeated 1, 4 and 8
    /// times (the counts the PR 493 review found offsets drifting at), and
    /// collect the failures it reports.
    fn for_each_shifting_prefix(what: &str, check: impl Fn(&str) -> Option<String>) {
        let mut failures = Vec::new();
        for c in case_shifting_chars() {
            for n in [1usize, 4, 8] {
                let p = c.to_string().repeat(n);
                if let Some(msg) = check(&p) {
                    failures.push(format!("U+{:04X} x{n}: {msg}", c as u32));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{what}: {} failures, first 5:\n{}",
            failures.len(),
            failures
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    /// `sanitize_html(input)` must equal `expected` exactly (no dropped or
    /// duplicated text, no mangled attribute).
    fn exact(input: &str, expected: &str) -> Option<String> {
        let out = crate::sanitize::sanitize_html(input);
        (out != expected).then(|| format!("{input:?} -> {out:?}, want {expected:?}"))
    }

    // Devin finding 1: an unquoted `src=`/`href=` value was emitted twice
    // (`src=src=map>`) once the scan reached it.
    #[test]
    fn test_issue_328_unquoted_and_quoted_uris_after_shifting_chars() {
        for_each_shifting_prefix("uri attributes", |p| {
            let cases = [
                // Safe values survive byte for byte, quoted or not.
                (
                    format!("<img alt=\"{p}\" src=map>"),
                    format!("<img alt=\"{p}\" src=map>"),
                ),
                (
                    format!("<img alt=\"{p}\" src=\"map\">"),
                    format!("<img alt=\"{p}\" src=\"map\">"),
                ),
                (
                    format!("<img alt='{p}' src='map'>"),
                    format!("<img alt='{p}' src='map'>"),
                ),
                (
                    format!("<a href=/x?{p}>{p}</a>"),
                    format!("<a href=/x?{p}>{p}</a>"),
                ),
                (
                    format!("{p}<a href=https://e.test/>{p}</a>{p}"),
                    format!("{p}<a href=https://e.test/>{p}</a>{p}"),
                ),
                // Dangerous values are neutered, in both value forms.
                (
                    format!("<img alt=\"{p}\" src=javascript:alert(1)>"),
                    format!("<img alt=\"{p}\" src=#>"),
                ),
                (
                    format!("<a href=\"JavaScript:alert(1)\">{p}</a>"),
                    format!("<a href=\"#\">{p}</a>"),
                ),
                (
                    format!("<a href='  data:text/html,x' title=\"{p}\">{p}</a>"),
                    format!("<a href='#' title=\"{p}\">{p}</a>"),
                ),
                (
                    format!("<img src=data:image/png;base64,AA alt=\"{p}\">"),
                    format!("<img src=# alt=\"{p}\">"),
                ),
            ];
            cases.iter().find_map(|(i, e)| exact(i, e))
        });
    }

    // Devin finding 2: `strip_event_handlers` read text inside a quoted value
    // as an attribute name, so `title="... only"` lost `only` and its quote.
    #[test]
    fn test_issue_328_quoted_values_are_not_read_as_attribute_names() {
        for_each_shifting_prefix("event handlers", |p| {
            let cases = [
                (
                    format!("<p title=\"{p} only\">{p}</p>"),
                    format!("<p title=\"{p} only\">{p}</p>"),
                ),
                (
                    format!("<input value=\"{p} online\">"),
                    format!("<input value=\"{p} online\">"),
                ),
                (
                    format!("<img alt='{p} onerror=x' src=a>"),
                    format!("<img alt='{p} onerror=x' src=a>"),
                ),
                (
                    format!("<p class=\"{p} onfoo\" id=online>{p} onclick=x</p>"),
                    format!("<p class=\"{p} onfoo\" id=online>{p} onclick=x</p>"),
                ),
                // Real handlers are still removed, whatever precedes them.
                (
                    format!("<div title=\"{p} only\" onclick=\"x()\">{p}</div>"),
                    format!("<div title=\"{p} only\" >{p}</div>"),
                ),
                (
                    format!("<img src=x onerror=alert(1) alt=\"{p}\">"),
                    format!("<img src=x alt=\"{p}\">"),
                ),
                (
                    format!("<img alt=\"{p}\"/onerror=alert(1)>"),
                    format!("<img alt=\"{p}\"/>"),
                ),
                (
                    format!("<img alt=\"{p}\"\nonerror=alert(1)>"),
                    format!("<img alt=\"{p}\"\n>"),
                ),
                (
                    format!("{p} a < b onclick=x {p}"),
                    format!("{p} a < b onclick=x {p}"),
                ),
            ];
            cases.iter().find_map(|(i, e)| exact(i, e))
        });
    }

    // Devin finding 3: no fixture put a void/self-closing tag after a
    // case-shifting char, so `strip_self_closing_tag` / `strip_tag_any_form`
    // could drift unnoticed.
    #[test]
    fn test_issue_328_void_tags_after_shifting_chars() {
        for_each_shifting_prefix("void tags", |p| {
            let cases = [
                // Stripped void tags leave exactly the surrounding text.
                (format!("{p}<base href=\"x\">{p}"), format!("{p}{p}")),
                (format!("{p}<BASE/>{p}"), format!("{p}{p}")),
                (
                    format!("{p}<meta\thttp-equiv=refresh content=\"0;url=x\">{p}"),
                    format!("{p}{p}"),
                ),
                (
                    format!("{p}<embed src=x/>{p}</embed>{p}"),
                    format!("{p}{p}{p}"),
                ),
                (format!("{p}<svg/onload=alert(1)>{p}"), format!("{p}{p}")),
                (format!("{p}<svg onload=alert(1)/>{p}"), format!("{p}{p}")),
                // Harmless void tags are kept untouched.
                (
                    format!("{p}<br>{p}<br/>{p}<br />{p}"),
                    format!("{p}<br>{p}<br/>{p}<br />{p}"),
                ),
                (
                    format!("{p}<img>{p}<img/>{p}<img src=\"a\"/>{p}"),
                    format!("{p}<img>{p}<img/>{p}<img src=\"a\"/>{p}"),
                ),
                (
                    format!("{p}<input>{p}<input value={p}/>{p}<input value=\"{p}\" disabled>"),
                    format!("{p}<input>{p}<input value={p}/>{p}<input value=\"{p}\" disabled>"),
                ),
            ];
            cases.iter().find_map(|(i, e)| exact(i, e))
        });
    }

    #[test]
    fn test_strip_base() {
        let blocks = parse_blocks("<base href=\"https://evil.com\">");
        let html = blocks_to_html(&blocks);
        assert!(!html.contains("<base"));
    }

    /// What may come before a payload, and must not hide it.
    const PREFIXES: [&str; 45] = [
        // Comments, with every quote shape and odd terminators.
        "<!-- \" -->",
        "<!-- ' -->",
        "<!--\" -->",
        "<!--\"-->",
        "<!-- \"",
        "<!-->",
        "<!--->",
        "<!-- -- > \" -->",
        "<!-- > ' -->",
        "<!-- <a title=\" -->",
        "<!-- <a title=\" --><!-- \" -->",
        "<!--x--!>\"",
        // Unbalanced quotes in text.
        "\"",
        "'",
        "a \" b ' c",
        "x = \"1",
        "<",
        "<<\"",
        "< \"",
        // CDATA, processing instructions, doctypes, bogus comments.
        "<![CDATA[ \" ]]>",
        "<![CDATA[ ' > ]]>",
        "<?php \" ?>",
        "<? ' >",
        "<?xml version=\"1.0 ?>",
        "<!x \">",
        "<!DOCTYPE html \"x>",
        "<!DOCTYPE \"a>",
        "<!>\"",
        "<!\">",
        // End tags and malformed end tags.
        "</x \">",
        "</x '>",
        "</ \">",
        "</\">",
        "</>\"",
        "</x a=b \">",
        // Tags whose quotes are balanced.
        "<a title=\"x\">",
        "<p title='\">'>",
        "<p title=\">\">\"",
        // Raw-text elements: the browser ends them at their close tag,
        // whatever `<!--` they hold.
        "<style><!--</style>",
        "<style>\"</style>",
        "<textarea><!--</textarea>",
        "<title><!--</title>",
        "<xmp><!--</xmp>",
        "<noscript><!--</noscript>",
        "<math><style><!--</style>",
    ];

    // Devin finding (security, fail-open): a comment containing a quote left
    // the scanner inside a quoted value, so attributes on every later element
    // went unsanitized. No construct before an element may change what is
    // done to it.
    #[test]
    fn test_issue_328_no_construct_hides_a_following_element() {
        let payload = "<img src=x onerror=alert(1)>\
                       <a href=\"javascript:alert(1)\">x</a>\
                       <a href='JaVaScRiPt:alert(1)'>x</a>\
                       <img src=data:text/html,x onload=alert(2)>\
                       <img src=\"data:text/html,x\" ONCLICK = \"alert(3)\">";
        let mut failures = Vec::new();
        for prefix in PREFIXES {
            for (label, input) in [
                ("bare", format!("{prefix}{payload}")),
                ("nested", format!("<div>{prefix}{payload}</div>")),
                ("repeated", format!("{prefix}{prefix}{payload}")),
                ("suffix", format!("{prefix}{payload}{prefix}{payload}")),
            ] {
                // Only a `<div>` makes the input an HTML block; anything else
                // is a paragraph, where the markup is escaped text.
                let mut outs = vec![("sanitize", crate::sanitize::sanitize_html(&input))];
                if label == "nested" {
                    outs.push(("pipeline", markdown_to_html_via_blocks(&input)));
                }
                for (stage, out) in outs {
                    let lower = out.to_ascii_lowercase();
                    if ["onerror", "onload", "onclick", "javascript:", "data:"]
                        .iter()
                        .any(|b| lower.contains(b))
                    {
                        failures.push(format!("{stage}/{label} {prefix:?} -> {out:?}"));
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{} leaks, first 5:\n{}",
            failures.len(),
            failures
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    // A construct before an element must not disturb it: comments stay,
    // the other non-tag constructs are deleted, and a following benign
    // element is left byte for byte.
    #[test]
    fn test_issue_328_constructs_do_not_disturb_following_markup() {
        let after = "<p title=\"a only\" class=b>t</p>";
        for comment in ["<!-- \" -->", "<!-->", "<!--->", "<!---->", "<!-- a --!>"] {
            assert_eq!(
                crate::sanitize::sanitize_html(&format!("{comment}{after}")),
                format!("{comment}{after}")
            );
        }
        for gone in [
            "<![CDATA[ ' ]]>",
            "<?x \" ?>",
            "<!x \">",
            "</x \">",
            "<!DOCTYPE html>",
            "</>",
            "</ x>",
        ] {
            let out = crate::sanitize::sanitize_html(&format!("{gone}{after}"));
            assert!(out.ends_with(after), "{gone:?} -> {out:?}");
            assert!(
                !out.contains("<!") && !out.contains("<?"),
                "{gone:?} -> {out:?}"
            );
        }
        // An unclosed comment or tag is dropped, never carried into what
        // is concatenated after this fragment.
        assert_eq!(crate::sanitize::sanitize_html("a<!-- \" b"), "a");
        assert_eq!(crate::sanitize::sanitize_html("a<b title=\"x"), "a");
        assert_eq!(crate::sanitize::sanitize_html("a<b title=x"), "a");
        assert_eq!(crate::sanitize::sanitize_html("a</b title=\"x"), "a");
    }

    // Raw-text elements are removed with their content, so a quote or `<!--`
    // opened inside one cannot hide a tag after it; RCDATA elements keep their
    // text with `<` escaped (read as markup by `<math>`, inert either way).
    #[test]
    fn test_issue_328_text_elements_cannot_hide_a_following_tag() {
        let cases = [
            (
                "<style><a title=\"</style><img src=x onerror=alert(1)> \"></style>",
                "<img src=x > \"></style>",
            ),
            (
                "<math><style><a t=\" </style> \" onerror=alert(1)>",
                "<math> \" onerror=alert(1)>",
            ),
            (
                "<style><!--</style><img src=x onerror=alert(1)>-->",
                "<img src=x >-->",
            ),
            (
                "<TEXTAREA><img src = \"data:x\"></TeXtArEa >",
                "<TEXTAREA>&lt;img src = \"data:x\"></TeXtArEa >",
            ),
            (
                "<title></titlex><b onclick=x></title/><b onclick=x>",
                "<title>&lt;/titlex>&lt;b onclick=x></title/><b >",
            ),
            ("<xmp><i onclick=x></xmp>", ""),
            // No closer: only the open tag goes, the rest is ordinary markup.
            ("<xmp><i onclick=x>", "<i >"),
        ];
        for (input, want) in cases {
            assert_eq!(crate::sanitize::sanitize_html(input), want, "{input:?}");
        }
        // The text of a textarea reads back exactly as typed.
        assert_eq!(
            crate::sanitize::sanitize_html("<textarea><img src = \"data:x\"></textarea>"),
            "<textarea>&lt;img src = \"data:x\"></textarea>"
        );
    }

    const FORBIDDEN_ELEMENTS: [&str; 14] = [
        "script",
        "iframe",
        "object",
        "form",
        "svg",
        "style",
        "xmp",
        "noembed",
        "noframes",
        "noscript",
        "plaintext",
        "embed",
        "base",
        "meta",
    ];

    /// Why `out` is not safe to hand to a browser, if it is not: a forbidden
    /// element opener, or an event handler / dangerous scheme inside a tag.
    fn unsafe_reason(out: &str) -> Option<String> {
        let lower = out.to_ascii_lowercase();
        let bytes = lower.as_bytes();
        for (at, _) in lower.match_indices('<') {
            let rest = lower.get(at + 1..).unwrap_or_default();
            for name in FORBIDDEN_ELEMENTS {
                if let Some(after) = rest.strip_prefix(name) {
                    let delim = after.bytes().next();
                    if delim.is_none_or(|b| b == b'>' || b == b'/' || b.is_ascii_whitespace()) {
                        return Some(format!("forbidden element <{name}"));
                    }
                }
            }
            if bytes.get(at + 1).is_some_and(u8::is_ascii_alphabetic) {
                let tag = rest.split('>').next().unwrap_or(rest);
                for bad in ["onerror", "onload", "onclick", "javascript:", "data:"] {
                    if tag.contains(bad) {
                        return Some(format!("tag carries {bad}"));
                    }
                }
            }
        }
        None
    }

    // Devin finding (security, fail-open): removing a declaration (or a
    // forbidden element) can join the text around it into a new tag, e.g.
    // `<<!x>iframe ...>`. Whatever a pass removes, nothing forbidden may be
    // left once sanitizing is done.
    #[test]
    fn test_issue_328_removals_never_form_a_forbidden_tag() {
        let constructs = [
            "<!x>",
            "<!>",
            "<!DOCTYPE html>",
            "<![CDATA[x]]>",
            "<?x>",
            "<?x?>",
            "</ x>",
            "</>",
            "<!x \">",
            "<!-- unclosed",
            "<script>q</script>",
            "<svg>q</svg>",
            "<form>q</form>",
            "<style>q</style>",
            "<xmp>q</xmp>",
            "<noscript>q</noscript>",
            "<embed>",
            "<meta>",
            "<base>",
            "<iframe>q</iframe>",
            "<object>q</object>",
            "<plaintext>q</plaintext>",
        ];
        let mut inputs: Vec<String> = Vec::new();
        for name in FORBIDDEN_ELEMENTS {
            let tail = format!(" src=\"javascript:alert(1)\" onerror=alert(1)>x</{name}>");
            for c in constructs {
                inputs.push(format!("<{c}{name}{tail}"));
                inputs.push(format!("<{c}{c}{name}{tail}"));
                inputs.push(format!("<<{c}{name}{tail}"));
                inputs.push(format!("<<<{c}{c}{name}{tail}"));
                inputs.push(format!("<<{c}<{c}{name}{tail}"));
                let (a, b) = name.split_at(name.len() / 2);
                inputs.push(format!("<{a}{c}{b}{tail}"));
                inputs.push(format!("<{c}<{a}{c}{b}{tail}"));
                inputs.push(format!("</{c}{name}{tail}"));
            }
        }
        // The literal shapes from the review.
        for s in [
            "<<!x>iframe src=\"javascript:alert(1)\" onerror=alert(1)>",
            "<ifr<!x>ame onerror=alert(1)>",
            "<<!x>script>alert(1)</script>",
            "<<?x>iframe onerror=alert(1)>",
            "<<<!x>!x>iframe onerror=alert(1)>",
            "<</ x>iframe onerror=alert(1)>",
            "<<script>q</script>iframe onerror=alert(1)>",
            "<<svg>q</svg>iframe onerror=alert(1)>",
        ] {
            inputs.push(s.to_string());
        }
        let mut failures = Vec::new();
        for input in &inputs {
            let direct = crate::sanitize::sanitize_html(input);
            let piped = markdown_to_html_via_blocks(&format!("<div>{input}</div>"));
            for (stage, out) in [("sanitize", direct.clone()), ("pipeline", piped)] {
                if let Some(why) = unsafe_reason(&out) {
                    failures.push(format!("{stage}: {why}: {input:?} -> {out:?}"));
                }
            }
            // Settled: sanitizing its own output changes nothing.
            if crate::sanitize::sanitize_html(&direct) != direct {
                failures.push(format!("not a fixed point: {input:?} -> {direct:?}"));
            }
        }
        assert!(
            failures.is_empty(),
            "{} failures of {} inputs, first 5:\n{}",
            failures.len(),
            inputs.len(),
            failures
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    // Input that keeps changing under repeated sanitizing is made inert, not
    // returned half-processed: with a budget of one pass the nested element
    // below is still revealing a new tag, so every `<` is escaped.
    #[test]
    fn test_issue_328_unsettled_output_is_escaped() {
        let input = "<<svg>q</svg>iframe src=x onerror=alert(1)>";
        let out = crate::sanitize::sanitize_with_limit(input, 1);
        assert!(!out.contains('<'), "{out:?}");
        // With the real budget it settles and the element is gone.
        let out = crate::sanitize::sanitize_html(input);
        assert!(unsafe_reason(&out).is_none(), "{out:?}");
        // Deep nesting terminates and stays safe.
        let mut deep = String::from("<iframe onerror=alert(1)>");
        for _ in 0..200 {
            deep = format!("<<!x>{deep}");
        }
        let out = crate::sanitize::sanitize_html(&deep);
        assert!(unsafe_reason(&out).is_none(), "{out:?}");
        // Benign input settles on the first pass: nothing is escaped.
        let benign = "<p class=\"a\">1 &lt; 2 <b>x</b><!-- c --></p>";
        assert_eq!(crate::sanitize::sanitize_html(benign), benign);
    }

    // Devin finding: with no closer anywhere, every opener searched to the
    // end of the text (quadratic).
    #[test]
    fn test_issue_328_missing_closers_are_linear() {
        let n = 50_000;
        let mut inputs = Vec::new();
        for name in ["script", "form", "style"] {
            for sep in [" ", "\x0c", "\r"] {
                inputs.push(format!("<{name}{sep}>").repeat(n));
            }
            inputs.push(format!("<{name} x=\"y\">").repeat(n));
            inputs.push(format!("<{name}>").repeat(n));
        }
        for input in &inputs {
            let out = crate::sanitize::sanitize_html(input);
            assert!(unsafe_reason(&out).is_none());
        }
    }

    // Devin finding: browsers do not decode entities in raw-text elements,
    // so escaping their `<` corrupts CSS and displayed text. These elements
    // are dropped whole instead; the RCDATA ones (textarea, title) decode
    // entities, so escaping stays invisible there.
    #[test]
    fn test_issue_328_raw_text_elements_are_removed_with_content() {
        for name in [
            "style",
            "xmp",
            "noembed",
            "noframes",
            "noscript",
            "plaintext",
        ] {
            for (input, want) in [
                (format!("a<{name}>x < y</{name}>b"), "ab"),
                (format!("a<{}>x < y</{}>b", name.to_uppercase(), name), "ab"),
                (format!("a<{name} id=1>q</{name} >b"), "ab"),
                (format!("a<{name}/>b"), "ab"),
            ] {
                assert_eq!(crate::sanitize::sanitize_html(&input), want, "{input:?}");
            }
        }
        // `<` in CSS is gone with the element, not turned into `&lt;`.
        let out = crate::sanitize::sanitize_html("<p>x</p><style>a[b=\"<\"]{c:d}</style><p>y</p>");
        assert_eq!(out, "<p>x</p><p>y</p>");
        // RCDATA elements stay, with their `<` escaped (decoded on display).
        assert_eq!(
            crate::sanitize::sanitize_html("<textarea>1 < 2</textarea><title>a<b</title>"),
            "<textarea>1 &lt; 2</textarea><title>a&lt;b</title>"
        );
    }

    // Devin finding: a closer the browser does not read as markup (inside a
    // comment, a quoted attribute value, a text element, a raw-text child, or
    // an unquoted attribute value) was taken as the end of a stripped element,
    // so the content after it was left behind.
    #[test]
    fn test_issue_328_fake_closers_do_not_end_stripped_elements() {
        // Elements whose content is markup: a fake closer can hide anywhere in it.
        for name in ["form", "object", "svg"] {
            let fakes = [
                format!("<!-- </{name}> -->"),
                format!("<!-- <script>x</{name}>y</script> -->"),
                format!("<!--x--!></{name}-->"),
                format!("<i title=\"</{name}>\">k</i>"),
                format!("<i title='</{name}>'>k</i>"),
                format!("<i a=</{name}>>k</i>"),
                format!("<textarea></{name}></textarea>"),
                format!("<title></{name}></title>"),
                format!("<TEXTAREA></{}></TEXTAREA>", name.to_uppercase()),
            ];
            for fake in &fakes {
                for opener in [
                    format!("<{name}>"),
                    format!("<{name} data-x=\"</{name}>\">"),
                    format!("<{name} data-x='</{name}>'>"),
                    format!("<{name} data-x=</{name}>>"),
                ] {
                    let input = format!("a{opener}{fake}LEAK<b>LEAK</b></{name}>c");
                    assert_eq!(crate::sanitize::sanitize_html(&input), "ac", "{input:?}");
                    let input = format!("a{opener}x{fake}LEAK</{name} >c<p>ok</p>");
                    assert_eq!(
                        crate::sanitize::sanitize_html(&input),
                        "ac<p>ok</p>",
                        "{input:?}"
                    );
                }
            }
        }
        // Raw-text children of a form/object hold their closers as text.
        for name in ["form", "object"] {
            for child in ["style", "xmp", "noembed", "noframes", "noscript"] {
                let input = format!("a<{name}><{child}></{name}>LEAK</{child}>LEAK</{name}>c");
                assert_eq!(crate::sanitize::sanitize_html(&input), "ac", "{input:?}");
            }
        }
        // Raw-text elements end at their own closer, not at another one.
        for name in [
            "script", "iframe", "style", "xmp", "noembed", "noframes", "noscript",
        ] {
            let input = format!("a<{name}></p></form></svg>LEAK</{name}>c");
            assert_eq!(crate::sanitize::sanitize_html(&input), "ac", "{input:?}");
        }
        // A real closer after a fake one still ends the element, and nothing
        // past it is touched.
        assert_eq!(
            crate::sanitize::sanitize_html(
                "<form><!-- </form> -->x</form><p>keep &amp; <!-- </form> --></p>"
            ),
            "<p>keep &amp; <!-- </form> --></p>"
        );
    }

    // Devin finding: `find_closing_tag` took any genuine tag start followed by
    // the name two chars later as the closer, so `<xform>` (an opening tag
    // that merely ends in the name) ended a stripped `<form>` and the rest of
    // its content stayed. A closer is `<`, `/`, the exact name, then a space,
    // `/` or `>`; an opener is `<`, the exact name, then the same.
    #[test]
    fn test_issue_328_lookalike_tags_do_not_end_or_start_stripped_elements() {
        for name in crate::sanitize::STRIP_WITH_CONTENT {
            let upper = name.to_uppercase();
            let lookalikes = [
                format!("<x{name}>"),
                format!("<x{name} a=1>"),
                format!("<x{name}/>"),
                format!("</x{name}>"),
                format!("<{name}-x>"),
                format!("<{name}x>"),
                format!("</{name}-x>"),
                format!("</{name}x>"),
                format!("<x:{name}>"),
                format!("</x:{name}>"),
                format!("<x{upper}>"),
                format!("<{upper}-x>"),
                format!("</{upper}x>"),
            ];
            for look in &lookalikes {
                for (open, close) in [
                    (format!("<{name}>"), format!("</{name}>")),
                    (format!("<{upper}>"), format!("</{name} >")),
                    (format!("<{name} id=1>"), format!("</{upper}/>")),
                ] {
                    let input = format!("a{open}{look}LEAK<b>LEAK</b>{look}LEAK{close}c<p>ok</p>");
                    assert_eq!(
                        crate::sanitize::sanitize_html(&input),
                        "ac<p>ok</p>",
                        "{input:?}"
                    );
                    // A look-alike alone, outside any element, is not touched
                    // and never starts a strip.
                    let input = format!("a{look}keep<p>ok</p>");
                    assert_eq!(crate::sanitize::sanitize_html(&input), input, "{input:?}");
                }
            }
        }
        // Through the whole Markdown pipeline.
        let html =
            markdown_to_html_via_blocks("<form><xform>LEAK</xform>LEAK<b>LEAK</b></form>after");
        assert!(!html.contains("LEAK"), "{html}");
        assert!(html.contains("after"), "{html}");
    }

    // Devin finding: consecutive `=` at an attribute boundary was rescanned
    // and copied once per char (quadratic).
    #[test]
    fn test_issue_328_stray_equals_signs_are_linear() {
        let n = 100_000;
        let eq = "=".repeat(n);
        let inputs = [
            format!("<a {eq}>x</a>"),
            format!("<a b{eq}>x</a>"),
            format!("<a {eq}\"{eq}>x</a>"),
            format!("<a b = {eq} c>x</a>"),
            format!("<a {}>x</a>", "= ".repeat(n)),
            format!("<a {}>x</a>", "a=".repeat(n)),
            format!("<svg {eq}>x</svg>"),
            format!("<embed {eq}>"),
        ];
        for input in &inputs {
            let out = crate::sanitize::sanitize_html(input);
            assert!(out.len() <= input.len());
        }
    }

    // Devin finding: `data-src = "data:..."` had its value replaced with `#`.
    #[test]
    fn test_issue_328_only_exact_url_attributes_are_neutered() {
        let same = [
            "<img data-src = \"data:image/gif;base64,AAAA\">",
            "<img data-src=\"data:image/gif;base64,AAAA\">",
            "<a data-href = javascript:x>",
            "<img srcset=\"data:x 1x\" nosrc=data:x>",
            "<div data-src\t=\t'data:x'>",
        ];
        for s in same {
            assert_eq!(crate::sanitize::sanitize_html(s), s);
        }
        let neutered = [
            (
                "<img src = \"data:image/gif;base64,AAAA\">",
                "<img src = \"#\">",
            ),
            ("<a HREF\n=\n' javascript:x'>", "<a HREF\n=\n'#'>"),
            (
                "<img data-src = \"data:x\" SRC = data:y>",
                "<img data-src = \"data:x\" SRC = #>",
            ),
        ];
        for (input, want) in neutered {
            assert_eq!(crate::sanitize::sanitize_html(input), want);
        }
    }

    // Devin finding: a multiline `<embed>` with `>` in a quoted value left
    // part of the tag behind as text.
    #[test]
    fn test_issue_328_quoted_gt_does_not_end_a_stripped_tag() {
        let cases = [
            ("<embed\n src=\"/manual.pdf\" title=\"Pages > 10\">", ""),
            ("a<embed\tsrc='x' title='>'/>b", "ab"),
            ("a<meta\r\ncontent=\"a>b\" http-equiv=refresh>b", "ab"),
            ("a<base href=\">\">b", "ab"),
            ("a<svg\n title=\"x>y\" onload=alert(1)>b", "ab"),
            ("a<embed title=\">\"></embed title=\">\">b", "ab"),
        ];
        for (input, want) in cases {
            assert_eq!(crate::sanitize::sanitize_html(input), want, "{input:?}");
        }
        let html = markdown_to_html_via_blocks(
            "<div>\n<embed\n src=\"/m.pdf\" title=\"Pages > 10\">\n</div>",
        );
        assert!(!html.contains("10\""), "got: {html}");
        assert!(!html.contains("embed"), "got: {html}");
    }

    const STRIPPED_NAMES: [&str; 14] = [
        "script",
        "iframe",
        "object",
        "form",
        "svg",
        "style",
        "xmp",
        "noembed",
        "noframes",
        "noscript",
        "plaintext",
        "embed",
        "base",
        "meta",
    ];

    // Devin finding: `<p title="<base href='">after</p>` lost everything after
    // the `<base`, because the strippers matched `<name` inside a quoted
    // attribute value of another tag and then ran its (quote-aware) end
    // search from inside the value, into the unmatched inner quote. Text in an
    // attribute value is not markup: such input is safe and must come back
    // byte for byte, with everything after it.
    #[test]
    fn test_issue_328_tag_like_text_in_attribute_values_is_not_stripped() {
        for name in STRIPPED_NAMES {
            // Inner texts that look like an opening, closing or self-closing
            // tag of a stripped element; those with a quote leave it unmatched.
            // `q` is the host attribute's quote, the inner quote is the other.
            for (q, other) in [('"', '\''), ('\'', '"')] {
                let inners = [
                    format!("<{name}>"),
                    format!("<{name} x>"),
                    format!("<{name}/>"),
                    format!("</{name}>"),
                    format!("<{name} x={other}"),
                    format!("<{name} x={other}y"),
                    format!("<{name}/x={other}"),
                    format!("</{name} x={other}"),
                    format!("<{name} a=b x={other}>"),
                    format!("<{name}\n x={other}\n"),
                    format!("<{name} x={other}> <{name}"),
                    format!("<{name}></{name}"),
                ];
                for inner in &inners {
                    let hosts = [
                        format!("<p title={q}{inner}{q}>after</p>"),
                        format!("<a title={q}{inner}{q} href=\"/x\">link <b>b</b></a> tail"),
                        format!("<div class=k alt={q}{inner}{q} id=i>x <i>y</i></div><br>z"),
                        format!("<p title={q}{inner}{q}>a</p><p title={q}{inner}{q}>b</p>"),
                    ];
                    for input in hosts {
                        assert_eq!(crate::sanitize::sanitize_html(&input), input, "{input:?}");
                        let html = markdown_to_html_via_blocks(&format!("<div>\n{input}\n</div>"));
                        assert!(html.contains(&input), "pipeline {input:?} -> {html:?}");
                    }
                }
            }
        }

        // Real elements next to such text are still stripped, and only they.
        for name in STRIPPED_NAMES {
            let host = format!("<p title=\"<{name} x='\">a</p>");
            let real = if matches!(name, "embed" | "base" | "meta") {
                format!("<{name} href=\"/x\">")
            } else {
                format!("<{name}>evil</{name}>")
            };
            for input in [
                format!("{host}{real}b"),
                format!("{real}{host}b"),
                format!("{host}{real}{host}b"),
            ] {
                let want = input.replace(&real, "");
                assert_eq!(crate::sanitize::sanitize_html(&input), want, "{input:?}");
            }
        }

        // A comment is not markup either; it is kept as is.
        for input in [
            "<!-- <script x=' --><p>after</p>",
            "<!-- </base x=\" --><p>after</p>",
        ] {
            assert_eq!(crate::sanitize::sanitize_html(input), input, "{input:?}");
        }
    }

    // A tokenizer that hides nothing: where a browser sees a real forbidden
    // element (after a raw-text or text element, after a comment, after many
    // blocks that each confuse a naive scan), it must be removed too.
    #[test]
    fn test_issue_328_real_elements_are_still_found_after_confusing_text() {
        let tail = "<iframe src=x></iframe><script>alert(1)</script><base href=x><svg onload=a><form><object></object>";
        let confusing = [
            "<textarea><p title=\"</textarea>",
            "<title><p title='</title>",
            "<style>a{content:\"<b x='\"}</style>",
            "<script>var a=\"<b x='\";</script>",
            "<xmp><b x='</xmp>",
            "<noscript><b x=\"</noscript>",
            "<iframe><b x='</iframe>",
            "<!-- <b x=' -->",
            "<p title=\"<b x='\">t</p>",
            "<p title='<b x=\"'>t</p>",
        ];
        for c in confusing {
            let out = crate::sanitize::sanitize_html(&format!("{c}{tail}after"));
            if let Some(why) = unsafe_reason(&out) {
                panic!("{c:?}: {why}: {out:?}");
            }
            assert!(out.ends_with("after"), "{c:?} -> {out:?}");
            let lower = out.to_ascii_lowercase();
            for name in STRIPPED_NAMES {
                assert!(
                    !lower.contains(&format!("<{name}")),
                    "{c:?} left <{name}: {out:?}"
                );
            }
        }

        // Many blocks that each hide what follows from a naive scan must not
        // run into the pass limit (which would escape the whole input).
        let many = "<script>\"<b x='</script>".repeat(40);
        assert_eq!(
            crate::sanitize::sanitize_html(&format!("{many}<i>ok</i>")),
            "<i>ok</i>"
        );
    }

    // Obfuscated schemes: a browser decodes character references in an
    // attribute value and drops tab/LF/CR and leading C0 controls/spaces when
    // it resolves a URL, so the check must see the value the same way.
    const OBFUSCATED_URIS: &[&str] = &[
        "java&#9;script:alert(1)",
        "java&#09;script:alert(1)",
        "java&#x9;script:alert(1)",
        "java&#x09;script:alert(1)",
        "java&#10;script:alert(1)",
        "java&#13;script:alert(1)",
        "java&Tab;script:alert(1)",
        "java&NewLine;script:alert(1)",
        "jav\tascript:alert(1)",
        "jav\nascript:alert(1)",
        "jav\rascript:alert(1)",
        "java\t\n\rscript:alert(1)",
        " javascript:alert(1)",
        "\tjavascript:alert(1)",
        "\n\n  javascript:alert(1)",
        "\u{0}javascript:alert(1)",
        "\u{1}\u{1f} javascript:alert(1)",
        "&#x6A;avascript:alert(1)",
        "&#x6a;avascript:alert(1)",
        "&#106;avascript:alert(1)",
        "&#106avascript:alert(1)",
        "&#x6A&#x61vascript:alert(1)",
        "&#0000106;avascript:alert(1)",
        "&#x0000006A;avascript:alert(1)",
        "javascript&colon;alert(1)",
        "javascript&#58;alert(1)",
        "javascript&#x3a;alert(1)",
        "javascript&#58alert(1)",
        "JaVaScRiPt:alert(1)",
        "JAVASCRIPT&colon;alert(1)",
        "&#74;&#97;&#86;&#65;&#83;&#67;&#82;&#73;&#80;&#84;&#58;alert(1)",
        "vbscript:msgbox(1)",
        "&#x76;bscript&colon;msgbox(1)",
        "&#9;&#32;&#x64;ata&colon;text/html,<b>x</b>",
        // Encoded C0 controls and spaces are skipped too (Devin finding: only
        // these, not Unicode whitespace; see the benign table).
        "&#32;javascript:alert(1)",
        "&#x20;&#x1;data:text/html,x",
        "&#x1f;javascript:alert(1)",
        "&#9;&#10;&#13;&#1;&#32;vbscript:x",
    ];

    // Benign values must come through byte for byte.
    const BENIGN_URIS: &[&str] = &[
        "https://a.b/java script",
        "https://a.b/java&#9;script:x",
        "#javascript",
        "#javascript:alert(1)",
        "/data:x",
        "./javascript:x",
        "mailto:a@b.c",
        "mailto:a@b.c?subject=javascript:",
        "tel:+123",
        "http://e.test/?q=data:x",
        "/path/javascript&colon;x",
        "javascripts:x",
        "java script:x",
        "javascript",
        "jav&#97;",
        "&amp;#106;avascript:x",
        "&amp;javascript:x",
        "a&#x;b&#;c&bogus;",
        "x?a=1&b=2&amp;c=3",
        "datax:y",
        "https://e.test/a?b=c#d",
        "",
        // A browser strips only C0 controls and U+0020 before the scheme, so
        // a leading U+00A0 or other Unicode space makes these relative paths
        // (the scheme-start state needs an ASCII letter first). Devin finding:
        // `&#160;data:notes.html` was replaced by `#`.
        "&#160;data:notes.html",
        "&#xA0;data:notes.html",
        "&#xa0;javascript:x",
        "\u{a0}javascript:x",
        "\u{a0}data:notes.html",
        "\u{2003}vbscript:x",
        "\u{85}javascript:x",
        "&#x2028;javascript:x",
        "&#8195;data:x",
    ];

    // Unquoted values end at whitespace or `>` and cannot hold quotes.
    fn can_be_unquoted(v: &str) -> bool {
        !v.is_empty()
            && !v.chars().any(|c| {
                crate::sanitize::scan::is_html_space(c)
                    || matches!(c, '>' | '"' | '\'' | '=' | '`' | '<')
            })
    }

    // (attribute-bearing tag templates: tag, attribute)
    const URL_ATTRS: [(&str, &str); 3] = [("a", "href"), ("img", "src"), ("use", "xlink:href")];

    #[test]
    fn test_issue_328_obfuscated_schemes_are_neutered() {
        for &value in OBFUSCATED_URIS {
            for (tag, attr) in URL_ATTRS {
                let mut shapes = vec![
                    (
                        format!("<{tag} {attr}=\"{value}\">"),
                        format!("<{tag} {attr}=\"#\">"),
                    ),
                    (
                        format!("<{tag} {attr}='{value}'>"),
                        format!("<{tag} {attr}='#'>"),
                    ),
                    (
                        format!(
                            "<{tag} ID=\"i\" {} = \"{value}\" alt=\"j\">",
                            attr.to_uppercase()
                        ),
                        format!("<{tag} ID=\"i\" {} = \"#\" alt=\"j\">", attr.to_uppercase()),
                    ),
                ];
                if can_be_unquoted(value) {
                    shapes.push((
                        format!("<{tag} {attr}={value}>"),
                        format!("<{tag} {attr}=#>"),
                    ));
                    shapes.push((
                        format!("<{tag} {attr}={value} alt=x>"),
                        format!("<{tag} {attr}=# alt=x>"),
                    ));
                }
                for (input, want) in shapes {
                    assert_eq!(
                        crate::sanitize::sanitize_html(&input),
                        want,
                        "sanitize_html {input:?}"
                    );
                    // A blank line would end the markdown HTML block.
                    if input.contains("\n\n") {
                        continue;
                    }
                    let html = markdown_to_html_via_blocks(&format!("<div>\n{input}\n</div>"));
                    assert!(html.contains(&want), "pipeline {input:?} -> {html:?}");
                }
            }
        }
    }

    #[test]
    fn test_issue_328_benign_urls_are_unchanged() {
        for &value in BENIGN_URIS {
            for (tag, attr) in URL_ATTRS {
                let mut shapes = vec![
                    format!("<{tag} {attr}=\"{value}\">"),
                    format!("<{tag} {attr}='{value}'>"),
                ];
                if can_be_unquoted(value) {
                    shapes.push(format!("<{tag} {attr}={value}>"));
                }
                for input in shapes {
                    assert_eq!(crate::sanitize::sanitize_html(&input), input, "{input:?}");
                    let html = markdown_to_html_via_blocks(&format!("<div>\n{input}\n</div>"));
                    assert!(html.contains(&input), "pipeline {input:?} -> {html:?}");
                }
            }
        }
    }

    // Markdown link/image destinations go through `sanitize_url`; a raw tab or
    // newline inside the scheme is dropped by the browser there too.
    #[test]
    fn test_issue_328_markdown_destinations_with_hidden_scheme_chars() {
        for url in [
            "jav\tascript:alert(1)",
            "\u{1} javascript:alert(1)",
            "vbscript:x",
            "da\tta:text/html,x",
        ] {
            assert_eq!(crate::sanitize::sanitize_url(url), "#", "{url:?}");
        }
        for url in [
            "https://a.b/java script",
            "#javascript",
            "/data:x",
            "mailto:a@b.c",
            "a&#106;b",
            "\u{a0}data:notes.html",
            "\u{2028}javascript:x",
        ] {
            assert_eq!(crate::sanitize::sanitize_url(url), url, "{url:?}");
        }
    }

    // Devin finding "Style removal stops at prefixes": a tag name ends at
    // whitespace, `/` or `>`. `</stylesheet>` does not close `<style>`, and
    // `<styles>` / `</basement>` are other elements that must be left alone.
    #[test]
    fn test_issue_328_tag_names_match_whole_names_only() {
        for name in FORBIDDEN_ELEMENTS {
            let with_content = !matches!(name, "embed" | "base" | "meta");
            for suffix in ["sheet", "x", "-a", "9", "\u{e9}"] {
                // A longer closer name is text in the element's content.
                if with_content {
                    for end in [">", " >", "/>", "\t>", "\n>"] {
                        let input = format!("<{name}>a</{name}{suffix}>b</{name}{end}after");
                        assert_eq!(crate::sanitize::sanitize_html(&input), "after", "{input:?}");
                    }
                    // Another element's opener is not ours.
                    let other = format!("<{name}{suffix}>keep</{name}{suffix}>");
                    assert_eq!(crate::sanitize::sanitize_html(&other), other, "{other:?}");
                } else {
                    let other = format!("<p>a</{name}{suffix}>b<{name}{suffix}>c</p>");
                    assert_eq!(crate::sanitize::sanitize_html(&other), other, "{other:?}");
                }
            }
        }
        // Same through the whole pipeline, with Markdown after the element.
        let md = "<style>\na{}\n</stylesheet>\nb{}\n</style>\n\nafter *x*";
        let html = markdown_to_html_via_blocks(md);
        assert!(!html.contains("a{}") && !html.contains("b{}"), "{html}");
        assert!(html.contains("<em>x</em>"), "{html}");
        // An unterminated closer at the end of the text still closes the element.
        assert_eq!(crate::sanitize::sanitize_html("<style>a{}</style"), "");
        assert_eq!(crate::sanitize::sanitize_html("<p>x</p></base"), "<p>x</p>");
    }

    // Devin finding "Literal textarea content deleted": text typed into a
    // textarea or title is text, even when it looks like a forbidden element.
    #[test]
    fn test_issue_328_forbidden_looking_text_in_text_elements_is_kept() {
        for host in ["textarea", "title"] {
            for inner in [
                "<style>a{}</style>",
                "<script>x</script>",
                "<iframe src=x></iframe>",
                "<base href=x>",
                "</meta>",
                "<svg/onload=x>",
            ] {
                let input = format!("<{host}>{inner}</{host}>");
                let want = format!("<{host}>{}</{host}>", inner.replace('<', "&lt;"));
                assert_eq!(crate::sanitize::sanitize_html(&input), want, "{input:?}");
                assert!(unsafe_reason(&crate::sanitize::sanitize_html(&input)).is_none());
            }
        }
        assert_eq!(
            crate::sanitize::sanitize_html(
                "<textarea><style>a{}</style></textarea><style>b{}</style>c"
            ),
            "<textarea>&lt;style>a{}&lt;/style></textarea>c"
        );
    }

    // Devin finding "Blank lines expose stylesheet text": a `<style>`, `<script>`
    // or `<pre>` HTML block ends at its closing tag, not at a blank line
    // (CommonMark HTML block type 1), so the sanitizer sees the element whole.
    #[test]
    fn test_issue_328_raw_text_blocks_may_contain_blank_lines() {
        for name in ["style", "script"] {
            let md = format!(
                "<{name}>\np {{ color: red; }}\n\n\n  a {{ color: blue; }}\n</{name}>\nafter *x*"
            );
            let html = markdown_to_html_via_blocks(&md);
            assert!(!html.contains("color"), "{name}: {html}");
            assert!(html.contains("<em>x</em>"), "{name}: {html}");
            assert!(unsafe_reason(&html).is_none(), "{name}: {html}");
        }
        // Closer on the first line, blank line, then Markdown: one block ends
        // at the closer line.
        let html = markdown_to_html_via_blocks("<style>a{}</style>\n\n**b**");
        assert_eq!(html, "<p><strong>b</strong></p>\n");
        // `<pre>` keeps its blank lines in one block as well.
        let html = markdown_to_html_via_blocks("<pre>\none\n\ntwo\n</pre>\n\n**b**");
        assert!(html.contains("one\n\ntwo"), "{html}");
        assert!(html.ends_with("<p><strong>b</strong></p>\n"), "{html}");
        // Nothing the block holds can hide a forbidden element that follows it.
        let html = markdown_to_html_via_blocks(
            "<style>\na{}\n\n</style>\n<img src=x onerror=alert(1)>\n\n<iframe src=x></iframe>",
        );
        assert!(unsafe_reason(&html).is_none(), "{html}");
        // Without a closer the block runs to the end of the text and is
        // sanitized as a whole.
        let html = markdown_to_html_via_blocks(
            "<style>\na{}\n\n<script>alert(1)</script><img src=x onerror=alert(1)>",
        );
        assert!(unsafe_reason(&html).is_none(), "{html}");
        // A different tag that merely starts the same way is not a raw-text block.
        let html = markdown_to_html_via_blocks("<pre-x>\nA\n\n**b**");
        assert!(html.contains("<strong>b</strong>"), "{html}");
        let html = markdown_to_html_via_blocks("<styles>\nA\n\n**b**");
        assert!(html.contains("<strong>b</strong>"), "{html}");
    }

    // Devin finding: a `<style>`/`<script>` nested in a `<div>` with a blank
    // line inside it. The `<div>` is an HTML block of type 6, which ends at the
    // blank line (CommonMark 4.6), and a type-1 start inside a type-6 block
    // does not start a new block, so the element is split in two blocks, each
    // sanitized alone. The stylesheet text after the blank line is then shown
    // as text: that is CommonMark's reading, and it is inert. What must hold
    // is that no `<style>`/`<script>` element survives either half.
    #[test]
    fn test_issue_328_nested_raw_text_split_by_blank_line_stays_inert() {
        for name in ["style", "script"] {
            let md = format!(
                "<div>\n<{name}>\na {{ color: red; }}\n\nb {{ color: blue; }}\n</{name}>\n</div>\nafter"
            );
            let html = markdown_to_html_via_blocks(&md);
            let lower = html.to_ascii_lowercase();
            assert!(!lower.contains(&format!("<{name}")), "{name}: {html}");
            assert!(!lower.contains(&format!("</{name}")), "{name}: {html}");
            assert!(unsafe_reason(&html).is_none(), "{name}: {html}");
            assert!(html.contains("after"), "{name}: {html}");
        }
        // Script text that is split off is inert text, not markup.
        let html = markdown_to_html_via_blocks(
            "<div>\n<script>\nlet a = 1;\n\nalert(1);\n</script>\n</div>",
        );
        assert!(unsafe_reason(&html).is_none(), "{html}");
        assert!(!html.to_ascii_lowercase().contains("<script"), "{html}");
    }

    // Devin finding "Per-character allocations": a big block with nothing to
    // strip must not cost an allocation per character or tag. 1 MB of benign
    // HTML, with confusable (but benign) names thrown in.
    #[test]
    fn test_issue_328_large_benign_block_is_fast() {
        let unit = "<div class=\"box\" data-src=\"x\"><p>text <a href=\"https://e.x/a?b=1&amp;c=2\">link</a> \
                    <img src=\"a.png\" alt=\"x\"> <b>b</b> <styles>s</styles> <basement>q</basement></p>\
                    <!-- c --><textarea>a &lt; b</textarea></div>\n";
        let input = unit.repeat(1_000_000 / unit.len() + 1);
        assert!(input.len() >= 1_000_000);
        let out = crate::sanitize::sanitize_html(&input);
        assert_eq!(out, input);
        // The whole pipeline, as one HTML block.
        let html = markdown_to_html_via_blocks(&input);
        assert!(html.len() >= input.len() / 2);
    }

    // CommonMark 0.31.2 section 4.6, the examples that touch HTML block starts
    // and ends. Expected output is the spec's, written out by hand. (Block
    // content is passed through the sanitizer, which leaves these benign
    // inputs unchanged.)
    #[test]
    fn test_issue_328_commonmark_html_block_examples() {
        let cases: [(u32, &str, &str); 13] = [
            // 151: a closing tag of a block element starts a block.
            (151, "</div>\n*foo*\n", "</div>\n*foo*\n"),
            // 152: ... also after a blank line (the `</DIV>` is its own block).
            (
                152,
                "<DIV CLASS=\"foo\">\n\n*Markdown*\n\n</DIV>\n",
                "<DIV CLASS=\"foo\">\n<p><em>Markdown</em></p>\n</DIV>\n",
            ),
            // 169: `<pre ...>` is type 1 and runs to the line holding `</pre>`.
            (
                169,
                "<pre language=\"haskell\"><code>\nimport Text.HTML.TagSoup\n\nmain :: IO ()\nmain = print $ parseTags tags\n</code></pre>\nokay\n",
                "<pre language=\"haskell\"><code>\nimport Text.HTML.TagSoup\n\nmain :: IO ()\nmain = print $ parseTags tags\n</code></pre>\n<p>okay</p>\n",
            ),
            // 171: `<textarea>` is type 1.
            (
                171,
                "<textarea>\n\n*foo*\n\n_bar_\n\n</textarea>\n",
                "<textarea>\n\n*foo*\n\n_bar_\n\n</textarea>\n",
            ),
            // 172: the start tag may continue on the next line. (The sanitizer
            // removes `<style>` with its content, so only `okay` remains; the
            // block still ends at `</style>`, so `okay` is a paragraph.)
            (
                172,
                "<style\n  type=\"text/css\">\nh1 {color:red;}\n\np {color:blue;}\n</style>\nokay\n",
                "<p>okay</p>\n",
            ),
            // 176: the block ends at the line holding the closer.
            (
                176,
                "<style>p{color:red;}</style>\n*foo*\n",
                "<p><em>foo</em></p>\n",
            ),
            // 178: text after the closer, on its line, belongs to the block
            // (so `1. *bar*` is neither a list nor emphasis; the sanitizer
            // removes the script element itself).
            (178, "<script>\nfoo\n</script>1. *bar*\n", "1. *bar*\n"),
            // 183: four spaces of indentation is a code block, not a comment
            // block. (This crate renders a code block without the final `\n`
            // inside `<code>`; the spec's example has it.)
            (
                183,
                "  <!-- foo -->\n\n    <!-- foo -->\n",
                "  <!-- foo -->\n<pre><code>&lt;!-- foo --&gt;</code></pre>\n",
            ),
            // 184: the same for an indented `<div>`.
            (
                184,
                "  <div>\n\n    <div>\n",
                "  <div>\n<pre><code>&lt;div&gt;</code></pre>\n",
            ),
            (
                185,
                "Foo\n<div>\nbar\n</div>\n",
                "<p>Foo</p>\n<div>\nbar\n</div>\n",
            ),
            (
                186,
                "<div>\nbar\n</div>\n*foo*\n",
                "<div>\nbar\n</div>\n*foo*\n",
            ),
            (
                188,
                "<div>\n\n*Emphasized* text.\n\n</div>\n",
                "<div>\n<p><em>Emphasized</em> text.</p>\n</div>\n",
            ),
            (
                189,
                "<div>\n*Emphasized* text.\n</div>\n",
                "<div>\n*Emphasized* text.\n</div>\n",
            ),
        ];
        for (example, md, expected) in cases {
            assert_eq!(
                markdown_to_html_via_blocks(md),
                expected,
                "CommonMark example {example}: {md:?}"
            );
        }
    }

    // Devin finding "Escaped wrapper tags after preformatted blocks": a
    // wrapper's closer after a `<pre>` block starts a block of its own
    // (CommonMark type 6 begins with `</div`), so it is markup, not text.
    #[test]
    fn test_issue_328_wrapper_closer_after_pre_block_is_markup() {
        let html = markdown_to_html_via_blocks("<div>\n\n<pre>\nx\n</pre>\n</div>\n\n**b**");
        assert_eq!(
            html,
            "<div>\n<pre>\nx\n</pre>\n</div>\n<p><strong>b</strong></p>\n"
        );
        assert!(!html.contains("&lt;"), "{html}");
        // Same for the other wrapper elements, in any case.
        for name in ["div", "table", "form", "iframe", "object", "svg", "DIV"] {
            let html = markdown_to_html_via_blocks(&format!("<pre>\nx\n</pre>\n</{name}>"));
            assert!(!html.contains("&lt;"), "{name}: {html}");
        }
        // A `</div>` also interrupts a paragraph, as in CommonMark.
        let html = markdown_to_html_via_blocks("text\n</div>\nmore");
        assert_eq!(html, "<p>text</p>\n</div>\nmore\n");
    }

    // Devin finding "Indented code absorbs following Markdown": four columns
    // of indentation (spaces or a tab) make an indented code block, so an
    // indented `<style>` neither starts a raw-text block nor swallows what
    // follows it.
    #[test]
    fn test_issue_328_indented_raw_text_tags_are_code() {
        for name in ["style", "script", "pre", "textarea"] {
            for indent in ["    ", "\t"] {
                let md = format!("{indent}<{name}>\n\n# Next");
                let html = markdown_to_html_via_blocks(&md);
                assert_eq!(
                    html,
                    format!("<pre><code>&lt;{name}&gt;</code></pre>\n<h1>Next</h1>\n"),
                    "{md:?}"
                );
            }
            // Three columns is still HTML.
            let html = markdown_to_html_via_blocks(&format!("   <{name}>\n\n# Next"));
            assert!(html.contains("# Next"), "{name}: {html}");
        }
    }

    // Devin finding "Multiline pre closer gets dropped": CommonMark ends a
    // type 1 block only at `</pre>` with its `>` on the same line, so
    // `</pre\n>` does not end it. The block then runs on to a later `</pre>`
    // or the end of the text, and is sanitized as one unit.
    #[test]
    fn test_issue_328_split_closer_does_not_end_raw_text_block() {
        let html = markdown_to_html_via_blocks("<pre>\nx\n</pre\n>\n# Next\n</pre>\n# After");
        assert!(html.contains("# Next"), "{html}");
        assert!(html.ends_with("<h1>After</h1>\n"), "{html}");
        assert!(unsafe_reason(&html).is_none(), "{html}");
        // No closer at all: to the end of the text.
        let html = markdown_to_html_via_blocks("<pre>\nx\n</pre\n>\n# Next");
        assert!(html.contains("# Next"), "{html}");
        // Nothing in the longer block can hide markup or handlers.
        for tail in [
            "<script>alert(1)</script>",
            "<img src=x onerror=alert(1)>",
            "<a href=\"javascript:alert(1)\">x</a>",
            "<iframe src=x></iframe>",
        ] {
            for md in [
                format!("<pre>\n</pre\n>\n\n{tail}"),
                format!("<pre>\n</pre\n>\n\n{tail}\n</pre>\n{tail}"),
                format!("<textarea>\n</textarea\n>\n\n{tail}"),
                format!("<style>\n</style\n>\n\n{tail}"),
            ] {
                let html = markdown_to_html_via_blocks(&md);
                assert!(unsafe_reason(&html).is_none(), "{md:?} -> {html}");
            }
        }
        // The line that does carry `</pre>` (any case) ends the block.
        let html = markdown_to_html_via_blocks("<PRE>\nx\n</Pre>\n# Next");
        assert!(html.ends_with("<h1>Next</h1>\n"), "{html}");
    }

    // Devin finding "False style closer deletes content": the closer search
    // starts after the end of the opening tag, so a `</style` inside a quoted
    // (or unquoted) attribute value of the opener is not the closer. (Fixed in
    // f0590a23; pinned here for `<style>` and the other raw-text elements.)
    #[test]
    fn test_issue_328_closer_text_in_raw_text_opener_attribute_is_not_a_closer() {
        for name in ["style", "script", "xmp", "noscript"] {
            for opener in [
                format!("<{name} a=\"</{name}>\">"),
                format!("<{name} a='</{name}>'>"),
                format!("<{name} a=</{name}>>"),
                format!("<{name} a=\"</{name} \">"),
            ] {
                let input = format!("a{opener}LEAK</{name}>c<p>ok</p>");
                assert_eq!(
                    crate::sanitize::sanitize_html(&input),
                    "ac<p>ok</p>",
                    "{input:?}"
                );
            }
            // An unmatched quote in the opener never closes: a browser drops
            // the rest of the text as part of the tag, and so do we.
            let input = format!("a<p>x</p><{name} a=\"</{name}>LEAK</{name}>c");
            assert_eq!(
                crate::sanitize::sanitize_html(&input),
                "a<p>x</p>",
                "{input:?}"
            );
        }
    }
}
