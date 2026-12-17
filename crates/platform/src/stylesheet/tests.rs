use super::*;

/// Text that would end a value, a declaration or a rule, and open another.
const BREAK_OUTS: [&str; 8] = [
    "red; } body { display: none",
    "red } @import url(//evil.example/x.css); a {",
    "} * { background: url(//evil.example/p.png) } .a {",
    "red;}",
    "{",
    "a /* b",
    "red; background-image: url(//evil.example/x.png)",
    "red}",
];

fn frame(percent: f64) -> Frame {
    Frame::new(percent, Vec::new()).unwrap_or_else(|error| unreachable!("{error}"))
}

#[test]
fn every_call_is_unsupported_on_the_host() {
    assert_eq!(Stylesheet::adopt(), Err(Error::Unsupported));
    assert_eq!(
        Stylesheet::host().set_keyframes(&[]),
        Err(Error::Unsupported)
    );
}

#[test]
fn a_handle_equals_only_itself_and_its_clones() {
    let sheet = Stylesheet::host();
    assert_eq!(sheet, sheet.clone());
    assert_ne!(sheet, Stylesheet::host());
}

#[test]
fn plain_identifiers_name_a_rule() {
    for text in [
        "spin",
        "csr-anim-preview",
        "_x",
        "-moz-spin",
        "A1",
        "a_b-c9",
    ] {
        assert_eq!(
            Keyframes::new(text, Vec::new()).map(|k| k.name().to_owned()),
            Ok(text.to_owned()),
            "{text}"
        );
    }
}

#[test]
fn anything_else_is_not_a_name() {
    for text in [
        "",
        "-",
        "--x",
        "1a",
        "-1a",
        "a b",
        "a{}",
        "a}",
        "a;b",
        "a/b",
        "a.b",
        "é",
        "a\\b",
        "a\"b",
        "a(b)",
        "a\nb",
        "a,b",
        "}",
        "a } .x { color: red",
    ] {
        assert!(Keyframes::new(text, Vec::new()).is_err(), "{text:?}");
    }
}

#[test]
fn a_name_that_cannot_name_keyframes_is_refused() {
    for text in [
        "none",
        "None",
        "default",
        "initial",
        "INHERIT",
        "unset",
        "revert",
        "revert-layer",
    ] {
        assert!(Keyframes::new(text, Vec::new()).is_err(), "{text}");
    }
    assert!(Keyframes::new("none-x", Vec::new()).is_ok());
}

#[test]
fn a_name_is_taken_up_to_the_length_limit() {
    assert!(Keyframes::new(&"a".repeat(256), Vec::new()).is_ok());
    assert!(Keyframes::new(&"a".repeat(257), Vec::new()).is_err());
}

#[test]
fn a_rule_is_made_of_its_name_and_an_empty_block() {
    let keyframes = Keyframes::new("spin", vec![frame(0.0)]).expect("a rule");
    assert_eq!(keyframes.rule_text(), "@keyframes spin {}");
}

#[test]
fn offsets_from_0_to_100_are_percentages() {
    for (percent, text) in [
        (0.0, "0%"),
        (100.0, "100%"),
        (25.0, "25%"),
        (12.5, "12.5%"),
        (-0.0, "0%"),
    ] {
        assert_eq!(frame(percent).offset(), text);
        assert_eq!(frame(percent).rule_text(), format!("{text} {{}}"));
    }
}

#[test]
fn small_offsets_are_never_written_with_an_exponent() {
    assert_eq!(frame(1e-7).offset(), "0.0000001%");
}

#[test]
fn offsets_outside_the_range_or_not_numbers_are_refused() {
    for percent in [
        -0.1,
        100.1,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1e300,
        -1.0,
    ] {
        assert!(Frame::new(percent, Vec::new()).is_err(), "{percent}");
    }
}

#[test]
fn properties_are_lowercase_names() {
    for text in [
        "opacity",
        "background-color",
        "transform",
        "animation-timing-function",
    ] {
        assert_eq!(
            Declaration::new(text, "1").map(|d| d.property().to_owned()),
            Ok(text.to_owned())
        );
    }
    for text in [
        "", "-x", "--x", "Opacity", "opacity:", "a b", "a;b", "a}", "1a", "a1", "a{",
    ] {
        assert!(Declaration::new(text, "1").is_err(), "{text:?}");
    }
}

#[test]
fn a_value_is_kept_as_given() {
    let declaration =
        Declaration::new("transform", "translateX(10px) rotate(45deg)").expect("a value");
    assert_eq!(declaration.value(), "translateX(10px) rotate(45deg)");
    assert_eq!(
        Declaration::new("background-color", "#6366f1")
            .expect("a value")
            .value(),
        "#6366f1"
    );
}

#[test]
fn a_value_that_could_break_out_is_refused() {
    for payload in BREAK_OUTS {
        assert!(
            Declaration::new("background-color", payload).is_err(),
            "{payload:?}"
        );
    }
    for text in ["", "   ", "\n"] {
        assert!(Declaration::new("opacity", text).is_err(), "{text:?}");
    }
}

#[test]
fn a_value_is_taken_up_to_the_length_limit() {
    assert!(Declaration::new("opacity", &"1".repeat(256)).is_ok());
    assert!(Declaration::new("opacity", &"1".repeat(257)).is_err());
}

#[test]
fn what_a_frame_holds_never_reaches_the_text_the_browser_parses_as_a_rule() {
    // A value is built from a payload that validation lets through, to show
    // that even a value it let through is never part of a rule's text.
    let declaration = Declaration::new("background-color", "red").expect("a value");
    let frame = Frame::new(50.0, vec![declaration]).expect("a frame");
    let keyframes = Keyframes::new("spin", vec![frame.clone()]).expect("a rule");
    assert_eq!(frame.rule_text(), "50% {}");
    assert_eq!(keyframes.rule_text(), "@keyframes spin {}");
    assert_eq!(frame.declarations()[0].value(), "red");
}

#[test]
fn the_limits_on_frames_and_declarations_hold() {
    let one = Declaration::new("opacity", "1").expect("a declaration");
    assert!(Frame::new(0.0, vec![one.clone(); MAX_DECLARATIONS]).is_ok());
    assert!(Frame::new(0.0, vec![one; MAX_DECLARATIONS + 1]).is_err());
    assert!(Keyframes::new("a", vec![frame(0.0); MAX_FRAMES]).is_ok());
    assert!(Keyframes::new("a", vec![frame(0.0); MAX_FRAMES + 1]).is_err());
}

#[test]
fn frames_keep_the_order_given() {
    let keyframes =
        Keyframes::new("a", vec![frame(100.0), frame(0.0), frame(50.0)]).expect("a rule");
    let offsets: Vec<_> = keyframes.frames().iter().map(Frame::offset).collect();
    assert_eq!(offsets, ["100%", "0%", "50%"]);
}
