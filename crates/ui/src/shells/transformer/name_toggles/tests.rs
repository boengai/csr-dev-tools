//! What the name-and-toggles row draws, and how what it chose is held.

use super::super::choice::tests::{Drawn, drawn, of};
use super::super::kind::Compute;
use super::super::run::use_transform;
use super::*;

/// `main`'s JSON to TypeScript: `interface` and `type` exclude each other, and
/// `optional?` is a toggle of its own.
const ROW: NameTogglesRow = NameTogglesRow {
    controls: NameToggles {
        name: NameField {
            label: "Root Name",
            name: "root-name",
            placeholder: "Root",
            initial: "Root",
        },
        toggles: &[
            Toggle {
                label: "interface",
                aria_label: "Emit interface declarations",
                press: Press::Set(0, true),
            },
            Toggle {
                label: "type",
                aria_label: "Emit type aliases",
                press: Press::Set(0, false),
            },
            Toggle {
                label: "optional?",
                aria_label: "Make properties optional",
                press: Press::Flip(1),
            },
        ],
        initial: &[true, false],
    },
    result_label: "TypeScript Output",
};

const PRESS_INTERFACE: Press = Press::Set(0, true);
const PRESS_TYPE: Press = Press::Set(0, false);
const PRESS_OPTIONAL: Press = Press::Flip(1);

/// What drawing the row sets, over a Tool that has chosen `chosen`.
fn row_edits(chosen: &'static str) -> Drawn {
    drawn(
        VirtualDom::new_with_props(
            |chosen: &'static str| {
                let compute = Compute::Chosen(|source, _| Ok(source.to_uppercase()));
                let transform = use_transform(compute, chosen, None);
                ROW.draw(transform)
            },
            chosen,
        )
        .rebuild_to_vec()
        .edits,
    )
}

#[test]
fn the_tool_opens_on_its_name_with_interface_pressed_and_optional_off() {
    assert_eq!(ROW.initial(), "Root\u{1f}10");
}

#[test]
fn the_output_is_named_for_the_row_whatever_is_chosen() {
    assert_eq!(ROW.label("Doc\u{1f}01"), "TypeScript Output");
}

#[test]
fn a_set_button_is_pressed_while_its_flag_holds_its_value() {
    let on = Picked::encode("Root", &[true, false]);
    let off = Picked::encode("Root", &[false, false]);
    assert!(is_pressed(Picked::of(&on), PRESS_INTERFACE));
    assert!(!is_pressed(Picked::of(&on), PRESS_TYPE));
    assert!(!is_pressed(Picked::of(&off), PRESS_INTERFACE));
    assert!(is_pressed(Picked::of(&off), PRESS_TYPE));
}

#[test]
fn a_flip_button_is_pressed_while_its_flag_is_on() {
    let on = Picked::encode("Root", &[true, true]);
    assert!(is_pressed(Picked::of(&on), PRESS_OPTIONAL));
    assert!(!is_pressed(Picked::of(&ROW.initial()), PRESS_OPTIONAL));
}

#[test]
fn a_set_press_sets_its_flag_and_pressing_it_again_changes_nothing() {
    let chosen = ROW.initial();
    let typed = with_press(&chosen, PRESS_TYPE, 2);
    assert_eq!(typed, Picked::encode("Root", &[false, false]));
    assert_eq!(with_press(&typed, PRESS_TYPE, 2), typed);
    assert_eq!(with_press(&typed, PRESS_INTERFACE, 2), chosen);
}

#[test]
fn a_flip_press_flips_its_flag_and_keeps_the_rest() {
    let chosen = Picked::encode("Doc", &[false, false]);
    let flipped = with_press(&chosen, PRESS_OPTIONAL, 2);
    assert_eq!(flipped, Picked::encode("Doc", &[false, true]));
    assert_eq!(with_press(&flipped, PRESS_OPTIONAL, 2), chosen);
}

/// Two presses between redraws: the second starts from what the first chose.
#[test]
fn two_presses_before_a_redraw_both_stand() {
    let first = with_press(&ROW.initial(), PRESS_TYPE, 2);
    let second = with_press(&first, PRESS_OPTIONAL, 2);
    assert_eq!(second, Picked::encode("Root", &[false, true]));
}

#[test]
fn a_press_past_the_last_flag_changes_nothing() {
    let chosen = ROW.initial();
    assert_eq!(with_press(&chosen, Press::Flip(2), 2), chosen);
    assert_eq!(with_press(&chosen, Press::Set(2, false), 2), chosen);
}

#[test]
fn a_typed_name_keeps_the_flags() {
    let chosen = Picked::encode("Root", &[false, true]);
    assert_eq!(
        with_name(&chosen, "ApiReply", 2),
        Picked::encode("ApiReply", &[false, true])
    );
}

/// The separator would split the name from the flags, so it is not kept.
#[test]
fn a_typed_name_holds_no_separator() {
    let chosen = with_name(&ROW.initial(), "A\u{1f}B", 2);
    assert_eq!(chosen, Picked::encode("AB", &[true, false]));
    assert_eq!(Picked::of(&chosen).option(), "AB");
}

#[test]
fn a_name_may_be_emptied() {
    let chosen = with_name(&ROW.initial(), "", 2);
    assert_eq!(Picked::of(&chosen).option(), "");
    assert!(Picked::of(&chosen).is_on(0));
}

#[test]
fn the_row_has_the_name_field_and_a_named_button_for_each_toggle() {
    let (attributes, texts) = row_edits("Doc\u{1f}01");
    assert_eq!(of(&attributes, "name"), ["root-name"]);
    assert_eq!(of(&attributes, "value"), ["Doc"]);
    assert_eq!(
        of(&attributes, "aria-label"),
        [
            "Emit interface declarations",
            "Emit type aliases",
            "Make properties optional"
        ]
    );
    for text in ["Root Name", "interface", "type", "optional?"] {
        assert!(texts.iter().any(|drawn| drawn == text), "{text}");
    }
    // Type aliases, with optional on.
    assert_eq!(of(&attributes, "aria-pressed"), ["false", "true", "true"]);
}

#[test]
fn the_tool_opens_with_interface_pressed() {
    let (attributes, _) = row_edits("Root\u{1f}10");
    assert_eq!(of(&attributes, "aria-pressed"), ["true", "false", "false"]);
}
