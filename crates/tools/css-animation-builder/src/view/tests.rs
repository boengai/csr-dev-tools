//! What `main`'s `CssAnimationBuilder.tsx` draws that the state decides.

mod page;

use page::render;

use super::*;
use logic_css_animation::{Direction, Field, Fill, Timing};

/// A state with three keyframes.
fn three() -> Animation {
    let mut animation = Animation::default();
    animation.add_step(50);
    animation
}

#[test]
fn the_page_has_its_headings_and_buttons_as_main_names_them() {
    let page = render(Animation::default());
    for text in [
        "\u{275a}\u{275a} Pause",
        "\u{21bb} Restart",
        "Duration (s)",
        "Timing Function",
        "Iteration Count",
        "Direction",
        "Fill Mode",
        "CSS Output",
    ] {
        assert_eq!(page.count(text), 1, "{text}");
    }
}

#[test]
fn each_keyframe_has_its_percent_five_sliders_and_a_colour() {
    let page = render(Animation::default());
    assert_eq!(page.count("0%"), 1);
    assert_eq!(page.count("100%"), 1);
    for label in ["Translate X", "Translate Y", "Rotate", "Scale", "Opacity"] {
        assert_eq!(page.count(label), 2, "{label}: one for each keyframe");
    }
    assert_eq!(
        page.attrs("aria-label")
            .iter()
            .filter(|n| **n == "BG Color")
            .count(),
        2
    );
}

#[test]
fn the_sliders_run_over_main_s_ranges() {
    let page = render(Animation::default());
    let (mut min, mut max) = (page.attrs("min"), page.attrs("max"));
    min.sort_unstable();
    max.sort_unstable();
    // Two keyframes of five sliders and the duration, each a range and a box.
    assert_eq!(min.iter().filter(|m| **m == "-200").count(), 8);
    assert_eq!(max.iter().filter(|m| **m == "200").count(), 8);
    assert_eq!(max.iter().filter(|m| **m == "360").count(), 4);
    assert_eq!(max.iter().filter(|m| **m == "3").count(), 4);
    assert_eq!(max.iter().filter(|m| **m == "1").count(), 4);
    assert_eq!(max.iter().filter(|m| **m == "10").count(), 2);
    assert_eq!(min.iter().filter(|m| **m == "0.1").count(), 6);
    let mut steps = page.attrs("step");
    steps.sort_unstable();
    assert_eq!(steps.iter().filter(|s| **s == "0.01").count(), 2);
    assert_eq!(steps.iter().filter(|s| **s == "0.1").count(), 3);
}

#[test]
fn the_remove_cross_is_drawn_only_while_there_are_more_than_two_keyframes() {
    assert!(
        render(Animation::default())
            .attrs("aria-label")
            .iter()
            .all(|n| !n.starts_with("Remove"))
    );
    let page = render(three());
    let names = page.attrs("aria-label");
    for number in 1..=3 {
        assert!(
            names.contains(&format!("Remove keyframe {number}").as_str()),
            "{number}"
        );
    }
}

#[test]
fn a_chip_is_drawn_for_each_percent_with_no_keyframe() {
    let page = render(Animation::default());
    for chip in ["+ 25%", "+ 50%", "+ 75%"] {
        assert_eq!(page.count(chip), 1, "{chip}");
    }
    assert_eq!(page.count("+ 0%"), 0);
    let mut full = three();
    full.add_step(25);
    full.add_step(75);
    let page = render(full);
    assert!(page.texts.iter().all(|text| !text.starts_with("+ ")));
}

#[test]
fn the_settings_show_what_the_state_holds() {
    let mut animation = Animation::default();
    animation.set_timing(Timing::EaseInOut);
    animation.set_direction(Direction::AlternateReverse);
    animation.set_fill(Fill::Backwards);
    animation.set_duration("2.5");
    animation.set_iteration_count("infinite");
    let page = render(animation);
    for shown in ["ease-in-out", "alternate-reverse", "backwards"] {
        assert_eq!(page.count(shown), 1, "{shown}");
    }
    let values = page.attrs("value");
    assert!(values.contains(&"2.5"));
    assert!(values.contains(&"infinite"));
    assert_eq!(page.attrs("placeholder"), ["1 or infinite"]);
}

#[test]
fn the_output_is_the_css_with_a_copy_button_for_it() {
    let animation = three();
    let page = render(animation.clone());
    assert_eq!(page.count(&animation.css()), 1);
    assert!(
        page.attrs("aria-label")
            .contains(&"Copy CSS animation to clipboard")
    );
}

#[test]
fn the_play_button_says_play_while_paused() {
    let mut animation = Animation::default();
    animation.toggle_playing();
    let page = render(animation);
    assert_eq!(page.count("\u{25b6} Play"), 1);
    assert_eq!(page.count("\u{275a}\u{275a} Pause"), 0);
    assert_eq!(page.properties_named("animation-play-state"), ["paused"]);
}

#[test]
fn the_preview_wears_its_animation_as_style_properties() {
    let mut animation = Animation::default();
    animation.set_color(0, "#112233");
    animation.set_duration("2");
    let page = render(animation);
    let (properties, strings) = page.style();
    assert_eq!(strings, Vec::<&str>::new());
    assert_eq!(
        properties,
        [
            ("background-color", "#112233"),
            ("animation", "csr-anim-preview 2s ease 1 normal forwards"),
            ("animation-play-state", "running"),
        ]
    );
}

#[test]
fn the_keyframes_are_the_rule_the_stylesheet_is_given() {
    let rule = crate::preview::keyframes(&three().preview_frames());
    let rule = rule.expect("a rule");
    assert_eq!(rule.name(), "csr-anim-preview");
    let offsets: Vec<_> = rule
        .frames()
        .iter()
        .map(platform::stylesheet::Frame::offset)
        .collect();
    assert_eq!(offsets, ["0%", "50%", "100%"]);
    let declarations: Vec<_> = rule.frames()[1]
        .declarations()
        .iter()
        .map(|d| (d.property(), d.value()))
        .collect();
    assert_eq!(
        declarations,
        [
            ("opacity", "1"),
            (
                "transform",
                "translateX(0px) translateY(0px) rotate(0deg) scale(1)"
            ),
            ("background-color", "#6366f1"),
        ]
    );
}

/// ADR-0034 §11: the preview's values are style properties, which the browser
/// parses as values, and its keyframes go to the CSSOM as declarations, never
/// as rule text. A text that tries to close a rule and open another is, in the
/// keyframes, refused; in the preview, the value of its own property alone; and
/// nowhere a `style` string.
#[test]
fn text_that_breaks_out_of_a_rule_never_reaches_one() {
    let evil = [
        "red; } body { display: none",
        "red } @import url(//evil.example/x.css); a {",
        "} * { background: url(//evil.example/p.png) } .a {",
        "1px; background-image: url(https://example.com/x)\" onload=\"alert(1)",
        "}</style><img src=x onerror=alert(1)>",
    ];
    for text in evil {
        let mut animation = Animation::default();
        animation.set_iteration_count(text);
        animation.set_duration(text);
        animation.set_color(0, text);
        animation.set_step(1, Field::Rotate, text);
        assert!(
            crate::preview::keyframes(&animation.preview_frames()).is_err(),
            "{text}"
        );
        let page = render(animation);
        let (properties, strings) = page.style();
        assert_eq!(strings, Vec::<&str>::new(), "{text}");
        assert!(
            properties
                .iter()
                .all(|(name, _)| *name != "background-image"),
            "{text}"
        );
        let animations: Vec<_> = properties
            .iter()
            .filter(|(name, _)| *name == "animation")
            .collect();
        assert_eq!(
            animations,
            [&("animation", "csr-anim-preview NaNs ease 1 normal forwards")],
            "{text}"
        );
    }
}

#[test]
fn an_iteration_count_that_reads_as_a_number_reaches_the_preview_as_typed() {
    let mut animation = Animation::default();
    animation.set_iteration_count("1e3");
    let page = render(animation);
    let (properties, _) = page.style();
    assert!(properties.contains(&("animation", "csr-anim-preview 1s ease 1e3 normal forwards")));
}

#[test]
fn numbers_that_are_not_plain_are_still_only_a_value_of_their_own_property() {
    let mut animation = Animation::default();
    animation.set_step(0, Field::Scale, "1e21");
    animation.set_step(0, Field::Rotate, "0x10");
    animation.set_step(1, Field::TranslateX, "-");
    let rule = crate::preview::keyframes(&animation.preview_frames()).expect("a rule");
    let transforms: Vec<_> = rule
        .frames()
        .iter()
        .map(|f| f.declarations()[1].value())
        .collect();
    assert_eq!(
        transforms,
        [
            "translateX(0px) translateY(0px) rotate(16deg) scale(1e+21)",
            "translateX(NaNpx) translateY(0px) rotate(0deg) scale(1)",
        ]
    );
}
