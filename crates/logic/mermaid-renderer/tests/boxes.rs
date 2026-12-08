//! The `box` rule, case for case with `main`'s `mermaid-auto-fix.spec.ts`.

use logic_mermaid_renderer::{Rule, suggest_fix};

const BOX_ERROR: &str = "Parse error on line 8: Expecting 'SPACE', 'NEWLINE', 'end', 'participant', 'participant_actor', 'destroy', got 'ACTOR'";

fn fixed(code: &str, error: &str) -> Option<(Rule, String)> {
    suggest_fix(code, error).map(|fix| (fix.rule, fix.source))
}

fn rule(code: &str, error: &str) -> Option<Rule> {
    suggest_fix(code, error).map(|fix| fix.rule)
}

fn one_box(color: &str) -> String {
    format!("sequenceDiagram\n    box {color} Group\n        A->>B: msg\n    end")
}

#[test]
fn a_box_with_messages_becomes_a_rect_with_its_colour_and_indent() {
    for (color, kept) in [
        ("rgba(0, 150, 255, 0.1)", "rgba(0, 150, 255, 0.1)"),
        ("rgb(200,200,200)", "rgb(200,200,200)"),
        ("RGB(1,2,3)", "RGB(1,2,3)"),
        ("#f0f0f0", "#f0f0f0"),
        ("#123456789", "#12345678"),
        ("transparent", "transparent"),
        ("LightBlue", "rgb(200, 200, 200)"),
        ("#ff", "rgb(200, 200, 200)"),
        ("rgb()", "rgb(200, 200, 200)"),
    ] {
        let source = format!("sequenceDiagram\n    rect {kept}\n        A->>B: msg\n    end");
        assert_eq!(
            fixed(&one_box(color), BOX_ERROR),
            Some((Rule::BoxWithMessages, source)),
            "{color}"
        );
    }
}

#[test]
fn only_the_boxes_that_hold_messages_are_converted() {
    let code = "sequenceDiagram
    box rgba(0, 150, 255, 0.1) Group A
        participant A
    end
    box rgba(0, 200, 100, 0.1) Group B
        A->>B: Hello
    end";
    let source = fixed(code, BOX_ERROR).map_or_else(String::new, |(_, source)| source);
    assert!(source.contains("box rgba(0, 150, 255, 0.1) Group A"));
    assert!(source.contains("rect rgba(0, 200, 100, 0.1)\n"));
}

#[test]
fn the_reported_scenario_is_fixed() {
    let code = "sequenceDiagram
    participant BD as BDD Runner (Playwright Worker)
    participant F as E2E Factory (Hooks)

    box rgba(0, 150, 255, 0.1) Scenario A (Worker 1)
        BD->>F: Start
        F-->>BD: Save context
    end";
    let error = "Parse error on line 8: ... (Worker 1) BD->>F: เริ่มรัน Sce --- ^ Expecting 'SPACE', 'NEWLINE', 'end', 'participant', 'participant_actor', 'destroy', got 'ACTOR'";
    assert_eq!(rule(code, error), Some(Rule::BoxWithMessages));
    let source = fixed(code, error).map_or_else(String::new, |(_, source)| source);
    assert!(source.contains("    rect rgba(0, 150, 255, 0.1)\n"));
    assert!(!source.contains("box "));
}

#[test]
fn the_error_alone_or_the_shape_alone_is_enough() {
    // No arrow in the box: the parser's message names the rule.
    let quiet = "sequenceDiagram\nbox Aqua\nparticipant A\nend";
    assert_eq!(rule(quiet, BOX_ERROR), Some(Rule::BoxWithMessages));
    // Some other message: the arrow inside the box does.
    assert_eq!(rule(&one_box("Aqua"), "boom"), Some(Rule::BoxWithMessages));
    // `got` may be a line break away from `'ACTOR'`, not from `Expecting`.
    let broken = "Expecting 'end', got\n'ACTOR'";
    assert_eq!(rule(quiet, broken), Some(Rule::BoxWithMessages));
    assert_eq!(suggest_fix(quiet, "Expecting 'end',\ngot 'ACTOR'"), None);
    assert_eq!(suggest_fix(quiet, "Expecting 'end', got'ACTOR'"), None);
}

#[test]
fn an_arrow_after_the_box_closed_is_not_inside_it() {
    let code = "sequenceDiagram\nbox Aqua\nparticipant A\nend\nA->>B: hi";
    assert_eq!(suggest_fix(code, "boom"), None);
}

#[test]
fn a_diagram_that_is_not_a_sequence_has_no_boxes() {
    let code = "flowchart TD\n    box Something\n        A --> B\n    end";
    assert_eq!(suggest_fix(code, "some error"), None);
}

#[test]
fn an_arrow_in_a_comment_or_a_declaration_does_not_take_a_box_apart() {
    for quiet in [
        "%% A->>B",
        "participant A as In -> Out",
        "actor A as In -> Out",
        "create participant A as In -> Out",
    ] {
        let kept = format!("box Aqua Group\n    {quiet}\nend");
        assert_eq!(
            rule(&format!("sequenceDiagram\n{kept}"), "boom"),
            None,
            "{quiet}"
        );
        // Beside a box that does hold a message, it is left as written.
        let code = format!("sequenceDiagram\n{kept}\nbox Red\n    A->>B: hi\nend");
        let source =
            format!("sequenceDiagram\n{kept}\nrect rgb(200, 200, 200)\n    A->>B: hi\nend");
        assert_eq!(
            fixed(&code, BOX_ERROR),
            Some((Rule::BoxWithMessages, source)),
            "{quiet}"
        );
    }
}

#[test]
fn the_parser_has_to_say_these_words_in_this_order() {
    let source = "sequenceDiagram\nbox Aqua\nparticipant A\nend";
    for said in [
        "x got 'ACTOR'",
        "Parse error on line 8 of a diagram that is long: expecting got 'actor' 'end'",
        "expecting got 'actor' 'participant_actor'",
    ] {
        assert_eq!(rule(source, said), None, "{said}");
    }
    // On a later line of the message as well.
    let later = "Parse error on line 8:\nExpecting 'end', got 'ACTOR'";
    assert_eq!(rule(source, later), Some(Rule::BoxWithMessages));
}

#[test]
fn an_arrow_in_a_box_title_or_beside_no_declaration_says_nothing() {
    for code in [
        "sequenceDiagram\nbox Aqua In -> Out\nparticipant A\nend",
        "flowchart TD\n%% not a sequenceDiagram\nbox\nA->>B\nend",
    ] {
        assert_eq!(rule(code, "boom"), None, "{code:?}");
    }
}

#[test]
fn a_message_after_a_semicolon_is_one() {
    for (line, is_message) in [
        ("participant A; A->>B: hi", true),
        ("participant A;A->>B: hi", true),
        ("%% note\n    A->>B: hi", true),
        ("%% was; A->>B", false),
        ("# was; A->>B", false),
        ("participant A; participant B as In -> Out", false),
        ("participant A as In -> Out; participant B", false),
        ("participant A; %% B->>C: hi", false),
    ] {
        let code = format!("sequenceDiagram\nbox Aqua\n    {line}\nend");
        let expected = is_message.then_some(Rule::BoxWithMessages);
        assert_eq!(rule(&code, "boom"), expected, "{line}");
        let source = fixed(&code, BOX_ERROR).map_or_else(String::new, |(_, source)| source);
        assert_eq!(source.contains("rect "), is_message, "{line}");
    }
}

#[test]
fn a_box_opens_only_where_a_line_starts() {
    let code = "sequenceDiagram\nNote over A: the box\nA->>B: hi";
    assert_eq!(rule(code, "boom"), None);
}

#[test]
fn a_box_the_rewrite_would_take_text_from_is_left_as_written() {
    for kept in [
        // A declaration shares the header's line.
        "box Aqua; participant A as Alice\n A->>B: hi\nend",
        // The box ends part way along a line.
        "box Aqua\n participant A; end; A->>B: hi\nend",
        // No sender: the arrow only follows an entity's `;`.
        "box Aqua\n participant A as In#59; -> Out\nend",
        "box Aqua\n participant A as In#59;--> Out\nend",
        // `#amp;` is an entity, and a `#` comment runs on past its `;`.
        "participant P as R#amp; Box\nA->>B: hi\nend",
        "# was; box Aqua\nA->>B: hi\nend",
    ] {
        let code = format!("sequenceDiagram\n{kept}");
        let source = fixed(&code, BOX_ERROR).map(|(_, source)| source);
        assert_eq!(source, Some(code), "{kept:?}");
    }
}

#[test]
fn a_comment_naming_an_end_does_not_close_a_box() {
    for comment in ["%% x; end", "participant C; %% x; end", "# x; end"] {
        let code = format!("sequenceDiagram\nbox Aqua\n A->>B: hi\n {comment}\nend");
        let source = fixed(&code, BOX_ERROR).map_or_else(String::new, |(_, source)| source);
        assert!(source.contains("\nrect rgb(200, 200, 200)\n"), "{source}");
    }
}
