//! What the preview wears.

use super::*;

#[test]
fn the_preview_animation_is_the_shorthand_main_writes() {
    assert_eq!(
        animation().preview_animation(),
        "csr-anim-preview 1s ease 1 normal forwards"
    );
}

#[test]
fn every_setting_reaches_the_preview_in_its_place() {
    let mut state = animation();
    state.set_duration("2.5");
    state.set_timing(Timing::EaseIn);
    state.set_iteration_count("infinite");
    state.set_direction(Direction::Reverse);
    state.set_fill(Fill::Backwards);
    assert_eq!(
        state.preview_animation(),
        "csr-anim-preview 2.5s ease-in infinite reverse backwards"
    );
}

#[test]
fn the_preview_writes_the_iteration_count_as_typed_and_the_css_as_a_number() {
    let mut state = animation();
    state.set_iteration_count("0x10");
    assert_eq!(
        state.preview_animation(),
        "csr-anim-preview 1s ease 0x10 normal forwards"
    );
    assert!(
        state
            .css()
            .contains("animation: custom-animation 1s ease 16 normal forwards;")
    );
    state.set_iteration_count("-2");
    assert!(state.preview_animation().contains(" ease 1 normal"));
}

#[test]
fn the_preview_runs_and_pauses() {
    let mut state = animation();
    assert_eq!(state.play_state(), "running");
    state.toggle_playing();
    assert_eq!(state.play_state(), "paused");
    state.toggle_playing();
    assert_eq!(state.play_state(), "running");
}

#[test]
fn the_preview_frames_are_the_keyframes_from_zero_up() {
    let frames = animation().preview_frames();
    assert_eq!(
        frames,
        [
            Frame {
                percent: 0,
                opacity: "0".to_owned(),
                transform: "translateX(0px) translateY(0px) rotate(0deg) scale(1)".to_owned(),
                background_color: "#6366f1".to_owned(),
            },
            Frame {
                percent: 100,
                opacity: "1".to_owned(),
                transform: "translateX(0px) translateY(0px) rotate(0deg) scale(1)".to_owned(),
                background_color: "#6366f1".to_owned(),
            },
        ]
    );
}

#[test]
fn the_frames_follow_the_sliders_and_the_colour() {
    let mut state = animation();
    state.add_step(50);
    state.set_step(1, Field::Rotate, "180");
    state.set_step(1, Field::Scale, "2.5");
    state.set_step(1, Field::TranslateX, "-40");
    state.set_step(1, Field::TranslateY, "12");
    state.set_step(1, Field::Opacity, "0.5");
    state.set_color(1, "#ff0000");
    let frames = state.preview_frames();
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[1].percent, 50);
    assert_eq!(frames[1].opacity, "0.5");
    assert_eq!(
        frames[1].transform,
        "translateX(-40px) translateY(12px) rotate(180deg) scale(2.5)"
    );
    assert_eq!(frames[1].background_color, "#ff0000");
}

#[test]
fn the_square_wears_the_first_keyframes_colour() {
    let mut state = animation();
    assert_eq!(state.preview_color(), "#6366f1");
    state.set_color(1, "#00ff00");
    assert_eq!(state.preview_color(), "#6366f1");
    state.set_color(0, "#112233");
    assert_eq!(state.preview_color(), "#112233");
}

#[test]
fn the_square_wears_the_colour_of_whichever_keyframe_is_first() {
    let mut state = animation();
    state.add_step(50);
    state.remove_step(0);
    assert_eq!(state.steps()[0].percent, 50);
    state.set_color(0, "#abcdef");
    assert_eq!(state.preview_color(), "#abcdef");
    state.add_step(0);
    assert_eq!(state.preview_color(), "#6366f1");
}
