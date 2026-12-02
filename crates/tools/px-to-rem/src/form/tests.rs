//! What each thing the visitor does leaves in the boxes and the status slot:
//! `main`'s handlers, and the journey of `e2e/utility-tools.spec.ts` that
//! decides the state.

use logic_px_to_rem::{Side, Source};

use super::*;

/// What the pause, run, would leave, after `job`: the owner's timer.
fn paused(form: &mut Form, job: Option<Input>) {
    form.solved(&job.expect("a change to a box that is not cleared is solved"));
}

fn typed_px(form: &mut Form, value: &str) {
    let job = form.type_px(value.to_owned());
    paused(form, job);
}

fn typed_rem(form: &mut Form, value: &str) {
    let job = form.type_rem(value.to_owned());
    paused(form, job);
}

fn typed_base(form: &mut Form, value: &str) {
    let job = form.type_base(value.to_owned());
    form.solved(&job);
}

fn boxes(form: &Form) -> (&str, &str, &str) {
    (form.px(), form.rem(), form.base())
}

#[test]
fn it_starts_with_a_base_of_16_and_nothing_else() {
    let form = Form::default();
    assert_eq!(boxes(&form), ("", "", "16"));
    assert_eq!(form.error(), None);
    assert!(form.base_is_usable());
}

#[test]
fn a_typed_box_shows_what_was_typed_before_it_is_solved() {
    let mut form = Form::default();
    let job = form.type_px("32".to_owned()).unwrap();
    assert_eq!(boxes(&form), ("32", "", "16"));
    assert_eq!(job.source, Source::Px);
    assert_eq!(job.px, "32");
    assert_eq!(job.last_edited, Side::Px);
}

#[test]
fn a_job_holds_the_changed_box_and_the_others_as_they_were() {
    let mut form = Form::default();
    typed_px(&mut form, "32");
    let job = form.type_rem("3".to_owned()).unwrap();
    assert_eq!(
        (job.px.as_str(), job.rem.as_str(), job.base.as_str()),
        ("32", "3", "16")
    );
    assert_eq!(job.source, Source::Rem);
    assert_eq!(job.last_edited, Side::Rem);
    let job = form.type_base("8".to_owned());
    assert_eq!(job.source, Source::Base);
    assert_eq!(job.last_edited, Side::Rem);
    assert_eq!(job.base, "8");
}

/// The journey: 16 typed in the first box is 1 rem.
#[test]
fn converts_px_to_rem() {
    let mut form = Form::default();
    typed_px(&mut form, "16");
    assert_eq!(boxes(&form), ("16", "1", "16"));
}

#[test]
fn converts_rem_to_px() {
    let mut form = Form::default();
    typed_rem(&mut form, "1.5");
    assert_eq!(boxes(&form), ("24", "1.5", "16"));
}

#[test]
fn a_new_base_works_the_length_not_edited_last_out_again() {
    let mut form = Form::default();
    typed_px(&mut form, "16");
    typed_base(&mut form, "8");
    assert_eq!(boxes(&form), ("16", "2", "8"));
    typed_rem(&mut form, "2");
    typed_base(&mut form, "10");
    assert_eq!(boxes(&form), ("20", "2", "10"));
}

#[test]
fn a_new_base_with_no_length_leaves_the_boxes_alone() {
    let mut form = Form::default();
    typed_base(&mut form, "20");
    assert_eq!(boxes(&form), ("", "", "20"));
    assert_eq!(form.error(), None);
}

#[test]
fn clearing_the_px_box_clears_the_rem_box_and_the_error() {
    let mut form = Form::default();
    typed_px(&mut form, "abc");
    assert!(form.error().is_some());
    assert_eq!(form.type_px(String::new()), None);
    assert_eq!(boxes(&form), ("", "", "16"));
    assert_eq!(form.error(), None);
}

#[test]
fn clearing_the_rem_box_clears_the_px_box_and_the_error() {
    let mut form = Form::default();
    typed_rem(&mut form, "xyz");
    assert!(form.error().is_some());
    assert_eq!(form.type_rem("  ".to_owned()), None);
    // The box keeps what was typed, as `main`'s does, and the other goes.
    assert_eq!(boxes(&form), ("", "  ", "16"));
    assert_eq!(form.error(), None);
}

#[test]
fn clearing_a_box_makes_it_the_one_edited_last() {
    let mut form = Form::default();
    typed_rem(&mut form, "2");
    form.type_px(String::new());
    let job = form.type_base("8".to_owned());
    assert_eq!(job.last_edited, Side::Px);
    form.type_rem(String::new());
    assert_eq!(form.type_base("8".to_owned()).last_edited, Side::Rem);
}

/// A failed solve clears the length that was not typed in, so a stale
/// conversion never sits next to the message.
#[test]
fn a_px_that_is_not_a_number_clears_the_rem_and_shows_its_message() {
    let mut form = Form::default();
    typed_px(&mut form, "16");
    typed_px(&mut form, "1x");
    assert_eq!(boxes(&form), ("1x", "", "16"));
    assert_eq!(form.error(), Some("Enter a valid PX value (e.g., 16)"));
}

#[test]
fn a_rem_that_is_not_a_number_clears_the_px_and_shows_its_message() {
    let mut form = Form::default();
    typed_rem(&mut form, "1");
    typed_rem(&mut form, "1x");
    assert_eq!(boxes(&form), ("", "1x", "16"));
    assert_eq!(form.error(), Some("Enter a valid REM value (e.g., 1)"));
}

/// A base that is not above 0 clears the length the base would have worked
/// out, and the base box stays as typed.
#[test]
fn a_bad_base_clears_the_length_not_edited_last() {
    for bad in ["", "0", "-4", "abc"] {
        let mut form = Form::default();
        typed_px(&mut form, "16");
        typed_base(&mut form, bad);
        assert_eq!(boxes(&form), ("16", "", bad), "{bad:?}");
        assert_eq!(
            form.error(),
            Some("Base font size must be a positive number (e.g., 16)"),
            "{bad:?}"
        );
        assert!(!form.base_is_usable(), "{bad:?}");
    }
    let mut form = Form::default();
    typed_rem(&mut form, "1");
    typed_base(&mut form, "0");
    assert_eq!(boxes(&form), ("", "1", "0"));
}

#[test]
fn a_valid_base_after_a_bad_one_clears_the_message_and_converts_again() {
    let mut form = Form::default();
    typed_px(&mut form, "16");
    typed_base(&mut form, "0");
    typed_base(&mut form, "4");
    assert_eq!(boxes(&form), ("16", "4", "4"));
    assert_eq!(form.error(), None);
}

#[test]
fn a_good_solve_clears_the_message() {
    let mut form = Form::default();
    typed_px(&mut form, "abc");
    typed_px(&mut form, "16");
    assert_eq!(boxes(&form), ("16", "1", "16"));
    assert_eq!(form.error(), None);
}

/// The line under the boxes names the base while it reads as a number above 0.
#[test]
fn the_base_is_named_while_it_is_above_zero() {
    for (base, shown) in [
        ("16", true),
        ("0.5", true),
        ("1e1", true),
        (" 8 ", true),
        ("0", false),
        ("-1", false),
        ("", false),
        ("abc", false),
        ("NaN", false),
    ] {
        let mut form = Form::default();
        form.type_base(base.to_owned());
        assert_eq!(form.base_is_usable(), shown, "{base:?}");
    }
}

/// A conversion that the solve rounds shows the rounded text.
#[test]
fn a_conversion_shows_six_places_at_most() {
    let mut form = Form::default();
    typed_px(&mut form, "1");
    typed_base(&mut form, "3");
    assert_eq!(boxes(&form), ("1", "0.333333", "3"));
}
