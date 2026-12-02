//! What the pickers row draws, and what a pick or a press does to the source.

use super::super::choice::tests::{Drawn, drawn, of};
use super::super::kind::Compute;
use super::super::run::use_transform;
use super::*;

/// A source shown as it is, and written as the value with `!` after it.
fn shown(source: &str) -> String {
    source.to_uppercase()
}

fn bang(_: &str, value: &str) -> Option<String> {
    (value != "stop").then(|| format!("{value}!"))
}

fn nothing(_: &str, _: &str) -> Option<String> {
    None
}

fn same(_: &str, value: &str) -> Option<String> {
    (value != "stop").then(|| value.to_owned())
}

fn kept(source: &str, value: &str) -> Option<String> {
    (value != "stop").then(|| format!("{source}+{value}"))
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a SourceButton's source is a function of this type"
)]
fn now() -> Option<String> {
    Some("1700000000".to_owned())
}

fn no_now() -> Option<String> {
    None
}

const ROW: PickersRow = PickersRow {
    pickers: Pickers {
        date: Picker {
            label: "Date (local)",
            name: "unix-date",
            field_type: FieldType::Date,
            show: shown,
            write: bang,
        },
        time: Picker {
            label: "Time (local)",
            name: "unix-time",
            field_type: FieldType::Time,
            show: shown,
            write: same,
        },
        now: SourceButton {
            label: "Now",
            source: now,
        },
    },
    result_label: String::new(),
};

/// A `fields` Tool that echoes its source.
fn echo() -> Compute {
    Compute::Fields(|_| Ok(Vec::new()))
}

/// What drawing the row over `source` sets.
fn row_edits(source: &'static str) -> Drawn {
    drawn(
        VirtualDom::new_with_props(
            |source: &'static str| {
                let mut transform = use_transform(echo(), "", None);
                transform.input(source.to_owned());
                ROW.draw(transform)
            },
            source,
        )
        .rebuild_to_vec()
        .edits,
    )
}

/// Runs `body` with a `Transform` in a mounted component, and says what the
/// source was after it.
fn after(body: fn(Transform)) -> String {
    thread_local! {
        static SOURCE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    }
    let mut vdom = VirtualDom::new_with_props(
        |body: fn(Transform)| {
            let transform = use_transform(echo(), "", None);
            body(transform);
            SOURCE.with(|source| *source.borrow_mut() = transform.source());
            rsx! {}
        },
        body,
    );
    vdom.rebuild_in_place();
    SOURCE.with(|source| source.borrow().clone())
}

#[test]
fn the_row_names_the_output_as_the_tool_does() {
    let row = PickersRow {
        result_label: "Dates".to_owned(),
        ..ROW
    };
    assert_eq!(row.label(""), "Dates");
    assert_eq!(row.initial(), "");
}

/// What a render sets comes in the order the tree is built, which is from the
/// last element to the first, so the lists are read back to front.
fn in_row_order(mut drawn: Vec<&str>) -> Vec<&str> {
    drawn.reverse();
    drawn
}

#[test]
fn the_row_is_a_date_field_a_time_field_and_a_button_in_that_order() {
    let (attributes, texts) = row_edits("1700000000");
    assert_eq!(
        in_row_order(of(&attributes, "name")),
        ["unix-date", "unix-time"]
    );
    assert_eq!(in_row_order(of(&attributes, "type")), ["date", "time"]);
    let texts: Vec<_> = texts.iter().map(String::as_str).collect();
    assert_eq!(in_row_order(texts), ["Date (local)", "Time (local)", "Now"]);
}

#[test]
fn a_field_shows_what_its_picker_makes_of_the_source() {
    let (attributes, _) = row_edits("abc");
    assert_eq!(in_row_order(of(&attributes, "value")), ["ABC", "ABC"]);
}

#[test]
fn a_pick_writes_the_source_it_makes() {
    assert_eq!(after(|transform| pick(transform, bang, "x")), "x!");
}

/// A pick writes over the source as it is when it is made.
#[test]
fn a_pick_writes_over_the_source_as_it_is() {
    let source = after(|mut transform| {
        transform.replace("a".to_owned());
        pick(transform, kept, "b");
        pick(transform, kept, "c");
    });
    assert_eq!(source, "a+b+c");
}

#[test]
fn a_pick_that_makes_no_source_leaves_it() {
    let source = after(|mut transform| {
        transform.replace("a".to_owned());
        pick(transform, nothing, "b");
    });
    assert_eq!(source, "a");
}

/// A cleared field writes nothing, even where a write would.
#[test]
fn an_empty_pick_writes_nothing() {
    let source = after(|mut transform| {
        transform.replace("a".to_owned());
        pick(transform, bang, "");
    });
    assert_eq!(source, "a");
}

#[test]
fn the_button_sets_the_source_it_gives() {
    let button = ROW.pickers.now;
    assert_eq!(
        after(|transform| assert!(press(transform, ROW.pickers.now))),
        "1700000000"
    );
    assert_eq!(button.label, "Now");
}

#[test]
fn a_button_with_no_source_leaves_it() {
    let source = after(|mut transform| {
        transform.replace("a".to_owned());
        assert!(!press(
            transform,
            SourceButton {
                label: "Now",
                source: no_now,
            },
        ));
    });
    assert_eq!(source, "a");
}

/// A pick or a press runs the Tool at once, not after the pause a keystroke
/// waits for.
#[test]
fn a_pick_and_a_press_run_the_tool() {
    let mut vdom = VirtualDom::new(|| {
        let mut transform = use_transform(
            Compute::Fields(|source| {
                Ok(vec![crate::components::field_list::Field::new("S", source)])
            }),
            "",
            None,
        );
        pick(transform, bang, "x");
        assert_eq!(rows(&transform), ["x!"]);
        transform.replace(String::new());
        assert!(press(transform, ROW.pickers.now));
        assert_eq!(rows(&transform), ["1700000000"]);
        rsx! {}
    });
    vdom.rebuild_in_place();
}

fn rows(transform: &Transform) -> Vec<String> {
    transform.output().map_or_else(
        |_| Vec::new(),
        |rows| rows.iter().map(|row| row.value.clone()).collect(),
    )
}

/// What the row's handlers do, called as the fields and the button call them.
#[test]
fn the_rows_handlers_write_the_source() {
    let source = after(|transform| {
        let handlers = use_handlers(transform, ROW.pickers);
        handlers.on_date.call("a".to_owned());
        assert_eq!(transform.source(), "a!");
        // Each field writes what its own picker makes.
        handlers.on_time.call("b".to_owned());
        assert_eq!(transform.source(), "b");
        handlers.on_time.call("stop".to_owned());
        assert_eq!(transform.source(), "b");
        handlers.on_now.call(());
    });
    assert_eq!(source, "1700000000");
}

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
