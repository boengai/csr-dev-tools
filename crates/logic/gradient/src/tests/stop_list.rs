use super::*;

#[test]
fn a_stop_takes_a_colour() {
    let mut gradient = Gradient::default();
    gradient.set_color(1, "#123456");
    assert_eq!(gradient.stops()[1].color, "#123456");
    assert_eq!(gradient.stops()[0].color, "#667eea");
    gradient.set_color(9, "#ffffff");
    assert_eq!(gradient.stops().len(), 2);
}

#[test]
fn a_stop_takes_a_position() {
    let mut gradient = Gradient::default();
    gradient.set_position(0, "40");
    assert_eq!(gradient.position_text(0), "40");
    assert_eq!(gradient.position_text(1), "100");
    assert_eq!(
        gradient.css(),
        "linear-gradient(135deg, #667eea 40%, #764ba2 100%)"
    );
}

#[test]
fn an_empty_position_box_is_zero_and_text_that_is_not_a_number_is_dropped() {
    let mut gradient = Gradient::default();
    gradient.set_position(1, "");
    assert_eq!(gradient.position_text(1), "0");
    gradient.set_position(1, "-");
    gradient.set_position(1, "x");
    assert_eq!(gradient.position_text(1), "0");
    gradient.set_position(7, "5");
    assert_eq!(gradient.stops().len(), 2);
    assert_eq!(gradient.position_text(7), "");
}

#[test]
fn a_position_outside_the_slider_is_kept_and_only_the_css_holds_it() {
    let mut gradient = Gradient::default();
    gradient.set_position(0, "-20");
    gradient.set_position(1, "150");
    assert_eq!(gradient.position_text(0), "-20");
    assert_eq!(gradient.position_text(1), "150");
    assert_eq!(
        gradient.css(),
        "linear-gradient(135deg, #667eea 0%, #764ba2 100%)"
    );
}

#[test]
fn an_added_stop_is_at_fifty_with_the_next_colour_of_the_palette() {
    let mut gradient = Gradient::default();
    gradient.add_stop();
    let added = &gradient.stops()[2];
    assert_eq!((added.color.as_str(), added.position), ("#f093fb", 50.0));
    assert_eq!(
        gradient.css(),
        "linear-gradient(135deg, #667eea 0%, #f093fb 50%, #764ba2 100%)"
    );
    gradient.add_stop();
    assert_eq!(gradient.stops()[3].color, "#f5576c");
}

#[test]
fn the_palette_comes_round_again_after_eight() {
    let mut gradient = Gradient::default();
    for _ in 0..8 {
        gradient.add_stop();
    }
    let colors: Vec<_> = gradient.stops().iter().map(|s| s.color.as_str()).collect();
    assert_eq!(colors.len(), 10);
    assert_eq!(&colors[..8], PALETTE);
    assert_eq!(colors[8], "#667eea");
    assert_eq!(colors[9], "#764ba2");
}

#[test]
fn each_stop_has_an_id_of_its_own_that_a_removal_does_not_reuse() {
    let mut gradient = Gradient::default();
    gradient.add_stop();
    gradient.add_stop();
    let ids = |gradient: &Gradient| gradient.stops().iter().map(|s| s.id).collect::<Vec<_>>();
    assert_eq!(ids(&gradient), [0, 1, 2, 3]);
    gradient.remove_stop(1);
    assert_eq!(ids(&gradient), [0, 2, 3]);
    gradient.add_stop();
    assert_eq!(ids(&gradient), [0, 2, 3, 4]);
}

#[test]
fn a_stop_is_removed_while_more_than_two_remain() {
    let mut gradient = Gradient::default();
    assert!(!gradient.can_remove());
    gradient.remove_stop(0);
    assert_eq!(gradient.stops().len(), 2);
    gradient.add_stop();
    assert!(gradient.can_remove());
    gradient.remove_stop(0);
    assert_eq!(gradient.stops().len(), 2);
    assert_eq!(gradient.stops()[0].color, "#764ba2");
    assert!(!gradient.can_remove());
}

#[test]
fn removing_a_stop_that_is_not_there_does_nothing() {
    let mut gradient = Gradient::default();
    gradient.add_stop();
    gradient.remove_stop(3);
    gradient.remove_stop(usize::MAX);
    assert_eq!(gradient.stops().len(), 3);
}

#[test]
fn the_declaration_is_the_css_in_a_background() {
    assert_eq!(
        Gradient::default().declaration(),
        "background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);"
    );
}
