use std::collections::HashMap;

use dioxus::core::{AttributeValue, ElementId, Mutation};

use super::*;
use crate::test_support::text;

/// The content is written as dynamic text, which a render lists; static text
/// lives in the template and is not seen.
fn items() -> Vec<TabItem> {
    let cidr = "the cidr field";
    let ip = "the ip field";
    vec![
        TabItem::new("cidr", "CIDR Notation", rsx! { "{cidr}" }),
        TabItem::new("ip-mask", "IP + Mask", rsx! { "{ip}" }),
    ]
}

/// What a first render sets on each element that has an `id`, in order, and
/// the text it creates. Ones that never vary, such as a tab's `role`, live in
/// the template and are not listed.
struct Drawn {
    elements: Vec<HashMap<&'static str, AttributeValue>>,
    texts: Vec<String>,
}

impl Drawn {
    /// The element whose `id` ends with `suffix`.
    fn element(&self, suffix: &str) -> &HashMap<&'static str, AttributeValue> {
        self.elements
            .iter()
            .find(|attributes| match attributes.get("id") {
                Some(AttributeValue::Text(id)) => id.ends_with(suffix),
                _ => false,
            })
            .unwrap_or_else(|| panic!("nothing drawn with an id ending {suffix}"))
    }

    fn tab(&self, index: usize) -> &HashMap<&'static str, AttributeValue> {
        self.element(&format!("-tab-{index}"))
    }

    fn panel(&self, index: usize) -> &HashMap<&'static str, AttributeValue> {
        self.element(&format!("-panel-{index}"))
    }

    fn shows(&self, content: &str) -> bool {
        self.texts.iter().any(|drawn| drawn == content)
    }
}

fn draw(app: fn() -> Element) -> Drawn {
    let edits = VirtualDom::new(app).rebuild_to_vec().edits;
    let mut by_element: Vec<(ElementId, HashMap<&'static str, AttributeValue>)> = Vec::new();
    let mut texts = Vec::new();
    for edit in edits {
        match edit {
            Mutation::SetAttribute {
                name, value, id, ..
            } => match by_element.iter_mut().find(|(seen, _)| *seen == id) {
                Some((_, attributes)) => {
                    attributes.insert(name, value);
                }
                None => by_element.push((id, HashMap::from([(name, value)]))),
            },
            Mutation::CreateTextNode { value, .. } => texts.push(value),
            _ => {}
        }
    }
    Drawn {
        elements: by_element
            .into_iter()
            .map(|(_, attributes)| attributes)
            .collect(),
        texts,
    }
}

fn is_unset(attributes: &HashMap<&'static str, AttributeValue>, name: &str) -> bool {
    matches!(attributes.get(name), None | Some(AttributeValue::None))
}

#[test]
fn the_first_tab_is_selected_when_nothing_says_otherwise() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items() }
        }
    }
    let drawn = draw(app);
    assert_eq!(drawn.tab(0).get("aria-selected"), Some(&text("true")));
    assert_eq!(drawn.tab(1).get("aria-selected"), Some(&text("false")));
}

#[test]
fn only_the_selected_tab_is_in_the_tab_order() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items() }
        }
    }
    let drawn = draw(app);
    assert_eq!(drawn.tab(0).get("tabindex"), Some(&text("0")));
    assert_eq!(drawn.tab(1).get("tabindex"), Some(&text("-1")));
}

#[test]
fn each_tab_names_its_panel_and_each_panel_its_tab() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items() }
        }
    }
    let drawn = draw(app);
    for index in 0..2 {
        let panel_id = drawn.panel(index).get("id").cloned();
        let tab_id = drawn.tab(index).get("id").cloned();
        assert_eq!(drawn.tab(index).get("aria-controls"), panel_id.as_ref());
        assert_eq!(drawn.panel(index).get("aria-labelledby"), tab_id.as_ref());
    }
    assert_ne!(drawn.tab(0).get("id"), drawn.tab(1).get("id"));
}

#[test]
fn only_the_selected_panel_shows() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items() }
        }
    }
    let drawn = draw(app);
    assert!(
        is_unset(drawn.panel(0), "hidden")
            || drawn.panel(0).get("hidden") == Some(&AttributeValue::Bool(false))
    );
    assert_eq!(
        drawn.panel(1).get("hidden"),
        Some(&AttributeValue::Bool(true))
    );
}

#[test]
fn only_the_selected_panel_holds_its_content() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items() }
        }
    }
    let drawn = draw(app);
    assert!(drawn.shows("the cidr field"));
    assert!(!drawn.shows("the ip field"));
}

#[test]
fn a_value_from_the_owner_selects_its_tab() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items(), value: Some("ip-mask".to_owned()) }
        }
    }
    let drawn = draw(app);
    assert_eq!(drawn.tab(1).get("aria-selected"), Some(&text("true")));
    assert_eq!(drawn.tab(0).get("tabindex"), Some(&text("-1")));
    assert_eq!(drawn.tab(1).get("tabindex"), Some(&text("0")));
    assert!(drawn.shows("the ip field"));
    assert!(!drawn.shows("the cidr field"));
}

#[test]
fn the_owner_value_wins_over_the_default() {
    fn app() -> Element {
        rsx! {
            Tabs {
                items: items(),
                value: Some("cidr".to_owned()),
                default_value: Some("ip-mask".to_owned()),
            }
        }
    }
    assert_eq!(draw(app).tab(0).get("aria-selected"), Some(&text("true")));
}

#[test]
fn the_default_value_selects_a_tab_when_the_owner_gives_none() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items(), default_value: Some("ip-mask".to_owned()) }
        }
    }
    let drawn = draw(app);
    assert_eq!(drawn.tab(1).get("aria-selected"), Some(&text("true")));
    assert!(drawn.shows("the ip field"));
}

#[test]
fn a_value_that_names_no_tab_selects_none_and_leaves_the_first_in_the_tab_order() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items(), value: Some("missing".to_owned()) }
        }
    }
    let drawn = draw(app);
    assert_eq!(drawn.tab(0).get("aria-selected"), Some(&text("false")));
    assert_eq!(drawn.tab(1).get("aria-selected"), Some(&text("false")));
    assert_eq!(drawn.tab(0).get("tabindex"), Some(&text("0")));
    assert!(!drawn.shows("the cidr field") && !drawn.shows("the ip field"));
}

#[test]
fn a_disabled_tab_is_disabled_and_a_disabled_selection_hands_the_tab_stop_on() {
    fn app() -> Element {
        let tabs = items();
        let first = tabs[0].clone().disabled(true);
        rsx! {
            Tabs { items: vec![first, tabs[1].clone()] }
        }
    }
    let drawn = draw(app);
    assert_eq!(
        drawn.tab(0).get("disabled"),
        Some(&AttributeValue::Bool(true))
    );
    assert!(
        is_unset(drawn.tab(1), "disabled")
            || drawn.tab(1).get("disabled") == Some(&AttributeValue::Bool(false))
    );
    assert_eq!(drawn.tab(0).get("tabindex"), Some(&text("-1")));
    assert_eq!(drawn.tab(1).get("tabindex"), Some(&text("0")));
}

#[test]
fn a_name_is_set_only_when_given() {
    fn named() -> Element {
        rsx! {
            Tabs { items: items(), aria_label: "Input mode" }
        }
    }
    fn unnamed() -> Element {
        rsx! {
            Tabs { items: items() }
        }
    }
    let has_label = |drawn: &Drawn| {
        drawn
            .elements
            .iter()
            .any(|attributes| attributes.get("aria-label") == Some(&text("Input mode")))
    };
    assert!(has_label(&draw(named)));
    assert!(!has_label(&draw(unnamed)));
}

#[test]
fn two_tabs_on_one_page_do_not_share_ids() {
    fn app() -> Element {
        rsx! {
            Tabs { items: items() }
            Tabs { items: items() }
        }
    }
    let drawn = draw(app);
    let mut ids: Vec<_> = drawn
        .elements
        .iter()
        .filter_map(|attributes| match attributes.get("id") {
            Some(AttributeValue::Text(id)) => Some(id.clone()),
            _ => None,
        })
        .collect();
    let total = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(total, 8);
    assert_eq!(ids.len(), 8);
}
