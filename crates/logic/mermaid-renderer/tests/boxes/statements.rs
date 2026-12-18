//! What a `box` holds, and which boxes are left as they are.

use super::rewritten;

#[test]
fn only_a_box_that_is_closed_is_rewritten() {
    for code in [
        "sequenceDiagram\nbox Aqua\nA->>B: hi",
        "sequenceDiagram\nbox Aqua\nA->>B: hi\n%% end",
        "sequenceDiagram\nbox Aqua\nA->>B: hi\n# end",
        "sequenceDiagram\nbox Aqua\nA->>B: hi # end",
        "sequenceDiagram\nbox Aqua\nNote over A: end",
        "sequenceDiagram\nbox Aqua\nloop x\nA->>B: hi\nend",
        "sequenceDiagram\nbox Aqua\nparticipant A as end\nA->>B: hi",
    ] {
        assert_eq!(rewritten(code), None, "{code:?}");
    }
    // The block inside takes the first `end`, the box the second.
    let code = "sequenceDiagram\nbox Aqua\nloop x\nA->>B: hi\nend\nend";
    assert_eq!(rewritten(code), Some(code.replacen("box", "rect", 1)));
    // An unclosed box beside a closed one: only the closed one is rewritten.
    let code = "sequenceDiagram\nbox Aqua\nA->>B: hi\nend\nbox Red\nA->>B: hi";
    assert_eq!(
        rewritten(code),
        Some(code.replacen("box Aqua", "rect Aqua", 1))
    );
}

#[test]
fn a_box_holds_only_what_belongs_to_a_participant() {
    for statement in [
        "participant A",
        "actor A as Alice",
        "destroy A",
        "participant A@{ \"type\": \"queue\" }",
        "participant A@{ \"type\": \"queue\" } as Q",
        "participant Big Name",
        "participant A as In -> Out",
        "participant A as In#59; -> Out",
        "participant A as x#59; Out -> Next",
        "participant A; participant B as In -> Out",
        "participant A as In -> Out; participant B",
        "participant A; %% B->>C: hi",
        "participant A # B->>C: hi",
        "participant A as B # C->>D: hi; end",
        "PARTICIPANT A; ACTOR B; Destroy C",
        "participant A\n\n; ; ;",
        "participant A@{\n \"type\": \"queue\"; box\n }; participant B",
        "%% A->>B: hi",
        "# A->>B: hi; end",
        "x%% A->>B: hi; end",
        "",
    ] {
        let code = format!("sequenceDiagram\nbox Aqua Team\n    {statement}\nend");
        assert_eq!(rewritten(&code), None, "{statement:?}");
    }
}

#[test]
fn everything_else_in_a_box_makes_it_a_rect() {
    for statement in [
        "A->>B: hi",
        "A-->B: hi",
        "Alice -x Bob",
        "Note over A: hi",
        "note left of A: hi",
        "activate A",
        "deactivate A",
        "autonumber",
        "title Not here",
        "links A: x",
        "create participant A",
        "create actor A",
        "loop x\n    end",
        "rect Red\n    end",
        "box Red\n    end",
        "participant A; A->>B: hi",
        "participant A; Note over A: x",
        "participant A as B; activate A",
        "participant A as B # c\n    A->>B: hi",
        "participant A@{ \"type\": \"queue\" }; A->>B: hi",
        "participant A@{ \"type\": \"queue\" } as Q; A->>B: hi",
        "participant A\n    as B",
        "participant A@{ \"type\": \"queue\" }\n  as Q",
        "}%% x; end",
        "accTitle: x; y",
        "accTitle: x\n    participant A",
        "accDescr {\n a }; b\n}",
        "accDescr {\n a; box; end\n}",
        "accDescr: x; end",
    ] {
        let code = format!("sequenceDiagram\nbox Aqua Team\n    {statement}\nend");
        let source = format!("sequenceDiagram\n%% box: Team\nrect Aqua\n    {statement}\nend");
        assert_eq!(rewritten(&code), Some(source), "{statement:?}");
    }
}

#[test]
fn a_line_with_several_statements_is_read_one_by_one() {
    let head = "sequenceDiagram\nbox T\n";
    let rect = "sequenceDiagram\n%% box: T\nrect rgb(200, 200, 200)\n";
    // What the box holds, and the `end` that closes it, share a line.
    for statement in [
        "activate A#;B->>C: x\nend",
        "activate A#amp;;B->>C: x\nend",
        "participant A as x#amp;;B\nend",
        "activate A; end",
        "activate Abcdefghijk; end",
        "else y; end",
        "else yyyyyyyyyy; end",
        "alt x; and y; option z; end; end",
        "A->>B: hi #c; end\nend",
        "A->>B: hi #; end\nend",
        "accDescr {a; end}\nend",
        "accDescr {a}end",
        "accDescr: x; end\nend",
        "participant A as x#a;B\nparticipant C;B->>C: x\nend",
    ] {
        assert_eq!(
            rewritten(&format!("{head}{statement}")),
            Some(format!("{rect}{statement}")),
            "{statement:?}"
        );
    }
    // What a comment or a brace hides is not read.
    for statement in [
        "participant A as x#a;B\nend",
        "participant A as x#;B->>C: y\nend",
        "accDescr {a; end}",
        "A->>B: hi #; end",
        "A->>B: x\nend\nparticipant",
        "participant A as: x\nA->>B: y\nend",
        "participant A as x\n#c; end",
    ] {
        assert_eq!(
            rewritten(&format!("{head}{statement}")),
            None,
            "{statement:?}"
        );
    }
    assert_eq!(
        rewritten("sequenceDiagram\nbox    Aqua   Team\nA->>B: hi\nend").as_deref(),
        Some("sequenceDiagram\n%% box: Team\nrect Aqua\nA->>B: hi\nend")
    );
}
