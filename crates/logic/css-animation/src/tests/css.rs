//! `css-animation.spec.ts`, case by case.

use super::*;

#[test]
fn build_transform_string_combines_translate_rotate_and_scale() {
    let step = step(0, 1.0, 45.0, 1.5, 10.0, -20.0);
    assert_eq!(
        step.transform(),
        "translateX(10px) translateY(-20px) rotate(45deg) scale(1.5)"
    );
}

#[test]
fn generates_correct_css_for_a_simple_fade_in() {
    let css = generate_animation_css(&Config::default());
    assert!(css.contains("@keyframes custom-animation"));
    assert!(css.contains("0% {"));
    assert!(css.contains("opacity: 0;"));
    assert!(css.contains("100% {"));
    assert!(css.contains("opacity: 1;"));
}

#[test]
fn generates_a_multi_keyframe_animation_with_transforms() {
    let css = generate_animation_css(&with_steps(vec![
        step(0, 1.0, 0.0, 1.0, 0.0, 0.0),
        step(50, 1.0, 180.0, 2.0, 100.0, 0.0),
        step(100, 1.0, 360.0, 1.0, 0.0, 0.0),
    ]));
    assert!(css.contains("50% {"));
    assert!(css.contains("rotate(180deg)"));
    assert!(css.contains("scale(2)"));
    assert!(css.contains("translateX(100px)"));
}

#[test]
fn includes_the_animation_shorthand_with_all_properties() {
    let css = generate_animation_css(&Config::default());
    assert!(css.contains("animation: custom-animation 1s ease 1 normal forwards;"));
}

#[test]
fn outputs_an_infinite_iteration_count() {
    let config = Config {
        iteration_count: "infinite".to_owned(),
        ..Config::default()
    };
    assert!(generate_animation_css(&config).contains("infinite"));
}

#[test]
fn outputs_an_alternate_direction() {
    let config = Config {
        direction: Direction::Alternate,
        ..Config::default()
    };
    assert!(generate_animation_css(&config).contains("alternate"));
}

#[test]
fn sorts_keyframes_by_percent() {
    let css = generate_animation_css(&with_steps(vec![
        step(100, 1.0, 0.0, 1.0, 0.0, 0.0),
        step(0, 0.0, 0.0, 1.0, 0.0, 0.0),
        step(50, 0.5, 0.0, 1.0, 0.0, 0.0),
    ]));
    let (zero, fifty, hundred) = (
        css.find("0% {").unwrap_or(usize::MAX),
        css.find("50% {").unwrap_or(usize::MAX),
        css.find("100% {").unwrap_or(usize::MAX),
    );
    assert!(zero < fifty);
    assert!(fifty < hundred);
}

#[test]
fn produces_valid_css_from_the_default_config() {
    let css = generate_animation_css(&Config::default());
    assert!(css.contains("@keyframes"));
    assert!(css.contains(".animated-element {"));
    assert!(css.contains("animation:"));
}

#[test]
fn the_whole_default_css_is_laid_out_as_main_lays_it_out() {
    let expected = "@keyframes custom-animation {
  0% {
    opacity: 0;
    transform: translateX(0px) translateY(0px) rotate(0deg) scale(1);
    background-color: #6366f1;
  }
  100% {
    opacity: 1;
    transform: translateX(0px) translateY(0px) rotate(0deg) scale(1);
    background-color: #6366f1;
  }
}

.animated-element {
  animation: custom-animation 1s ease 1 normal forwards;
}";
    assert_eq!(generate_animation_css(&Config::default()), expected);
    assert_eq!(animation().css(), expected);
}

#[test]
fn every_setting_reaches_the_shorthand_in_its_place() {
    let config = Config {
        direction: Direction::AlternateReverse,
        duration: 2.5,
        fill: Fill::Both,
        iteration_count: "3".to_owned(),
        timing: Timing::EaseInOut,
        ..Config::default()
    };
    assert!(
        generate_animation_css(&config)
            .ends_with("animation: custom-animation 2.5s ease-in-out 3 alternate-reverse both;\n}")
    );
}

#[test]
fn a_step_is_written_with_its_colour_and_javascript_numbers() {
    let mut odd = step(25, 0.1 + 0.2, 1e21, 1e-7, -0.0, f64::NAN);
    odd.background_color = "#abcdef".to_owned();
    assert_eq!(
        generate_animation_css(&with_steps(vec![odd]))
            .split("\n}")
            .next(),
        Some(
            "@keyframes custom-animation {\n  25% {\n    opacity: 0.30000000000000004;\n    transform: translateX(0px) translateY(NaNpx) rotate(1e+21deg) scale(1e-7);\n    background-color: #abcdef;\n  }"
        )
    );
}

#[test]
fn a_duration_that_is_not_a_number_is_written_as_the_number_it_is() {
    for (duration, text) in [(0.0, "0"), (f64::NAN, "NaN"), (-1.0, "-1"), (0.1, "0.1")] {
        let config = Config {
            duration,
            ..Config::default()
        };
        assert!(
            generate_animation_css(&config).contains(&format!("custom-animation {text}s ease")),
            "{text}"
        );
    }
}

#[test]
fn equal_percentages_keep_the_order_given() {
    let css = generate_animation_css(&with_steps(vec![
        step(50, 0.25, 0.0, 1.0, 0.0, 0.0),
        step(50, 0.75, 0.0, 1.0, 0.0, 0.0),
        step(0, 0.0, 0.0, 1.0, 0.0, 0.0),
    ]));
    let first = css.find("opacity: 0.25;").unwrap_or(usize::MAX);
    let second = css.find("opacity: 0.75;").unwrap_or(usize::MAX);
    assert!(first < second);
}

#[test]
fn the_keyword_sets_list_main_s_options_in_order() {
    let timings: Vec<_> = Timing::ALL.iter().map(|k| k.value()).collect();
    assert_eq!(
        timings,
        ["ease", "linear", "ease-in", "ease-out", "ease-in-out"]
    );
    let directions: Vec<_> = Direction::ALL.iter().map(|k| k.value()).collect();
    assert_eq!(
        directions,
        ["normal", "reverse", "alternate", "alternate-reverse"]
    );
    let fills: Vec<_> = Fill::ALL.iter().map(|k| k.value()).collect();
    assert_eq!(fills, ["none", "forwards", "backwards", "both"]);
}

#[test]
fn a_keyword_is_found_by_its_text_and_nothing_else_is() {
    assert_eq!(Timing::from_value("ease-out"), Some(Timing::EaseOut));
    assert_eq!(Direction::from_value("reverse"), Some(Direction::Reverse));
    assert_eq!(Fill::from_value("none"), Some(Fill::Unfilled));
    assert_eq!(Timing::from_value("Ease"), None);
    assert_eq!(Timing::from_value("cubic-bezier(0.1, 0.7, 1, 0.1)"), None);
    assert_eq!(Fill::from_value(""), None);
}
