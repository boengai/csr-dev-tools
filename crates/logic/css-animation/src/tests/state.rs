//! What the state starts with and what each control does to it.

use super::*;

/// The numbers of step `index`, as its sliders hold them.
fn numbers(state: &Animation, index: usize) -> Vec<String> {
    Field::ALL
        .map(|field| state.steps()[index].text(field))
        .to_vec()
}

#[test]
fn the_default_config_has_the_expected_default_values() {
    let config = Config::default();
    assert_eq!(config.direction, Direction::Normal);
    assert_eq!(config.duration, 1.0);
    assert_eq!(config.fill, Fill::Forwards);
    assert_eq!(config.iteration_count, "1");
    assert_eq!(config.timing, Timing::Ease);
    let steps: Vec<_> = config
        .steps
        .iter()
        .map(|step| (step.percent, step.opacity))
        .collect();
    assert_eq!(steps, [(0, 0.0), (100, 1.0)]);
    for step in &config.steps {
        assert_eq!(step.background_color, "#6366f1");
        assert_eq!((step.rotate, step.scale), (0.0, 1.0));
        assert_eq!((step.translate_x, step.translate_y), (0.0, 0.0));
    }
}

#[test]
fn it_starts_playing_and_not_restarted() {
    let state = animation();
    assert!(state.is_playing());
    assert_eq!(state.restarts(), 0);
    assert_eq!(state.config(), &Config::default());
    assert_eq!(state.duration_text(), "1");
}

#[test]
fn a_new_step_is_the_default_one() {
    let step = Step::new(25);
    assert_eq!(step.percent, 25);
    assert_eq!(step.background_color, "#6366f1");
    assert_eq!(step.opacity, 1.0);
    assert_eq!((step.rotate, step.scale), (0.0, 1.0));
    assert_eq!((step.translate_x, step.translate_y), (0.0, 0.0));
}

#[test]
fn each_slider_reads_what_it_holds_and_is_set_with_number() {
    let mut state = animation();
    for (field, text, held) in [
        (Field::TranslateX, "-120", "-120"),
        (Field::TranslateY, "75", "75"),
        (Field::Rotate, "270", "270"),
        (Field::Scale, "1.7", "1.7"),
        (Field::Opacity, "0.33", "0.33"),
    ] {
        state.set_step(0, field, text);
        assert_eq!(state.steps()[0].text(field), held);
        assert_eq!(
            state.steps()[0].get(field),
            held.parse::<f64>().unwrap_or(f64::NAN)
        );
        assert_eq!(
            state.steps()[1].text(field),
            Step::new(100).text(field),
            "the other step"
        );
    }
}

#[test]
fn a_slider_box_that_is_empty_is_zero_and_a_lone_minus_is_not_a_number() {
    let mut state = animation();
    state.set_step(1, Field::TranslateX, "");
    assert_eq!(state.steps()[1].text(Field::TranslateX), "0");
    state.set_step(1, Field::TranslateY, "-");
    assert_eq!(state.steps()[1].text(Field::TranslateY), "NaN");
    assert!(state.css().contains("translateY(NaNpx)"));
}

#[test]
fn what_is_not_a_number_is_kept_as_nan_and_infinities_as_they_are() {
    let mut state = animation();
    state.set_step(0, Field::Rotate, "abc");
    state.set_step(0, Field::Scale, "Infinity");
    state.set_step(0, Field::Opacity, "1e400");
    assert_eq!(
        numbers(&state, 0),
        ["0", "0", "NaN", "Infinity", "Infinity"]
    );
}

#[test]
fn the_duration_is_number_of_what_the_box_holds() {
    let mut state = animation();
    state.set_duration("2.5");
    assert_eq!(state.duration_text(), "2.5");
    state.set_duration("");
    assert_eq!(state.duration_text(), "0");
    state.set_duration("-");
    assert_eq!(state.duration_text(), "NaN");
    assert!(state.css().contains("custom-animation NaNs ease"));
}

#[test]
fn the_selects_and_the_iteration_box_set_their_own_setting() {
    let mut state = animation();
    state.set_timing(Timing::Linear);
    state.set_direction(Direction::Alternate);
    state.set_fill(Fill::Unfilled);
    state.set_iteration_count("infinite");
    assert_eq!(state.config().timing, Timing::Linear);
    assert_eq!(state.config().direction, Direction::Alternate);
    assert_eq!(state.config().fill, Fill::Unfilled);
    assert_eq!(state.config().iteration_count, "infinite");
}

#[test]
fn every_change_to_the_animation_starts_the_preview_over() {
    let mut state = animation();
    let changes: [fn(&mut Animation); 8] = [
        |s| s.set_duration("2"),
        |s| s.set_timing(Timing::EaseOut),
        |s| s.set_direction(Direction::Reverse),
        |s| s.set_fill(Fill::Both),
        |s| s.set_iteration_count("2"),
        |s| s.set_step(0, Field::Rotate, "9"),
        |s| s.set_color(0, "#000000"),
        |s| s.add_step(50),
    ];
    for (done, change) in changes.iter().enumerate() {
        change(&mut state);
        assert_eq!(state.restarts(), u32::try_from(done + 1).unwrap_or(0));
    }
    state.remove_step(0);
    assert_eq!(state.restarts(), 9);
}

#[test]
fn a_change_to_a_keyframe_that_is_not_there_changes_nothing_but_still_restarts() {
    let mut state = animation();
    state.set_step(5, Field::Rotate, "90");
    state.set_color(5, "#ffffff");
    assert_eq!(state.config(), &Config::default());
    assert_eq!(state.restarts(), 2);
}

#[test]
fn the_buttons_offer_the_percentages_that_have_no_keyframe() {
    let mut state = animation();
    assert_eq!(state.addable(), [25, 50, 75]);
    state.add_step(50);
    assert_eq!(state.addable(), [25, 75]);
    state.add_step(25);
    state.add_step(75);
    assert_eq!(state.addable(), Vec::<u8>::new());
}

#[test]
fn a_keyframe_added_is_kept_in_order_and_is_the_default_one() {
    let mut state = animation();
    state.add_step(75);
    state.add_step(25);
    let percents: Vec<_> = state.steps().iter().map(|step| step.percent).collect();
    assert_eq!(percents, [0, 25, 75, 100]);
    assert_eq!(state.steps()[1], Step::new(25));
}

#[test]
fn a_percentage_that_has_a_keyframe_or_is_not_offered_adds_nothing() {
    let mut state = animation();
    state.add_step(0);
    state.add_step(100);
    state.add_step(30);
    state.add_step(101);
    assert_eq!(state.steps().len(), 2);
    assert_eq!(state.restarts(), 0);
}

#[test]
fn keyframes_can_be_removed_down_to_two() {
    let mut state = animation();
    state.add_step(25);
    state.add_step(50);
    assert_eq!(state.steps().len(), 4);
    state.remove_step(1);
    let percents: Vec<_> = state.steps().iter().map(|step| step.percent).collect();
    assert_eq!(percents, [0, 50, 100]);
    state.remove_step(2);
    assert_eq!(state.steps().len(), 2);
    let restarts = state.restarts();
    state.remove_step(0);
    state.remove_step(1);
    assert_eq!(state.steps().len(), 2);
    assert_eq!(
        state.restarts(),
        restarts,
        "the buttons are not drawn at two"
    );
}

#[test]
fn removing_a_keyframe_that_is_not_there_does_nothing() {
    let mut state = animation();
    state.add_step(50);
    let before = state.clone();
    state.remove_step(3);
    assert_eq!(state, before);
}

#[test]
fn pause_and_play_do_not_restart_and_restart_plays_again() {
    let mut state = animation();
    state.toggle_playing();
    assert!(!state.is_playing());
    assert_eq!(state.restarts(), 0);
    state.restart();
    assert!(state.is_playing());
    assert_eq!(state.restarts(), 1);
    state.restart();
    assert_eq!(state.restarts(), 2);
}

#[test]
fn the_sliders_ranges_and_steps_are_mains() {
    let ranges = Field::ALL.map(|field| (field.label(), field.range(), field.step()));
    assert_eq!(
        ranges,
        [
            ("Translate X", (-200.0, 200.0), 1.0),
            ("Translate Y", (-200.0, 200.0), 1.0),
            ("Rotate", (0.0, 360.0), 1.0),
            ("Scale", (0.1, 3.0), 0.1),
            ("Opacity", (0.0, 1.0), 0.01),
        ]
    );
    assert_eq!(DURATION_RANGE, (0.1, 10.0));
    assert_eq!(DURATION_STEP, 0.1);
    assert_eq!(PERCENTS, [0, 25, 50, 75, 100]);
}
