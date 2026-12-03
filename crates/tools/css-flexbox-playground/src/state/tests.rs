//! What each handler of the page does to the state: the page's events are
//! delivered to the handlers `Playground` builds, in a render of its own.

use std::cell::RefCell;

use super::*;

thread_local! {
    /// The state and handlers of the last render of `probe`.
    static SLOT: RefCell<Option<(Signal<Flexbox>, Handlers)>> = const { RefCell::new(None) };
}

/// A component that holds the state and the handlers as `Playground` does, and
/// leaves them where the test can reach them.
fn probe() -> Element {
    let flexbox = use_signal(Flexbox::default);
    let handlers = handlers(flexbox);
    SLOT.with(|slot| *slot.borrow_mut() = Some((flexbox, handlers)));
    rsx! {}
}

/// The state after `act` called the handlers.
fn after(act: impl FnOnce(&Handlers)) -> Flexbox {
    let mut dom = VirtualDom::new(probe);
    dom.rebuild_in_place();
    let held = SLOT.with(|slot| slot.borrow_mut().take());
    let (flexbox, handlers) = held.expect("the probe rendered");
    dom.in_runtime(|| {
        act(&handlers);
        flexbox()
    })
}

#[test]
fn the_selects_set_their_own_keyword() {
    let flexbox = after(|handlers| {
        handlers.direction.call("column".to_owned());
        handlers.justify.call("space-evenly".to_owned());
        handlers.align.call("baseline".to_owned());
        handlers.wrap.call("wrap-reverse".to_owned());
    });
    assert_eq!(flexbox.direction, Direction::Column);
    assert_eq!(flexbox.justify_content, Justify::SpaceEvenly);
    assert_eq!(flexbox.align_items, Align::Baseline);
    assert_eq!(flexbox.wrap, Wrap::Reverse);
}

#[test]
fn a_keyword_no_option_names_changes_nothing() {
    let flexbox = after(|handlers| {
        handlers.direction.call("diagonal".to_owned());
        handlers.justify.call("stretch".to_owned());
        handlers.align.call("space-between".to_owned());
        handlers.wrap.call("row".to_owned());
    });
    assert_eq!(flexbox, Flexbox::default());
}

#[test]
fn the_gap_box_sets_the_gap() {
    assert_eq!(after(|h| h.gap.call("20".to_owned())).gap_text(), "20");
}

#[test]
fn the_plus_adds_an_item_and_the_minus_removes_one() {
    assert_eq!(after(|h| h.add.call(())).items().len(), 4);
    let removed = after(|h| {
        h.add.call(());
        h.add.call(());
        h.remove.call(());
    });
    assert_eq!(removed.items().len(), 4);
    assert_eq!(after(|h| h.remove.call(())).items().len(), 3);
}

#[test]
fn a_click_selects_the_item_and_an_item_box_sets_its_number() {
    let flexbox = after(|handlers| {
        handlers.toggle.call(2);
        handlers.item.call((2, Field::Order, "-4".to_owned()));
    });
    let selected = flexbox
        .selected()
        .map(|(index, item)| (index, item.text(Field::Order)));
    assert_eq!(selected, Some((2, "-4".to_owned())));
    assert_eq!(
        after(|h| h.item.call((0, Field::Grow, "3".to_owned()))).items()[0].text(Field::Grow),
        "3"
    );
}
