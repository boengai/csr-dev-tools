use std::collections::HashMap;

use dioxus::core::{AttributeValue, Mutation};

use super::list::OptionRow;
use super::state::use_state;
use super::*;

fn options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("html", "HTML"),
        SelectOption::new("json", "JSON"),
    ]
}

/// The attributes and text a first render draws, by name, and what it
/// creates. Ones that never vary live in the template and are not listed.
struct Drawn {
    attributes: HashMap<&'static str, AttributeValue>,
    texts: Vec<String>,
}

fn draw(app: fn() -> Element) -> Drawn {
    let edits = VirtualDom::new(app).rebuild_to_vec().edits;
    let mut drawn = Drawn {
        attributes: HashMap::new(),
        texts: Vec::new(),
    };
    for edit in edits {
        match edit {
            Mutation::SetAttribute { name, value, .. } => {
                drawn.attributes.insert(name, value);
            }
            Mutation::CreateTextNode { value, .. } => drawn.texts.push(value),
            _ => {}
        }
    }
    drawn
}

fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.to_owned())
}

fn is_unset(drawn: &Drawn, name: &str) -> bool {
    matches!(
        drawn.attributes.get(name),
        None | Some(AttributeValue::None)
    )
}

#[test]
fn the_closed_trigger_is_a_collapsed_combobox_with_its_name_and_id() {
    fn app() -> Element {
        rsx! {
            Select {
                id: "format",
                aria_label: "Escape format",
                options: options(),
                value: Some("json".to_owned()),
                on_change: move |_| {},
            }
        }
    }
    let drawn = draw(app);
    assert_eq!(drawn.attributes.get("id"), Some(&text("format")));
    assert_eq!(
        drawn.attributes.get("aria-label"),
        Some(&text("Escape format"))
    );
    assert_eq!(drawn.attributes.get("aria-expanded"), Some(&text("false")));
    assert_eq!(drawn.attributes.get("data-state"), Some(&text("closed")));
    assert!(is_unset(&drawn, "aria-controls"), "no list to control");
    assert!(
        drawn.texts.contains(&"JSON".to_owned()),
        "shows the pick: {:?}",
        drawn.texts
    );
    assert!(is_unset(&drawn, "data-placeholder"));
    assert!(
        !drawn.texts.contains(&"HTML".to_owned()),
        "no option is drawn while closed: {:?}",
        drawn.texts
    );
}

#[test]
fn a_select_with_no_pick_shows_the_placeholder() {
    fn app() -> Element {
        rsx! {
            Select {
                placeholder: "Select format",
                options: options(),
                value: Some(String::new()),
                on_change: move |_| {},
            }
        }
    }
    let drawn = draw(app);
    assert!(drawn.texts.contains(&"Select format".to_owned()));
    assert_eq!(drawn.attributes.get("data-placeholder"), Some(&text("")));
}

#[test]
fn a_value_that_names_no_option_shows_the_placeholder() {
    fn app() -> Element {
        rsx! {
            Select {
                placeholder: "Select format",
                options: options(),
                value: Some("yaml".to_owned()),
                on_change: move |_| {},
            }
        }
    }
    assert!(draw(app).texts.contains(&"Select format".to_owned()));
}

#[test]
fn a_disabled_select_disables_its_trigger() {
    fn app() -> Element {
        rsx! {
            Select { options: options(), disabled: true, on_change: move |_| {} }
        }
    }
    assert_eq!(
        draw(app).attributes.get("disabled"),
        Some(&AttributeValue::Bool(true))
    );
}

#[test]
fn what_a_caller_leaves_out_is_not_set_on_the_trigger() {
    fn app() -> Element {
        rsx! {
            Select { options: options(), on_change: move |_| {} }
        }
    }
    let drawn = draw(app);
    assert!(is_unset(&drawn, "aria-label"));
    assert!(is_unset(&drawn, "aria-labelledby"));
    let id = drawn.attributes.get("id").cloned();
    assert!(
        matches!(&id, Some(AttributeValue::Text(id)) if id.starts_with("select-")),
        "an id of its own, for the list to point back to: {id:?}"
    );
}

/// A row among the context a select gives it: one option, picked or not.
#[component]
fn Row(option: SelectOption, picked: bool) -> Element {
    let options = use_signal(|| vec![option.clone()]);
    let value = use_signal(|| picked.then(|| option.value.clone()));
    let state = use_state(options.into(), value.into(), EventHandler::new(|_| {}));
    use_context_provider(|| state);
    rsx! {
        OptionRow { index: 0, option }
    }
}

#[test]
fn the_selected_option_says_so_and_shows_a_check() {
    fn app() -> Element {
        rsx! {
            Row { option: SelectOption::new("json", "JSON"), picked: true }
        }
    }
    let drawn = draw(app);
    assert_eq!(
        drawn.attributes.get("role"),
        None,
        "the role is in the template"
    );
    assert_eq!(drawn.attributes.get("aria-selected"), Some(&text("true")));
    assert_eq!(drawn.attributes.get("data-state"), Some(&text("checked")));
    assert!(is_unset(&drawn, "aria-disabled"));
}

#[test]
fn an_option_that_is_not_selected_or_disabled_is_marked_so() {
    fn app() -> Element {
        let mut option = SelectOption::new("json", "JSON");
        option.disabled = true;
        rsx! {
            Row { option, picked: false }
        }
    }
    let drawn = draw(app);
    assert_eq!(drawn.attributes.get("aria-selected"), Some(&text("false")));
    assert_eq!(drawn.attributes.get("data-state"), Some(&text("unchecked")));
    assert_eq!(drawn.attributes.get("aria-disabled"), Some(&text("true")));
}
