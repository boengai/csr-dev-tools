//! What the selects row draws, and how what it chose is held.

use super::super::choice::{
    self,
    tests::{Drawn, of},
};
use super::*;

const MODES: &[SelectChoice] = &[
    SelectChoice {
        value: "beautify",
        label: "Beautify",
    },
    SelectChoice {
        value: "minify",
        label: "Minify",
    },
];

const INDENTS: &[SelectChoice] = &[
    SelectChoice {
        value: "2",
        label: "2 spaces",
    },
    SelectChoice {
        value: "tab",
        label: "Tab",
    },
];

const ROW: SelectsRow = SelectsRow {
    selects: Selects {
        selects: &[
            RowSelect {
                label: "Mode",
                options: MODES,
                initial: "beautify",
                only_while: None,
            },
            RowSelect {
                label: "Indent",
                options: INDENTS,
                initial: "2",
                only_while: Some((0, "beautify")),
            },
        ],
        note: Some(|source, output| format!("{} of {}", source.len(), output.len())),
    },
    result_label: "Formatted",
};

fn row_edits(chosen: &'static str, source: &'static str) -> Drawn {
    choice::tests::row_edits(&ROW, chosen, source)
}

#[test]
fn the_tool_opens_on_each_selects_initial_value() {
    assert_eq!(ROW.initial(), "beautify\u{1f}2");
}

#[test]
fn the_output_is_named_for_the_row_whatever_is_chosen() {
    assert_eq!(ROW.label("minify\u{1f}tab"), "Formatted");
}

#[test]
fn what_is_chosen_comes_apart_as_it_went_together() {
    let chosen = Picks::encode(&["minify", "tab"]);
    assert_eq!(chosen, "minify\u{1f}tab");
    let picks = Picks::of(&chosen);
    assert_eq!([picks.value(0), picks.value(1)], ["minify", "tab"]);
    assert_eq!(picks.value(2), "");
    assert_eq!(Picks::of("").value(0), "");
    assert_eq!(Picks::encode(&["only"]), "only");
}

#[test]
fn a_pick_replaces_its_value_and_keeps_the_rest() {
    let chosen = Picks::encode(&["beautify", "tab"]);
    assert_eq!(with_value(&chosen, 0, "minify", 2), "minify\u{1f}tab");
    assert_eq!(with_value(&chosen, 1, "2", 2), "beautify\u{1f}2");
}

/// Two picks before a redraw: the second starts from what the first chose.
#[test]
fn two_picks_before_a_redraw_both_stand() {
    let first = with_value(&ROW.initial(), 1, "tab", 2);
    assert_eq!(with_value(&first, 0, "minify", 2), "minify\u{1f}tab");
}

#[test]
fn a_select_shows_while_the_one_it_follows_holds_its_value() {
    let indent = ROW.selects.selects[1];
    assert!(indent.is_shown(Picks::of("beautify\u{1f}2")));
    assert!(!indent.is_shown(Picks::of("minify\u{1f}2")));
    assert!(ROW.selects.selects[0].is_shown(Picks::of("minify\u{1f}2")));
}

#[test]
fn the_row_has_each_select_under_its_label() {
    let (attributes, texts) = row_edits("beautify\u{1f}tab", "");
    assert_eq!(of(&attributes, "for"), ["selects-0", "selects-1"]);
    assert_eq!(
        of(&attributes, "id"),
        [
            "selects-0-label",
            "selects-0",
            "selects-1-label",
            "selects-1"
        ]
    );
    for text in ["Mode", "Beautify", "Indent", "Tab"] {
        assert!(texts.iter().any(|drawn| drawn == text), "{text}");
    }
}

#[test]
fn a_select_that_is_not_shown_is_not_drawn_but_keeps_its_value() {
    let (attributes, texts) = row_edits("minify\u{1f}tab", "");
    assert_eq!(of(&attributes, "for"), ["selects-0"]);
    assert!(texts.iter().any(|drawn| drawn == "Minify"));
    assert!(
        !texts
            .iter()
            .any(|drawn| drawn == "Indent" || drawn == "Tab")
    );
}

#[test]
fn the_note_shows_once_there_is_an_output() {
    let (_, texts) = row_edits("beautify\u{1f}2", "a\nb");
    assert!(texts.iter().any(|drawn| drawn == "3 of 3"), "{texts:?}");
}

#[test]
fn there_is_no_note_while_the_output_is_empty() {
    let (_, texts) = row_edits("beautify\u{1f}2", "  ");
    assert!(
        !texts.iter().any(|drawn| drawn.contains(" of ")),
        "{texts:?}"
    );
}

#[test]
fn a_row_with_no_note_draws_none() {
    const PLAIN: SelectsRow = SelectsRow {
        selects: Selects {
            note: None,
            ..ROW.selects
        },
        result_label: "Formatted",
    };
    let (_, texts) = choice::tests::row_edits(&PLAIN, "beautify\u{1f}2", "a");
    assert!(
        !texts.iter().any(|drawn| drawn.contains(" of ")),
        "{texts:?}"
    );
}

/// #703: the output is of the source before the keystroke until its run.
#[test]
fn the_note_waits_for_the_run_of_the_source_it_describes() {
    let (_, texts) = choice::tests::row_edits_mid_run(&ROW, "beautify\u{1f}2", "a\nb", "a\nb\nc");
    assert!(
        !texts.iter().any(|drawn| drawn.contains(" of ")),
        "{texts:?}"
    );
}
