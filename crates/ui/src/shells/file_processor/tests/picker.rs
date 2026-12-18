//! The picker button tells its owner as it opens the file picker.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::shells::file_processor::Picker;
use crate::test_support::click::{click, click_listeners, with_clicks};

/// How many times a press of the button, in a picker that has `on_open`, told
/// its owner.
fn opened_by_a_press(with_on_open: bool) -> u32 {
    let opened = Rc::new(Cell::new(0));
    let mut dom = VirtualDom::new(move || {
        let opened = use_context::<Rc<Cell<u32>>>();
        let on_open = use_context::<Rc<Cell<bool>>>()
            .get()
            .then(|| Callback::new(move |()| opened.set(opened.get() + 1)));
        rsx! {
            Picker {
                label: "Select PDF files",
                name: "source",
                accept: "application/pdf",
                on_open,
                on_files: move |_| {},
            }
        }
    })
    .with_root_context(Rc::clone(&opened))
    .with_root_context(Rc::new(Cell::new(with_on_open)));
    with_clicks(|| {
        let [button] = click_listeners(&mut dom)[..] else {
            panic!("one button");
        };
        click(&mut dom, button);
    });
    opened.get()
}

#[test]
fn a_press_tells_the_owner_that_the_picker_is_opening() {
    assert_eq!(opened_by_a_press(true), 1);
}

#[test]
fn a_picker_with_no_owner_to_tell_still_takes_the_press() {
    assert_eq!(opened_by_a_press(false), 0);
}
