//! When a field is drawn anew.

use super::*;

/// Where the source does not show what the user left in a field, it is drawn
/// anew: a value that is no moment, a value the source makes into another. A
/// field that shows it is left, or it would lose focus on each key, and so is a
/// cleared one, which is a date or a time still being typed. Now draws both
/// anew.
#[test]
fn a_field_the_source_does_not_show_as_left_is_drawn_anew() {
    use std::cell::Cell;
    use std::rc::Rc;

    #[derive(Clone, Default)]
    struct Kept(Rc<Cell<Option<Handlers>>>);

    let kept = Kept::default();
    let mut vdom = VirtualDom::new(|| {
        let transform = use_transform(echo(), "", None);
        let handlers = use_handlers(transform, ROW.pickers);
        use_context::<Kept>().0.set(Some(handlers));
        row(ROW.pickers, transform, handlers)
    })
    .with_root_context(kept.clone());
    vdom.rebuild_in_place();
    let handlers = kept.0.get().unwrap();
    // Whether the page is told to create elements, which a new key makes it do.
    let drawn_anew = |call: &dyn Fn(), vdom: &mut VirtualDom| {
        vdom.in_runtime(call);
        let edits = vdom.render_immediate_to_vec().edits;
        edits
            .iter()
            .any(|edit| matches!(edit, dioxus::core::Mutation::CreateTextNode { .. }))
    };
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
