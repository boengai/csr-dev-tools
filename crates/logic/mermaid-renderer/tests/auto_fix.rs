//! The Auto-fix as a whole, and the rules other than `box`: what each offers,
//! in which order, and that an offer always changes the source.

use logic_mermaid_renderer::{Rule, suggest_fix};

/// What the Auto-fix offers for `code`: a fix is only ever offered where applying
/// it gives another source, so every case of this file is held to that.
fn fixed(code: &str, error: &str) -> Option<(Rule, String)> {
    let fix = suggest_fix(code, error)?;
    assert_ne!(
        fix.source, code,
        "{code:?} was offered a fix that changes nothing"
    );
    Some((fix.rule, fix.source))
}

#[test]
fn nothing_is_offered_without_a_source_an_error_or_a_rule() {
    for (code, error) in [
        ("flowchart TD\n    A --> B", "Some random error"),
        ("", "error"),
        ("   ", "error"),
        ("flowchart TD\n    A --> B", ""),
        ("graph TD\n    A --> B", ""),
    ] {
        assert_eq!(suggest_fix(code, error), None, "{code:?}");
    }
}

#[test]
fn a_source_with_no_type_gets_the_one_its_arrows_suggest() {
    for (code, error, declaration) in [
        ("A --> B\nB --> C", "Parse error on line 1", "flowchart TD"),
        ("A --> B", "No diagram type detected", "flowchart TD"),
        (
            "Alice->>Bob: Hello",
            "No diagram type detected",
            "sequenceDiagram",
        ),
        (
            "Animal <|-- Duck",
            "UnknownDiagramError: unknown diagram type",
            "classDiagram",
        ),
        ("  A --- B\n", "No diagram type detected", "flowchart TD"),
    ] {
        let source = format!("{declaration}\n{}", code.trim());
        assert_eq!(
            fixed(code, error),
            Some((Rule::MissingDiagramType, source)),
            "{code:?}"
        );
    }
    assert_eq!(
        suggest_fix("flowchart TD\n    A --> B", "Parse error on line 1"),
        None
    );
    assert_eq!(
        suggest_fix("stateDiagram-v2\n    x", "Parse error on line 1"),
        None
    );
}

#[test]
fn a_misspelled_type_is_respelled_and_nothing_else_changes() {
    for (code, source) in [
        (
            "sequencediagram\n    Alice->>Bob: Hello\n    Bob-->>Alice: Hi",
            "sequenceDiagram\n    Alice->>Bob: Hello\n    Bob-->>Alice: Hi",
        ),
        (
            "classdiagram\n    Animal <|-- Duck",
            "classDiagram\n    Animal <|-- Duck",
        ),
        (
            "erdiagram\n    A ||--o{ B : x",
            "erDiagram\n    A ||--o{ B : x",
        ),
        ("gitgraph\n    commit", "gitGraph\n    commit"),
        (
            "\n\n  sequencediagram\n    Alice->>Bob: Hello",
            "\n\n  sequenceDiagram\n    Alice->>Bob: Hello",
        ),
        ("Pie Chart\r\n\"A\": 1", "pie\r\n\"A\": 1"),
    ] {
        assert_eq!(
            fixed(code, "error"),
            Some((Rule::DiagramTypeTypo, source.to_owned()))
        );
    }
    assert_eq!(
        suggest_fix("sequenceDiagram\n    Alice->>Bob: Hello", "some error"),
        None
    );
}

#[test]
fn graph_becomes_flowchart_with_its_direction() {
    for (code, source) in [
        ("graph TD\n    A --> B", "flowchart TD\n    A --> B"),
        ("graph LR\n    A --> B", "flowchart LR\n    A --> B"),
        ("\n  Graph TD\n  graph", "\n  flowchart TD\n  graph"),
    ] {
        assert_eq!(
            fixed(code, "error"),
            Some((Rule::GraphToFlowchart, source.to_owned()))
        );
    }
    assert_eq!(suggest_fix("graphite\n A --> B", "error"), None);
}

#[test]
fn a_flowchart_arrow_in_a_sequence_becomes_a_message() {
    for (code, source) in [
        (
            "sequenceDiagram\n    Alice --> Bob",
            "sequenceDiagram\n    Alice->>Bob: ",
        ),
        (
            "sequenceDiagram\n    Alice->>Bob: Hello\n    Charlie --> Dave",
            "sequenceDiagram\n    Alice->>Bob: Hello\n    Charlie->>Dave: ",
        ),
        (
            "sequenceDiagram\r\nA-->B\r\n",
            "sequenceDiagram\r\nA->>B: \r\n",
        ),
    ] {
        assert_eq!(
            fixed(code, "error"),
            Some((Rule::WrongArrowInSequence, source.to_owned()))
        );
    }
    assert_eq!(suggest_fix("sequenceDiagram\nA --> B: hi", "error"), None);
    // An arrow over two lines is recognised, and there is nothing to write.
    assert_eq!(suggest_fix("sequenceDiagram\nA -->\nB", "error"), None);
}

#[test]
fn a_rule_that_would_change_nothing_leaves_the_offer_to_the_next() {
    assert_eq!(
        fixed("sequenceDiagram\nA -->\nB; C", "error"),
        Some((
            Rule::SemicolonLineSeparator,
            "sequenceDiagram\nA -->\nB\n    C".to_owned()
        ))
    );
}

#[test]
fn semicolons_in_a_short_source_become_new_lines() {
    assert_eq!(
        fixed("flowchart TD; A --> B; B --> C", "error"),
        Some((
            Rule::SemicolonLineSeparator,
            "flowchart TD\n    A --> B\n    B --> C".to_owned()
        ))
    );
    let long = "flowchart TD\n    A --> B;x\n    B --> C\n    C --> D";
    assert_eq!(suggest_fix(long, "error"), None);
    assert_eq!(suggest_fix("flowchart TD;", "error"), None);
}

#[test]
fn the_first_rule_that_recognises_a_source_wins() {
    let code =
        "sequenceDiagram\n    box rgba(0, 150, 255, 0.1) Group\n        A->>B: Hello\n    end";
    let error = "Expecting 'end', 'participant', 'participant_actor', 'destroy', got 'ACTOR'";
    assert_eq!(
        fixed(code, error).map(|(rule, _)| rule),
        Some(Rule::BoxWithMessages)
    );
}

#[test]
fn each_rule_names_itself_on_the_button() {
    assert_eq!(
        Rule::BoxWithMessages.description(),
        "Convert \"box...end\" blocks holding more than participants to \"rect...end\" (box is only for participant grouping)"
    );
    assert_eq!(
        Rule::MissingDiagramType.description(),
        "Add missing diagram type declaration"
    );
    assert_eq!(
        Rule::DiagramTypeTypo.description(),
        "Fix diagram type spelling"
    );
    assert_eq!(
        Rule::GraphToFlowchart.description(),
        "Replace deprecated \"graph\" with modern \"flowchart\" syntax"
    );
    assert_eq!(
        Rule::WrongArrowInSequence.description(),
        "Fix arrow syntax: sequence diagrams use \"->>\" not \"-->\""
    );
    assert_eq!(
        Rule::SemicolonLineSeparator.description(),
        "Replace semicolons with newlines"
    );
}

#[test]
fn an_arrow_is_bare_only_between_two_names_that_hold_their_line() {
    for code in [
        "--> B\nsequenceDiagram",
        "sequenceDiagram\nA --> B: said",
        "sequenceDiagram\nsay A --> B",
    ] {
        assert_eq!(suggest_fix(code, "boom"), None, "{code:?}");
    }
    // Further lines follow it, and one with text is left as written.
    let source = "sequenceDiagram\nA->>B: \nC --> D: said";
    assert_eq!(
        fixed("sequenceDiagram\nA --> B\nC --> D: said", "boom"),
        Some((Rule::WrongArrowInSequence, source.to_owned()))
    );
}

#[test]
fn only_the_first_line_that_is_not_blank_is_respelled() {
    assert_eq!(
        fixed("\nsequence\nsequence", "boom"),
        Some((
            Rule::DiagramTypeTypo,
            "\nsequenceDiagram\nsequence".to_owned()
        ))
    );
}
