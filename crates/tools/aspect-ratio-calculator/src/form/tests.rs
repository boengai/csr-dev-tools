//! What each thing the visitor does leaves in the boxes, the lock and the
//! status slot: `main`'s handlers, and the journeys of
//! `e2e/aspect-ratio-calculator.spec.ts` that decide the state.

use logic_aspect_ratio::{Dimension, Source};

use super::*;

/// What the pause, run, would leave, after `job`: the owner's timer.
fn paused(form: &mut Form, job: Option<Input>) {
    form.solved(&job.expect("a change to a box that is not cleared is solved"));
}

fn typed_width(form: &mut Form, value: &str) {
    let job = form.type_width(value.to_owned());
    paused(form, job);
}

fn typed_height(form: &mut Form, value: &str) {
    let job = form.type_height(value.to_owned());
    paused(form, job);
}

fn typed_ratio(form: &mut Form, value: &str) {
    let job = form.type_ratio(value.to_owned());
    paused(form, job);
}

fn boxes(form: &Form) -> (&str, &str, &str) {
    (form.width(), form.height(), form.ratio())
}

#[test]
fn it_starts_empty_with_nothing_locked_and_no_error() {
    let form = Form::default();
    assert_eq!(boxes(&form), ("", "", ""));
    assert_eq!(form.locked(), None);
    assert_eq!(form.error(), None);
}

#[test]
fn a_typed_box_shows_what_was_typed_before_it_is_solved() {
    let mut form = Form::default();
    let job = form.type_width("1920".to_owned());
    assert_eq!(boxes(&form), ("1920", "", ""));
    let job = job.unwrap();
    assert_eq!(job.source, Source::Width);
    assert_eq!(job.width, "1920");
    assert_eq!(job.last_edited, Dimension::Width);
}

#[test]
fn a_job_holds_the_changed_box_and_the_others_as_they_were() {
    let mut form = Form::default();
    typed_ratio(&mut form, "16:9");
    typed_width(&mut form, "1920");
    let job = form.type_height("500".to_owned()).unwrap();
    assert_eq!(
        (job.width.as_str(), job.height.as_str(), job.ratio.as_str()),
        ("1920", "500", "16:9")
    );
    assert_eq!(job.source, Source::Height);
    assert_eq!(job.last_edited, Dimension::Height);
}

#[test]
fn calculates_height_from_width_and_ratio_preset() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    form.preset("16:9");
    assert_eq!(boxes(&form), ("1920", "1080", "16:9"));
}

#[test]
fn calculates_ratio_from_width_and_height() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    typed_height(&mut form, "1080");
    assert_eq!(boxes(&form), ("1920", "1080", "16:9"));
}

#[test]
fn applies_preset_ratio() {
    let mut form = Form::default();
    typed_width(&mut form, "1000");
    form.preset("4:3");
    assert_eq!(boxes(&form), ("1000", "750", "4:3"));
}

#[test]
fn every_preset_solves_at_once_and_its_label_is_its_sides() {
    for (label, w, h) in PRESETS {
        assert_eq!(label, format!("{w}:{h}"));
        let mut form = Form::default();
        typed_width(&mut form, "1008");
        form.preset(label);
        assert_eq!(form.ratio(), label);
        let height = 1008 * h / w;
        assert_eq!(form.height(), height.to_string(), "{label}");
    }
}

#[test]
fn a_preset_with_nothing_to_solve_only_fills_the_ratio_box() {
    let mut form = Form::default();
    form.preset("21:9");
    assert_eq!(boxes(&form), ("", "", "21:9"));
    assert_eq!(form.error(), None);
}

#[test]
fn a_preset_clears_an_error() {
    let mut form = Form::default();
    typed_width(&mut form, "abc");
    assert!(form.error().is_some());
    form.preset("16:9");
    assert_eq!(form.error(), None);
    assert_eq!(boxes(&form), ("abc", "", "16:9"));
}

#[test]
fn a_locked_width_stays_when_the_ratio_changes() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    form.preset("16:9");
    assert_eq!(form.height(), "1080");
    form.toggle_lock(Dimension::Width);
    form.preset("4:3");
    assert_eq!(boxes(&form), ("1920", "1440", "4:3"));
}

#[test]
fn a_locked_height_stays_when_the_ratio_changes() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    form.preset("16:9");
    form.toggle_lock(Dimension::Height);
    form.preset("4:3");
    assert_eq!(boxes(&form), ("1440", "1080", "4:3"));
}

#[test]
fn a_lock_toggles_and_moves_from_one_side_to_the_other() {
    let mut form = Form::default();
    form.toggle_lock(Dimension::Width);
    assert_eq!(form.locked(), Some(Dimension::Width));
    form.toggle_lock(Dimension::Height);
    assert_eq!(form.locked(), Some(Dimension::Height));
    form.toggle_lock(Dimension::Height);
    assert_eq!(form.locked(), None);
}

#[test]
fn pressing_a_lock_changes_nothing_else() {
    let mut form = Form::default();
    typed_width(&mut form, "abc");
    let before = form.clone();
    form.toggle_lock(Dimension::Width);
    assert_eq!(
        form,
        Form {
            locked: Some(Dimension::Width),
            ..before
        }
    );
}

#[test]
fn shows_invalid_width_in_the_status_slot() {
    let mut form = Form::default();
    typed_width(&mut form, "abc");
    assert_eq!(form.error(), Some("Enter a valid width (e.g., 1920)"));
    assert_eq!(boxes(&form), ("abc", "", ""));
}

#[test]
fn shows_invalid_height_and_invalid_ratio_too() {
    let mut form = Form::default();
    typed_height(&mut form, "0");
    assert_eq!(form.error(), Some("Enter a valid height (e.g., 1080)"));
    typed_ratio(&mut form, "abc:def");
    assert_eq!(
        form.error(),
        Some("Enter a valid ratio (e.g., 16:9 or 1.778)")
    );
    assert_eq!(boxes(&form), ("", "0", "abc:def"));
}

/// The error stays while the visitor types on, until a solve gives an answer.
#[test]
fn an_error_stays_until_a_solve_succeeds() {
    let mut form = Form::default();
    typed_width(&mut form, "abc");
    let job = form.type_width("19".to_owned());
    assert!(form.error().is_some());
    paused(&mut form, job);
    assert_eq!(form.error(), None);
}

#[test]
fn clearing_width_clears_dependent_fields() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    form.preset("16:9");
    assert_eq!(form.height(), "1080");
    assert_eq!(form.type_width(String::new()), None);
    assert_eq!(boxes(&form), ("", "", ""));
}

#[test]
fn clearing_width_keeps_a_locked_height() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    form.preset("16:9");
    form.toggle_lock(Dimension::Height);
    assert_eq!(form.type_width("  ".to_owned()), None);
    assert_eq!(boxes(&form), ("", "1080", ""));
}

#[test]
fn clearing_height_clears_dependent_fields_but_a_locked_width() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    form.preset("16:9");
    assert_eq!(form.type_height(String::new()), None);
    assert_eq!(boxes(&form), ("", "", ""));
    typed_width(&mut form, "1920");
    form.preset("16:9");
    form.toggle_lock(Dimension::Width);
    assert_eq!(form.type_height(" ".to_owned()), None);
    assert_eq!(boxes(&form), ("1920", "", ""));
}

#[test]
fn clearing_a_box_clears_the_error() {
    let mut form = Form::default();
    typed_width(&mut form, "abc");
    assert_eq!(form.type_width(String::new()), None);
    assert_eq!(form.error(), None);
    typed_ratio(&mut form, "abc");
    assert_eq!(form.type_ratio(String::new()), None);
    assert_eq!(form.error(), None);
}

#[test]
fn clearing_the_ratio_leaves_the_dimensions_and_the_box_edited_last() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    typed_ratio(&mut form, "16:9");
    assert_eq!(form.type_ratio(String::new()), None);
    assert_eq!(boxes(&form), ("1920", "1080", ""));
    typed_ratio(&mut form, "4:3");
    assert_eq!(boxes(&form), ("1920", "1440", "4:3"));
}

#[test]
fn the_ratio_follows_the_box_edited_last() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    typed_height(&mut form, "1080");
    typed_ratio(&mut form, "4:3");
    assert_eq!(boxes(&form), ("1440", "1080", "4:3"));
}

#[test]
fn a_ratio_typed_at_once_solves_after_the_pause_with_the_boxes_as_they_were() {
    let mut form = Form::default();
    typed_width(&mut form, "1000");
    let job = form.type_ratio("4:3".to_owned()).unwrap();
    assert_eq!(job.source, Source::Ratio);
    assert_eq!(job.ratio, "4:3");
    assert_eq!(boxes(&form), ("1000", "", "4:3"));
    form.solved(&job);
    assert_eq!(boxes(&form), ("1000", "750", "4:3"));
}

#[test]
fn a_preset_beside_a_zero_height_edited_last_solves_nothing_and_says_nothing() {
    let mut form = Form::default();
    typed_width(&mut form, "1920");
    typed_height(&mut form, "0");
    assert_eq!(form.error(), Some("Enter a valid height (e.g., 1080)"));
    assert_eq!(boxes(&form), ("1920", "0", ""));
    form.preset("16:9");
    assert_eq!(boxes(&form), ("1920", "0", "16:9"));
    assert_eq!(form.error(), None);
}

#[test]
fn an_infinite_width_beside_a_height_gives_mains_call_stack_message() {
    let mut form = Form::default();
    typed_height(&mut form, "1080");
    typed_width(&mut form, "Infinity");
    assert_eq!(form.error(), Some("Maximum call stack size exceeded"));
}
