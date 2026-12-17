use super::{keep_lone_as_text, replace_lone};

#[test]
fn a_pair_is_kept_and_a_surrogate_alone_is_the_replacement_escape() {
    assert_eq!(replace_lone(r"\ud83d\ude00"), r"\ud83d\ude00");
    assert_eq!(replace_lone(r"\uD83D\uDE00"), r"\uD83D\uDE00");
    assert_eq!(replace_lone(r"\udbff\udfff"), r"\udbff\udfff");
    assert_eq!(replace_lone(r"\ud83d"), r"\ufffd");
    assert_eq!(replace_lone(r"\ude00"), r"\ufffd");
    assert_eq!(replace_lone(r"\udbff\udbff"), r"\ufffd\ufffd");
    assert_eq!(replace_lone(r"\ude00\ud83d"), r"\ufffd\ufffd");
    assert_eq!(replace_lone(r"\ud83d\u0041"), r"\ufffd\u0041");
    assert_eq!(replace_lone(r"\ud7ff\udc00"), r"\ud7ff\ufffd");
    assert_eq!(replace_lone(r"\ue000\ud800"), r"\ue000\ufffd");
    assert_eq!(replace_lone(r"\ud800\udbff\udc00"), r"\ufffd\udbff\udc00");
}

#[test]
fn a_surrogate_after_an_escaped_backslash_is_text() {
    assert_eq!(replace_lone(r"\\ud800"), r"\\ud800");
    assert_eq!(replace_lone(r"\\\ud800"), r"\\\ufffd");
    assert_eq!(replace_lone(r"\ud83d\\ude00"), r"\ufffd\\ude00");
}

#[test]
fn what_is_not_a_four_digit_escape_is_left_as_it_is() {
    for text in [
        r"\u",
        r"\ud8",
        r"\ud80g",
        r"\u+d80",
        r"\n",
        r"\",
        r"a\",
        "\\é",
        "\\😀",
        "plain",
        "",
        r"\u00e9\u0041",
        r"\ud80é",
    ] {
        assert_eq!(replace_lone(text), text, "{text}");
    }
    assert_eq!(replace_lone(r"\ud80é\ud800"), r"\ud80é\ufffd");
    assert_eq!(replace_lone("a\\ud800b"), "a\\ufffdb");
    assert_eq!(replace_lone(r"\uD800x\n"), r"\ufffdx\n");
}

#[test]
fn the_escaped_string_keeps_a_surrogate_alone_as_text_and_a_pair_as_it_is() {
    assert_eq!(keep_lone_as_text(r"\ud83d"), r"\\ud83d");
    assert_eq!(keep_lone_as_text(r"\ude00"), r"\\ude00");
    assert_eq!(keep_lone_as_text(r"\ud83d\ude00"), r"\ud83d\ude00");
    assert_eq!(keep_lone_as_text(r"\ude00\ud83d"), r"\\ude00\\ud83d");
    assert_eq!(keep_lone_as_text(r"\ud83d\\ude00"), r"\\ud83d\\ude00");
    assert_eq!(keep_lone_as_text(r"\\ud83d"), r"\\ud83d");
    assert_eq!(keep_lone_as_text(r"a\u0041\n"), r"a\u0041\n");
    assert_eq!(keep_lone_as_text(r"\ud800x"), r"\\ud800x");
}
