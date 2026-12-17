//! What the presets row draws, and what a press does to the source.

use super::super::choice::tests::{Drawn, after, drawn, of};
use super::super::kind::{Compute, Text};
use super::super::run::use_transform;
use super::*;
use crate::components::field_list::Field;

const EVERY: Preset = Preset {
    label: "Every minute",
    source: "* * * * *",
};

const DAILY: Preset = Preset {
    label: "Daily",
    source: "0 0 * * *",
};

const ROW: Presets = Presets(&[EVERY, DAILY]);

fn row(result_label: &str) -> PresetsRow {
    PresetsRow {
        presets: ROW,
        result_label: result_label.to_owned(),
    }
}

/// A `fields` Tool that shows its source.
fn echo() -> Compute {
    Compute::Fields(|source| Ok(vec![Field::new("Source", source)]))
}

/// What drawing the row over `source` sets.
fn row_edits(source: &'static str) -> Drawn {
    drawn(
        VirtualDom::new_with_props(
            |source: &'static str| {
                let mut transform = use_transform(echo(), "", None);
                transform.input(source.to_owned());
                row("").draw(transform)
            },
            source,
        )
        .rebuild_to_vec()
        .edits,
    )
}

#[test]
fn the_row_names_the_output_as_the_tool_does() {
    assert_eq!(row("Schedule").label(""), "Schedule");
    assert_eq!(row("Schedule").initial(), "");
}

#[test]
fn the_row_has_a_button_for_each_preset_in_order() {
    let (attributes, texts) = row_edits("");
    assert_eq!(texts, ["Every minute", "Daily"]);
    assert_eq!(
        of(&attributes, "aria-label"),
        ["Use preset: Every minute", "Use preset: Daily"]
    );
}

#[test]
fn only_the_preset_the_source_holds_is_pressed() {
    assert_eq!(
        of(&row_edits("0 0 * * *").0, "aria-pressed"),
        ["false", "true"]
    );
    assert_eq!(of(&row_edits("").0, "aria-pressed"), ["false", "false"]);
    assert_eq!(
        of(&row_edits("0 0 * * 1").0, "aria-pressed"),
        ["false", "false"]
    );
}

/// `main` compares the trimmed source, with `trim()`.
#[test]
fn a_source_is_read_trimmed() {
    assert_eq!(
        of(&row_edits("\u{a0}* * * * *\n").0, "aria-pressed"),
        ["true", "false"]
    );
}

#[test]
fn a_press_sets_the_presets_source() {
    assert_eq!(after(|transform| press(transform, DAILY)), "0 0 * * *");
}

#[test]
fn a_press_replaces_what_was_typed() {
    let source = after(|mut transform| {
        transform.replace("*/5 * * * *".to_owned());
        press(transform, EVERY);
    });
    assert_eq!(source, "* * * * *");
}

/// A press runs the Tool at once, not after the pause a keystroke waits for.
#[test]
fn a_press_runs_the_tool() {
    let mut vdom = VirtualDom::new(|| {
        let transform = use_transform(echo(), "", None);
        press(transform, DAILY);
        let rows: Vec<String> = transform.output().map_or_else(
            |_| Vec::new(),
            |rows| rows.iter().map(|row| row.value.clone()).collect(),
        );
        assert_eq!(rows, ["0 0 * * *"]);
        rsx! {}
    });
    vdom.rebuild_in_place();
}

/// A Tool with presets is not a Tool without, so the shell redraws.
#[test]
fn a_tool_with_presets_differs_from_one_without() {
    let props = || TransformerProps::<Text> {
        title: "T".to_owned(),
        description: None,
        trigger_label: "Go",
        source_label: "S".to_owned(),
        source_placeholder: String::new(),
        result_label: "R".to_owned(),
        result_placeholder: String::new(),
        compute: |source| Ok(source.to_owned()),
    };
    let plain = Tool::from(props());
    assert!(plain.controls.is_none());
    let with = Tool::from(props()).with_presets(ROW);
    assert!(with.controls.is_some());
    assert!(plain != with);
    assert_eq!(
        with.controls.as_ref().map(|row| row.get().label("")),
        Some("R".to_owned())
    );
}

/// Two presets may hold one source, and a source with a space at its end is
/// the one it reads as.
#[test]
fn presets_that_share_a_source_or_are_padded_are_drawn_and_pressed() {
    const SAME: Presets = Presets(&[
        EVERY,
        Preset {
            label: "Again",
            source: "* * * * *",
        },
        Preset {
            label: "Padded",
            source: " 0 0 * * * ",
        },
    ]);
    let edits = |source: &'static str| {
        drawn(
            VirtualDom::new_with_props(
                |source: &'static str| {
                    let mut transform = use_transform(echo(), "", None);
                    transform.input(source.to_owned());
                    PresetsRow {
                        presets: SAME,
                        result_label: String::new(),
                    }
                    .draw(transform)
                },
                source,
            )
            .rebuild_to_vec()
            .edits,
        )
    };
    assert_eq!(
        of(&edits("* * * * *").0, "aria-pressed"),
        ["true", "true", "false"]
    );
    assert_eq!(
        of(&edits("0 0 * * *").0, "aria-pressed"),
        ["false", "false", "true"]
    );
}
