//! What `main`'s `ChmodCalculator.tsx` draws that a mode decides.

use super::*;

#[test]
fn the_preset_the_octal_box_shows_is_primary_and_the_others_are_not() {
    for shown in PRESETS {
        for preset in PRESETS {
            let expected = if shown == preset {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Default
            };
            assert_eq!(preset_variant(shown, preset), expected, "{shown} {preset}");
        }
    }
}

/// `main` compares the octal box as typed, so a box holding something that is
/// not a preset marks none of them.
#[test]
fn a_box_that_is_no_preset_marks_none() {
    for shown in ["", "75", "7555", "0755", "abc", " 755"] {
        for preset in PRESETS {
            assert_eq!(preset_variant(shown, preset), ButtonVariant::Default);
        }
    }
}

#[test]
fn the_grid_is_headed_read_write_execute() {
    assert_eq!(COLUMNS.map(|(bit, _)| bit), Bit::ALL);
    assert_eq!(
        COLUMNS.map(|(_, label)| label.to_lowercase()),
        Bit::ALL.map(|bit| bit.name().to_owned())
    );
}
