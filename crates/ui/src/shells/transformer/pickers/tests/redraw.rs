//! When a field is drawn anew.

use super::*;

use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Default)]
struct Kept(Rc<Cell<Option<Handlers>>>);

/// The row, mounted over `pickers`, and its handlers.
fn mounted(pickers: Pickers) -> (VirtualDom, Handlers) {
    let kept = Kept::default();
    let mut vdom = VirtualDom::new_with_props(
        |pickers: Pickers| {
            let transform = use_transform(echo(), "", None);
            let handlers = use_handlers(transform, pickers);
            use_context::<Kept>().0.set(Some(handlers));
            row(pickers, transform, handlers)
        },
        pickers,
    )
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    (vdom, kept.0.get().unwrap())
}

/// Whether the page is told to create elements after `call`, which a new key
/// makes it do: in the render the call asks for, or in the one an effect it
/// starts asks for.
fn drawn_anew(call: &dyn Fn(), vdom: &mut VirtualDom) -> bool {
    vdom.in_runtime(call);
    let mut edits = vdom.render_immediate_to_vec().edits;
    vdom.process_events();
    edits.extend(vdom.render_immediate_to_vec().edits);
    edits
        .iter()
        .any(|edit| matches!(edit, dioxus::core::Mutation::CreateTextNode { .. }))
}

/// Where the source does not show what the user left in a field, it is drawn
/// anew: a value that is no moment, a value the source makes into another. A
/// field that shows it is left, or it would lose focus on each key, and so is a
/// cleared one, which is a date or a time still being typed. Now draws both
/// anew.
#[test]
fn a_field_the_source_does_not_show_as_left_is_drawn_anew() {
    let (mut vdom, handlers) = mounted(ROW.pickers);
    let on_time = |value: &'static str| move || handlers.on_time.call(value.to_owned());
    let on_date = |value: &'static str| move || handlers.on_date.call(value.to_owned());
    assert!(
        !drawn_anew(&on_time(""), &mut vdom),
        "a cleared field over a blank source"
    );
    assert!(
        !drawn_anew(&on_time("Y"), &mut vdom),
        "a source that shows what was left"
    );
    assert!(
        !drawn_anew(&on_time(""), &mut vdom),
        "a cleared field over a source"
    );
    assert!(
        drawn_anew(&on_time("stop"), &mut vdom),
        "a value that is no moment"
    );
    assert!(
        drawn_anew(&on_date("x"), &mut vdom),
        "a value the source makes into another"
    );
    // Now over the source it gave before changes no text, and still draws both.
    drawn_anew(&|| handlers.on_now.call(()), &mut vdom);
    assert!(
        drawn_anew(&|| handlers.on_now.call(()), &mut vdom),
        "Now draws the fields anew"
    );
}

/// A field the user cleared is left to be finished, and is drawn anew once the
/// source is another, though the date or time it shows is the same as before.
#[test]
fn a_cleared_field_is_drawn_anew_when_the_source_changes_under_it() {
    let (mut vdom, handlers) = mounted(Pickers {
        date: Picker {
            write: same,
            ..ROW.pickers.date
        },
        ..ROW.pickers
    });
    let on_time = |value: &'static str| move || handlers.on_time.call(value.to_owned());
    let on_date = |value: &'static str| move || handlers.on_date.call(value.to_owned());
    assert!(!drawn_anew(&on_time("Y"), &mut vdom));
    assert!(!drawn_anew(&on_time(""), &mut vdom), "cleared, and left");
    assert!(
        !drawn_anew(&on_date("Y"), &mut vdom),
        "the source is as it was"
    );
    assert!(
        drawn_anew(&on_date("Z"), &mut vdom),
        "the source is another"
    );
    // Drawn anew once: the next edit in it does not take its focus again.
    assert!(
        !drawn_anew(&on_time(""), &mut vdom),
        "cleared again, and left"
    );
    assert!(!drawn_anew(&on_time("Z"), &mut vdom), "finished");
}
