//! `ExportSidePanel.dom.spec.tsx`.

use std::rc::Rc;

use dioxus::prelude::*;
use logic_diagram::operations::tables::NewTable;
use logic_diagram::{DiagramEditor, MemoryStorage};
use ui::primitives::toast::Toaster;

use super::dom::{Drawn, editor};
use crate::panels::export::{ExportPanel, generated};
use crate::panels::{Panel, Panels};
use crate::session::use_session_over;

fn provide() -> Panels {
    let open = use_signal(|| Some(Panel::ExportSql));
    use_context_provider(|| Panels(open))
}

#[component]
fn Shown(value: String, with_slots: bool) -> Element {
    rsx! {
        ExportPanel {
            title: "Export",
            test_id: "export-panel",
            format: "SQL",
            empty: "nothing yet",
            controls: with_slots.then(|| rsx! { "the controls" }),
            action: with_slots.then(|| rsx! { "action for {value}" }),
            value,
        }
    }
}

fn with_value() -> Element {
    let panels = provide();
    rsx! {
        Shown { value: "SELECT 1", with_slots: true }
        if panels.open().is_none() {
            "closed"
        }
    }
}

fn empty() -> Element {
    provide();
    rsx! {
        Shown { value: "", with_slots: false }
    }
}

fn derived() -> Element {
    provide();
    let session = use_session_over(|| editor(&Rc::new(MemoryStorage::default())));
    use_hook(|| {
        session.edit(|editor| {
            editor.add_table(NewTable {
                name: "orders".to_owned(),
                position: None,
            })
        })
    });
    let value = generated(session, DiagramEditor::to_mermaid);
    rsx! {
        Shown { value, with_slots: false }
    }
}

const ACTION_WRAPPER: &str = "grow";

#[test]
fn shows_the_derived_value_in_the_pre_block() {
    let page = Drawn::new(with_value).page;
    assert!(page.says("SELECT 1"));
    assert!(page.has("data-testid", "export-panel-output"));
}

#[test]
fn shows_the_empty_placeholder_when_derive_returns_empty_string() {
    assert!(Drawn::new(empty).page.says("nothing yet"));
}

#[test]
fn passes_the_editor_to_derive() {
    let page = Drawn::new(derived).page;
    assert!(page.texts.iter().any(|text| text.contains("ORDERS {")));
}

#[test]
fn renders_the_controls_slot_when_provided() {
    assert!(Drawn::new(with_value).page.says("the controls"));
}

#[test]
fn renders_the_action_slot_with_the_derived_value() {
    let page = Drawn::new(with_value).page;
    assert!(page.says("action for SELECT 1"));
    assert!(page.has("class", ACTION_WRAPPER));
}

#[test]
fn does_not_render_an_action_wrapper_when_action_is_omitted() {
    assert!(!Drawn::new(empty).page.has("class", ACTION_WRAPPER));
}

#[test]
fn fires_on_close_when_the_close_button_is_clicked() {
    let mut drawn = Drawn::new(with_value);
    // One of the two buttons is `Close`; the other copies.
    for button in drawn.page.listeners("click") {
        if !drawn.page.says("closed") {
            drawn.click(button);
        }
    }
    assert!(drawn.page.says("closed"));
}

/// `main`'s `useDownload`: an export the browser takes is one success toast
/// that names the file.
#[test]
fn a_saved_export_is_toasted_once_and_a_refused_one_is_not() {
    fn app() -> Element {
        rsx! {
            Toaster {}
        }
    }
    let mut drawn = Drawn::new(app);
    drawn.vdom.in_scope(ScopeId::APP, || {
        crate::files::report("shop-postgresql.sql", Ok(()));
        crate::files::report("shop.json", Err(platform::Error::Unsupported));
    });
    drawn.settle();
    let said: Vec<_> = (drawn.page.texts.iter())
        .filter(|text| text.contains("shop"))
        .collect();
    assert_eq!(said, ["Downloaded shop-postgresql.sql"]);
}
