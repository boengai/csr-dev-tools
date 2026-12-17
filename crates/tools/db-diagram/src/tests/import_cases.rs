//! `ImportSidePanel.dom.spec.tsx`.

use std::cell::RefCell;

use dioxus::prelude::*;
use logic_diagram::DbmlError;

use super::dom::Drawn;
use crate::panels::import::{Errors, ImportPanel, submitted};
use crate::panels::{Panel, Panels};

thread_local! {
    static ASKED: RefCell<Vec<(String, bool)>> = const { RefCell::new(Vec::new()) };
}

fn bad() -> Vec<DbmlError> {
    vec![DbmlError {
        line: 3,
        message: "bad syntax".to_owned(),
    }]
}

fn recording(asked: (String, bool)) -> Vec<DbmlError> {
    ASKED.with_borrow_mut(|all| all.push(asked));
    bad()
}

fn panel() -> Element {
    let open = use_signal(|| Some(Panel::ImportSql));
    let panels = use_context_provider(|| Panels(open));
    let import = use_callback(recording);
    rsx! {
        ImportPanel {
            title: "Import Test",
            test_id: "import-test",
            placeholder: "paste",
            controls: rsx! { "the controls" },
            import,
        }
        if panels.open().is_none() {
            "closed"
        }
    }
}

/// Calls the import as a press of the button would with `text` pasted.
fn pressed(text: &'static str, merge: bool) -> Option<Vec<DbmlError>> {
    let drawn = Drawn::new(VNode::empty);
    drawn.vdom.in_scope(ScopeId::ROOT, || {
        submitted(text, merge, Callback::new(recording))
    })
}

#[test]
fn renders_the_title() {
    assert!(Drawn::new(panel).page.says("Import Test"));
}

#[test]
fn disables_the_import_button_when_text_is_empty() {
    let page = Drawn::new(panel).page;
    let button = page.with("data-testid", "import-test-submit");
    assert_eq!(page.attribute(button[0], "disabled"), Some("true"));
}

#[test]
fn does_not_call_on_import_when_text_is_empty_and_import_is_clicked() {
    ASKED.take();
    let mut drawn = Drawn::new(panel);
    let button = drawn.page.with("data-testid", "import-test-submit")[0];
    drawn.click(button);
    assert_eq!(ASKED.take(), []);
    assert_eq!(pressed("  \n ", true), None);
}

#[test]
fn calls_on_import_with_text_and_merge_flag_when_import_is_clicked() {
    ASKED.take();
    assert_eq!(pressed("CREATE TABLE a", true), Some(bad()));
    assert_eq!(ASKED.take(), [("CREATE TABLE a".to_owned(), true)]);
}

#[test]
fn renders_errors_returned_by_on_import() {
    fn errors() -> Element {
        rsx! {
            Errors { test_id: "import-test", errors: bad() }
        }
    }
    let page = Drawn::new(errors).page;
    assert!(page.says("bad syntax"));
    assert!(page.has("data-testid", "import-test-errors"));
}

#[test]
fn renders_the_controls_slot_when_provided() {
    assert!(Drawn::new(panel).page.says("the controls"));
}

#[test]
fn fires_on_close_when_the_close_button_is_clicked() {
    let mut drawn = Drawn::new(panel);
    for button in drawn.page.listeners("click") {
        if !drawn.page.says("closed") {
            drawn.click(button);
        }
    }
    assert!(drawn.page.says("closed"));
}
