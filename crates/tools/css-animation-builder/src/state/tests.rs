//! What each handler of the page does to the state: the page's events are
//! delivered to the handlers `Builder` makes, in a render of its own.

use std::cell::RefCell;

use super::*;

thread_local! {
    /// The state and handlers of the last render of `probe`.
    static SLOT: RefCell<Option<(Signal<Animation>, Handlers)>> = const { RefCell::new(None) };
}

/// A component that holds the state and the handlers as `Builder` does, and
/// leaves them where the test can reach them.
fn probe() -> Element {
    let animation = use_signal(Animation::default);
    let handlers = handlers(animation);
    SLOT.with(|slot| *slot.borrow_mut() = Some((animation, handlers)));
    rsx! {}
}

/// The state after `act` called the handlers.
fn after(act: impl FnOnce(&Handlers)) -> Animation {
    let mut dom = VirtualDom::new(probe);
    dom.rebuild_in_place();
    let held = SLOT.with(|slot| slot.borrow_mut().take());
    let (animation, handlers) = held.expect("the probe rendered");
    dom.in_runtime(|| {
        act(&handlers);
        animation()
    })
}

#[test]
fn the_selects_set_their_own_keyword() {
    let animation = after(|handlers| {
        handlers.timing.call("ease-in-out".to_owned());
        handlers.direction.call("alternate-reverse".to_owned());
        handlers.fill.call("both".to_owned());
    });
    assert_eq!(animation.config().timing, Timing::EaseInOut);
    assert_eq!(animation.config().direction, Direction::AlternateReverse);
    assert_eq!(animation.config().fill, Fill::Both);
}

#[test]
fn a_keyword_no_option_names_changes_nothing() {
    let animation = after(|handlers| {
        handlers
            .timing
            .call("cubic-bezier(0.1, 0.7, 1, 0.1)".to_owned());
        handlers.direction.call("sideways".to_owned());
        handlers.fill.call("ease".to_owned());
    });
    assert_eq!(animation, Animation::default());
}

#[test]
fn the_duration_and_the_iteration_boxes_set_their_setting() {
    let animation = after(|handlers| {
        handlers.duration.call("2.5".to_owned());
        handlers.iterations.call("infinite".to_owned());
    });
    assert_eq!(animation.duration_text(), "2.5");
    assert_eq!(animation.config().iteration_count, "infinite");
}

#[test]
fn a_slider_and_a_colour_of_a_keyframe_set_that_keyframe() {
    let animation = after(|handlers| {
        handlers.step.call((1, Field::Rotate, "90".to_owned()));
        handlers.color.call((0, "#ff0000".to_owned()));
    });
    assert_eq!(animation.steps()[1].text(Field::Rotate), "90");
    assert_eq!(animation.steps()[0].text(Field::Rotate), "0");
    assert_eq!(animation.steps()[0].background_color, "#ff0000");
    assert_eq!(animation.steps()[1].background_color, "#6366f1");
}

#[test]
fn the_chips_add_a_keyframe_and_the_cross_removes_one() {
    let added = after(|handlers| handlers.add.call(50));
    let percents: Vec<_> = added.steps().iter().map(|step| step.percent).collect();
    assert_eq!(percents, [0, 50, 100]);
    let removed = after(|handlers| {
        handlers.add.call(50);
        handlers.remove.call(1);
    });
    assert_eq!(removed.steps().len(), 2);
    assert_eq!(after(|h| h.remove.call(0)).steps().len(), 2);
}

#[test]
fn pause_toggles_and_restart_plays_from_the_start() {
    let paused = after(|handlers| handlers.pause.call(()));
    assert!(!paused.is_playing());
    let restarted = after(|handlers| {
        handlers.pause.call(());
        handlers.restart.call(());
    });
    assert!(restarted.is_playing());
    assert_eq!(restarted.restarts(), 1);
}
