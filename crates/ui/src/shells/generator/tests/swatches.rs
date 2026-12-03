//! The `swatches` output: a Copy all in the label and a button for each
//! swatch, filled with its colour as a style property, and the typed `live`
//! run that draws it.

use dioxus::core::{AttributeValue, Mutation};

use super::super::props::{LiveTypedSwatchesProps, Swatch, Swatches, SwatchesOutput};
use super::super::swatches::swatches_output;
use super::super::typed::TypedSwatchesShell;
use super::*;
use crate::components::code_field::tests::settle;
use crate::frame::presentation::ToolPresentation;
use crate::test_support::click::{click, click_listeners, with_clicks};

const OUTPUT: SwatchesOutput = SwatchesOutput {
    label: "Palette",
    copy_all_label: "palette as CSS",
    item_label: "color",
    placeholder: "Pick a colour",
};

fn swatch(color: &str, value: &str) -> Swatch {
    Swatch {
        color: color.to_owned(),
        value: value.to_owned(),
        details: vec![value.to_owned(), "rgb(255, 0, 0)".to_owned()],
    }
}

/// `count` red swatches, as a palette that repeats a colour makes.
fn reds(count: usize) -> Swatches {
    Swatches {
        copy_all: "--palette-1: #ff0000;".to_owned(),
        swatches: (0..count).map(|_| swatch("#ff0000", "#ff0000")).collect(),
    }
}

fn texts(edits: &[Mutation]) -> Vec<String> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => {
                Some(value.clone())
            }
            _ => None,
        })
        .collect()
}

/// The text attributes named `name`, with the namespace each was set in.
fn attribute(edits: &[Mutation], name: &str) -> Vec<(Option<&'static str>, String)> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::SetAttribute {
                name: set,
                ns,
                value: AttributeValue::Text(text),
                ..
            } if *set == name => Some((*ns, text.clone())),
            _ => None,
        })
        .collect()
}

fn drawn(made: Swatches) -> Vec<Mutation> {
    VirtualDom::new_with_props(|made: Swatches| swatches_output(&OUTPUT, &made), made)
        .rebuild_to_vec()
        .edits
}

fn names(edits: &[Mutation]) -> Vec<String> {
    attribute(edits, "aria-label")
        .into_iter()
        .map(|(_, name)| name)
        .collect()
}

/// The label's Copy is named for the Tool's words, each swatch's for its value,
/// and the region is marked while there are swatches, as the contract suite
/// reads. Each swatch says its details, and a palette that repeats a colour
/// draws every one.
#[test]
fn the_label_and_each_swatch_have_a_copy_named_for_what_it_takes() {
    let edits = drawn(Swatches {
        copy_all: "--palette-1: #ff0000;".to_owned(),
        swatches: vec![swatch("#ff0000", "#ff0000"), swatch("#ff0000", "#ff0000")],
    });
    let mut named = names(&edits);
    named.sort();
    assert_eq!(
        named,
        [
            "Copy color #ff0000 to clipboard",
            "Copy color #ff0000 to clipboard",
            "Copy palette as CSS to clipboard",
        ]
    );
    assert_eq!(attribute(&edits, "data-has-value"), [(None, String::new())]);
    let shown = texts(&edits);
    assert_eq!(shown.iter().filter(|text| *text == "#ff0000").count(), 2);
    assert_eq!(
        shown
            .iter()
            .filter(|text| *text == "rgb(255, 0, 0)")
            .count(),
        2
    );
}

/// A colour is set on the element as a style property. A value that is not a
/// colour stays one value of that property: it cannot become another
/// declaration, which a `style` string would let it (ADR-0034 §11).
#[test]
fn a_colour_is_a_style_property_and_never_a_style_string() {
    let hostile = "red; position: fixed; inset: 0";
    let edits = drawn(Swatches {
        copy_all: String::new(),
        swatches: vec![swatch(hostile, "#ff0000")],
    });
    assert_eq!(
        attribute(&edits, "background-color"),
        [(Some("style"), hostile.to_owned())]
    );
    assert_eq!(attribute(&edits, "style"), []);
}

/// With no swatches the region has the placeholder, is not marked, and draws
/// no swatch. Its label's Copy is there, and disabled.
#[test]
fn with_no_swatches_there_is_the_placeholder_and_a_disabled_copy_all() {
    let edits = drawn(Swatches::default());
    assert_eq!(names(&edits), ["Copy palette as CSS to clipboard"]);
    assert_eq!(attribute(&edits, "data-has-value"), []);
    let disabled = edits.iter().any(|edit| {
        matches!(
            edit,
            Mutation::SetAttribute {
                name: "disabled",
                value: AttributeValue::Bool(true),
                ..
            }
        )
    });
    assert!(disabled, "Copy all took an empty palette");
    let mut shown = texts(&edits);
    shown.sort();
    assert_eq!(shown, ["Palette", "Pick a colour"]);
}

fn bag(options: &Bag) -> Result<Swatches, String> {
    RUNS.with(|runs| runs.set(runs.get() + 1));
    if options.times == 0 {
        return Err("Say it at least once".to_owned());
    }
    Ok(reds(options.times as usize))
}

fn draw_typed(_: &Bag, set: Callback<Edit<Bag>>, type_in: Callback<Edit<Bag>>) -> Element {
    rsx! {
        button { onclick: move |_| set.call(Box::new(|bag: &mut Bag| bag.shout = true)),
            "Set"
        }
        button { onclick: move |_| type_in.call(Box::new(|bag: &mut Bag| bag.times = 3)),
            "Type"
        }
    }
}

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    let tool: LiveTypedSwatchesProps<Bag> = LiveTypedSwatchesProps {
        title: "Say".to_owned(),
        description: None,
        trigger_label: "Say",
        storage_key: StorageKey::PASSWORD_GENERATOR,
        options: draw_typed,
        generate: bag,
        output: OUTPUT,
    };
    rsx! {
        TypedSwatchesShell::<Bag> { tool, open: open_test as Open }
    }
}

/// Opening runs the Tool once and draws its swatches; the two setters each
/// save and run, and a typed change settles at once on the host, which has no
/// timers. There is no Generate button.
#[test]
fn the_typed_shell_draws_the_swatches_and_both_setters_save_and_run() {
    let store = saved("{}");
    let mut dom = VirtualDom::new(app);
    let listeners = click_listeners(&mut dom);
    assert_eq!(listeners.len(), 3, "the two buttons, and the Copy all");
    let opened = settle(&mut dom);
    assert_eq!(RUNS.with(Cell::get), 1, "opening runs the Tool once");
    assert_eq!(
        names(&opened)
            .iter()
            .filter(|name| name.starts_with("Copy color"))
            .count(),
        2,
        "the two swatches the options give"
    );
    let (instant, typed) = (listeners[1], listeners[2]);
    with_clicks(|| click(&mut dom, instant));
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":2}"#);
    let typed = with_clicks(|| click(&mut dom, typed));
    assert_eq!(store.snapshot()[KEY], r#"{"shout":true,"times":3}"#);
    assert_eq!(RUNS.with(Cell::get), 3);
    // The palette on the page is the new one: the third swatch is added.
    let added = names(&typed)
        .iter()
        .filter(|name| name.starts_with("Copy color"))
        .count();
    assert_eq!(added, 1, "the page kept the old palette");
}

/// A Tool that refuses its options draws the reason in the status slot and no
/// swatch beside it.
#[test]
fn a_rejection_is_in_the_status_slot_and_there_are_no_swatches() {
    saved(r#"{"times":0}"#);
    let mut dom = VirtualDom::new(app);
    click_listeners(&mut dom);
    let edits = settle(&mut dom);
    assert!(texts(&edits).contains(&"Say it at least once".to_owned()));
    assert!(
        !names(&edits)
            .iter()
            .any(|name| name.starts_with("Copy color"))
    );
}
