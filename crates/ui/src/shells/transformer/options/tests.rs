//! What the options row draws, and how what it chose is held.

use super::super::choice::tests::{Drawn, drawn};
use super::super::kind::Compute;
use super::super::run::use_transform;
use super::*;

const SORTS: &[SelectChoice] = &[
    SelectChoice {
        value: "az",
        label: "A → Z",
    },
    SelectChoice {
        value: "za",
        label: "Z → A",
    },
];

const ROW: OptionsRow = OptionsRow {
    options: Options {
        select: OptionsSelect {
            label: "Sort",
            options: SORTS,
            initial: "az",
        },
        toggles: &["Dedupe", "No Empty", "Trim"],
        note: |source, output| format!("{} of {}", source.len(), output.len()),
    },
    result_label: "Sorted lines",
};

/// What drawing the row sets, over a Tool that was typed `source` and has
/// chosen `chosen`. The host has no timers, so the source runs at once.
fn row_edits(chosen: &'static str, source: &'static str) -> Drawn {
    drawn(
        VirtualDom::new_with_props(
            |(chosen, source): (&'static str, &'static str)| {
                let compute = Compute::Chosen(|source, _| Ok(source.to_uppercase()));
                let mut transform = use_transform(compute, chosen, None);
                transform.input(source.to_owned());
                ROW.draw(transform)
            },
            (chosen, source),
        )
        .rebuild_to_vec()
        .edits,
    )
}

fn of<'a>(attributes: &'a [(&'static str, String)], name: &str) -> Vec<&'a str> {
    attributes
        .iter()
        .filter(|(set, _)| *set == name)
        .map(|(_, value)| value.as_str())
        .collect()
}

#[test]
fn the_tool_opens_on_the_initial_option_with_every_toggle_off() {
    assert_eq!(ROW.initial(), "az\u{1f}000");
    let picked = ROW.initial();
    let picked = Picked::of(&picked);
    assert_eq!(picked.option(), "az");
    assert!((0..3).all(|index| !picked.is_on(index)));
}

#[test]
fn the_output_is_named_for_the_row_whatever_is_chosen() {
    assert_eq!(ROW.label("za\u{1f}111"), "Sorted lines");
}

#[test]
fn what_is_chosen_comes_apart_as_it_went_together() {
    let chosen = Picked::encode("length-desc", &[true, false, true]);
    let picked = Picked::of(&chosen);
    assert_eq!(picked.option(), "length-desc");
    assert_eq!(
        [0, 1, 2].map(|index| picked.is_on(index)),
        [true, false, true]
    );
}

/// A choice saved with fewer toggles than the Tool has, or none, leaves the
/// rest off.
#[test]
fn a_toggle_the_choice_does_not_hold_is_off() {
    let picked = Picked::of("za\u{1f}1");
    assert!(picked.is_on(0));
    assert!(!picked.is_on(1) && !picked.is_on(7));
    let bare = Picked::of("za");
    assert_eq!(bare.option(), "za");
    assert!(!bare.is_on(0));
}

#[test]
fn a_pick_replaces_the_option_and_keeps_the_toggles() {
    let chosen = Picked::encode("az", &[true, false, true]);
    assert_eq!(
        with_option(&chosen, "za", 3),
        Picked::encode("za", &[true, false, true])
    );
}

#[test]
fn a_press_flips_its_toggle_and_keeps_the_rest() {
    let chosen = Picked::encode("za", &[true, false, true]);
    assert_eq!(
        with_toggle(&chosen, 1, 3),
        Picked::encode("za", &[true, true, true])
    );
    assert_eq!(
        with_toggle(&chosen, 0, 3),
        Picked::encode("za", &[false, false, true])
    );
}

/// Two presses between redraws: the second starts from what the first chose.
#[test]
fn two_presses_before_a_redraw_both_stand() {
    let first = with_toggle(&ROW.initial(), 0, 3);
    let second = with_toggle(&first, 2, 3);
    assert_eq!(second, Picked::encode("az", &[true, false, true]));
}

#[test]
fn a_press_past_the_last_toggle_changes_nothing() {
    let chosen = Picked::encode("az", &[true, false, false]);
    assert_eq!(with_toggle(&chosen, 3, 3), chosen);
}

#[test]
fn the_row_has_the_select_under_its_label_and_a_button_for_each_toggle() {
    let (attributes, texts) = row_edits("za\u{1f}101", "");
    assert_eq!(of(&attributes, "for"), ["options-select"]);
    assert_eq!(
        of(&attributes, "id"),
        ["options-select-label", "options-select"]
    );
    for text in ["Sort", "Z → A", "Dedupe", "No Empty", "Trim"] {
        assert!(texts.iter().any(|drawn| drawn == text), "{text}");
    }
    assert_eq!(of(&attributes, "aria-pressed"), ["true", "false", "true"]);
}

#[test]
fn the_toggles_are_the_subtle_variant() {
    let (attributes, _) = row_edits("az\u{1f}000", "");
    let classes = of(&attributes, "class");
    let toggles = classes.iter().filter(|class| class.contains("py-1"));
    assert_eq!(toggles.count(), 3);
}

#[test]
fn the_note_shows_once_there_is_an_output() {
    let (_, texts) = row_edits("az\u{1f}000", "a\nb");
    assert!(texts.iter().any(|drawn| drawn == "3 of 3"), "{texts:?}");
}

#[test]
fn there_is_no_note_while_the_output_is_empty() {
    let (_, texts) = row_edits("az\u{1f}000", "  ");
    assert!(
        !texts.iter().any(|drawn| drawn.contains(" of ")),
        "{texts:?}"
    );
}
