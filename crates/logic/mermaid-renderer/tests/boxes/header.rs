//! The header of a `box`: its colour, its title and the comment the title goes to.

use logic_mermaid_renderer::{Rule, suggest_fix};

use super::{BOX_ERROR, fixed, one_box, rewritten};

#[test]
fn a_box_header_is_a_colour_and_a_title() {
    for (header, colour, title) in [
        (
            "rgba(0, 150, 255, 0.1) Group",
            "rgba(0, 150, 255, 0.1)",
            "Group",
        ),
        ("rgb(200,200,200)", "rgb(200,200,200)", ""),
        ("RGB(1,2,3)", "RGB(1,2,3)", ""),
        ("rgb(1,2,3) (x)", "rgb(1,2,3)", "(x)"),
        ("rgb(1.5, +2, -3)", "rgb(1.5, +2, -3)", ""),
        ("rgb(1 2 3 / 50%)", "rgb(1 2 3 / 50%)", ""),
        ("rgba(1,2,3,.5)Group", "rgba(1,2,3,.5)", "Group"),
        ("hsl(120deg, 40%, 50%) G", "hsl(120deg, 40%, 50%)", "G"),
        ("hsla(1grad 2% 3% / 4) G", "hsla(1grad 2% 3% / 4)", "G"),
        ("hsl(1rad 2% 3%) G", "hsl(1rad 2% 3%)", "G"),
        ("hsl(1turn 2% 3%) G", "hsl(1turn 2% 3%)", "G"),
        ("Aqua", "Aqua", ""),
        ("aqua  Group", "aqua", "Group"),
        ("REBECCAPURPLE x", "REBECCAPURPLE", "x"),
        ("transparent T", "transparent", "T"),
        ("Aqua-x", "Aqua", "-x"),
        ("Aqua(Group)", "Aqua", "(Group)"),
        ("rgb()", "rgb(200, 200, 200)", "rgb()"),
        ("rgb(1,2) T", "rgb(200, 200, 200)", "rgb(1,2) T"),
        ("rgb(1,2,3,4,5) T", "rgb(200, 200, 200)", "rgb(1,2,3,4,5) T"),
        ("rgb(1,,3) T", "rgb(200, 200, 200)", "rgb(1,,3) T"),
        ("rgb(a,b,c) T", "rgb(200, 200, 200)", "rgb(a,b,c) T"),
        ("rgb(1,2,3x) T", "rgb(200, 200, 200)", "rgb(1,2,3x) T"),
        ("rgb(.,2,3) T", "rgb(200, 200, 200)", "rgb(.,2,3) T"),
        ("rgb(1,2,3%%) T", "rgb(200, 200, 200)", "rgb(1,2,3%%) T"),
        ("rgb((1),2,3) T", "rgb(200, 200, 200)", "rgb((1),2,3) T"),
        ("rgb (1,2,3) T", "rgb(200, 200, 200)", "rgb (1,2,3) T"),
        ("foo(1,2,3) T", "rgb(200, 200, 200)", "foo(1,2,3) T"),
        ("rgb 1,2,3) T", "rgb(200, 200, 200)", "rgb 1,2,3) T"),
        ("AquaGroup", "rgb(200, 200, 200)", "AquaGroup"),
        ("Aqua_x", "rgb(200, 200, 200)", "Aqua_x"),
        ("Something here", "rgb(200, 200, 200)", "Something here"),
        ("123 G", "rgb(200, 200, 200)", "123 G"),
        ("-x", "rgb(200, 200, 200)", "-x"),
        ("", "rgb(200, 200, 200)", ""),
    ] {
        let comment = if title.is_empty() {
            String::new()
        } else {
            format!("    %% box: {title}\n")
        };
        let source =
            format!("sequenceDiagram\n{comment}    rect {colour}\n        A->>B: msg\n    end");
        assert_eq!(rewritten(&one_box(header)), Some(source), "{header:?}");
    }
}

#[test]
fn a_hash_in_a_header_starts_a_comment_that_stays_where_it_was() {
    for (header, kept) in [
        ("#f0f0f0 Group", "rect rgb(200, 200, 200) #f0f0f0 Group"),
        ("Aqua #f0f0f0", "rect Aqua #f0f0f0"),
        ("Aqua Group # trailing", "rect Aqua # trailing"),
        (
            "# only a comment",
            "rect rgb(200, 200, 200) # only a comment",
        ),
        (
            "   # only a comment",
            "rect rgb(200, 200, 200)    # only a comment",
        ),
    ] {
        let code = format!("sequenceDiagram\nbox {header}\n A->>B: hi\nend");
        let title = if header.contains("Group") && header.starts_with("Aqua") {
            "%% box: Group\n"
        } else {
            ""
        };
        let source = format!("sequenceDiagram\n{title}{kept}\n A->>B: hi\nend");
        assert_eq!(rewritten(&code), Some(source), "{header:?}");
    }
}

#[test]
fn the_title_comment_takes_the_indent_of_the_line_the_box_is_on() {
    let message = "A->>B: hi\nend";
    // The diagram may start on the line of the box.
    let first = "  sequenceDiagram; box Aqua T; A->>B: hi; end";
    let source = "  sequenceDiagram; %% box: T\n  rect Aqua; A->>B: hi; end";
    assert_eq!(rewritten(first), Some(source.to_owned()));
    for (code, source) in [
        ("\tbox Aqua T\n", "\t%% box: T\n\trect Aqua\n"),
        ("  \t box Aqua T\n", "  \t %% box: T\n  \t rect Aqua\n"),
        (
            "participant X; box Aqua T\n",
            "participant X; %% box: T\nrect Aqua\n",
        ),
        (
            "  participant X; box Aqua T\n",
            "  participant X; %% box: T\n  rect Aqua\n",
        ),
        ("BOX Aqua\n", "rect Aqua\n"),
        ("Box;\n", "rect rgb(200, 200, 200);\n"),
    ] {
        let code = format!("sequenceDiagram\n{code}{message}");
        assert_eq!(
            rewritten(&code),
            Some(format!("sequenceDiagram\n{source}{message}")),
            "{code:?}"
        );
    }
}

#[test]
fn the_error_does_not_decide_but_it_has_to_be_there() {
    let code = one_box("Aqua");
    for error in ["boom", BOX_ERROR, "Expecting 'end', got 'ACTOR'"] {
        assert_eq!(
            fixed(&code, error).map(|(rule, _)| rule),
            Some(Rule::BoxWithMessages)
        );
    }
    assert_eq!(suggest_fix(&code, ""), None);
    // A box that holds only participants is valid, whatever the error says.
    let quiet = "sequenceDiagram\nbox Aqua\nparticipant A\nend";
    assert_eq!(suggest_fix(quiet, BOX_ERROR), None);
    assert_eq!(suggest_fix(quiet, "Expecting 'end', got 'ACTOR'"), None);
}

#[test]
fn a_diagram_that_is_not_a_sequence_has_no_boxes() {
    for code in [
        "flowchart TD\n    box Something\n        A --> B\n    end",
        "flowchart TD\n%% not a sequenceDiagram\nbox\nA->>B\nend",
        "xsequenceDiagram\nbox Aqua\nA->>B\nend",
        "box Aqua\nA->>B\nend",
    ] {
        assert_eq!(rewritten(code), None, "{code:?}");
    }
    // The diagram is declared on a line of its own, and what comes before it is skipped.
    let code = "---\ntitle: a box\n---\n%%{init: {}}%%\n  sequenceDiagram\nbox Aqua\nA->>B\nend";
    let source = "---\ntitle: a box\n---\n%%{init: {}}%%\n  sequenceDiagram\nrect Aqua\nA->>B\nend";
    assert_eq!(rewritten(code), Some(source.to_owned()));
}
