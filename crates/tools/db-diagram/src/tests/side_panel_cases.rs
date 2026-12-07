//! `DiagramSidePanel.dom.spec.tsx`.

use dioxus::prelude::*;

use super::dom::Drawn;
use crate::panels::{Panel, Panels, SidePanel};

fn provide() -> Panels {
    let open = use_signal(|| Some(Panel::Dbml));
    use_context_provider(|| Panels(open))
}

fn plain() -> Element {
    provide();
    rsx! {
        SidePanel {
            title: "Test Panel",
            test_id: "test-panel",
            footer: rsx! { "the footer" },
            "the body"
        }
    }
}

fn wide_with_controls() -> Element {
    let panels = provide();
    rsx! {
        SidePanel {
            title: "Test Panel",
            test_id: "wide-panel",
            wide: true,
            controls: rsx! { "the controls" },
            footer: rsx! { "the footer" },
            "the body"
        }
        if panels.open().is_none() {
            "closed"
        }
    }
}

const CONTROLS_ROW: &str = "flex items-center gap-2 border-b border-gray-800 px-3 py-2";

#[test]
fn renders_the_title() {
    assert!(Drawn::new(plain).page.says("Test Panel"));
}

#[test]
fn renders_the_children_body_slot() {
    assert!(Drawn::new(plain).page.says("the body"));
}

#[test]
fn renders_the_footer_slot() {
    assert!(Drawn::new(plain).page.says("the footer"));
}

#[test]
fn renders_the_controls_slot_when_provided() {
    let drawn = Drawn::new(wide_with_controls);
    assert!(drawn.page.says("the controls"));
    assert!(drawn.page.has("class", CONTROLS_ROW));
}

#[test]
fn does_not_render_the_controls_row_when_controls_prop_is_omitted() {
    assert!(!Drawn::new(plain).page.has("class", CONTROLS_ROW));
}

#[test]
fn fires_on_close_when_the_close_button_is_clicked() {
    let mut drawn = Drawn::new(wide_with_controls);
    assert!(!drawn.page.says("closed"));
    let close = drawn.page.listeners("click");
    assert_eq!(close.len(), 1);
    drawn.click(close[0]);
    assert!(drawn.page.says("closed"));
}

#[test]
fn applies_w_80_for_default_size() {
    let page = Drawn::new(plain).page;
    assert!(page.has_class("w-80") && !page.has_class("w-96"));
}

#[test]
fn applies_w_96_for_size_wide() {
    let page = Drawn::new(wide_with_controls).page;
    assert!(page.has_class("w-96") && !page.has_class("w-80"));
}

#[test]
fn forwards_test_id_to_the_outer_container() {
    assert!(Drawn::new(plain).page.has("data-testid", "test-panel"));
}
