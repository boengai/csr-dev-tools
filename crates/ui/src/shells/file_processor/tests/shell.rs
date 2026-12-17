//! The shell as a person first meets it.

use super::super::FileProcessorShell;
use super::super::ShellProps;
use super::*;
use crate::frame::presentation::ToolPresentation;

fn app() -> Element {
    let register_reset = use_callback(|_: Option<EventHandler<()>>| {});
    use_context_provider(|| ToolPresentation::Page { register_reset });
    rsx! {
        FileProcessorShell { tool: tool() }
    }
}

/// `main`'s contract: the upload area fills the work area, with nothing to
/// process yet and nothing in the status slot.
#[test]
fn it_opens_on_the_upload_area_with_no_input_pane_and_no_alert() {
    let slots = page(|()| app(), ()).attribute("data-slot");
    assert!(slots.contains(&"upload-area".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-input".to_owned()), "{slots:?}");
    assert!(!slots.contains(&"tool-output".to_owned()), "{slots:?}");
    assert_eq!(RUNS.with(Cell::get), 0, "opening ran the Tool");
}

#[test]
fn props_of_two_tools_differ() {
    let mut other = tool();
    assert!(tool() == other.clone());
    other.placeholder = "Something else";
    assert!(tool() != other);
    other = tool();
    other.process = |_| Ok(Vec::new());
    assert!(ShellProps { tool: tool() } != ShellProps { tool: other });
}
