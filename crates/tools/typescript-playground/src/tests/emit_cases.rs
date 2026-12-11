//! `main`'s `transpile` and what the page says when it fails.

use bridges::BridgeError;

use crate::emit::{Emitted, copyable, emitted, not_loaded};

#[test]
fn an_emit_that_ends_is_the_javascript_and_no_fault() {
    assert_eq!(
        emitted(Ok("\"use strict\";\n".to_owned())),
        Emitted {
            output: "\"use strict\";\n".to_owned(),
            fault: None,
        }
    );
}

/// An empty emit is no failure: `main`'s `outputFiles[0]?.text ?? ''`.
#[test]
fn an_empty_emit_is_an_empty_output_and_no_fault() {
    assert_eq!(
        emitted(Ok(String::new())),
        Emitted {
            output: String::new(),
            fault: None,
        }
    );
}

/// The worker that cannot emit does not check either, so the page says why
/// instead of `No errors`.
#[test]
fn an_emit_that_failed_is_an_empty_output_and_the_reason() {
    let failed = emitted(Err(BridgeError::Engine(
        "The playground is closed".to_owned(),
    )));
    assert_eq!(
        failed,
        Emitted {
            output: String::new(),
            fault: Some("The playground is closed".to_owned()),
        }
    );
}

/// #863 item 2, as `main` fixed it in #1023: the pane keeps the last output
/// while a new one is asked for, and Copy takes it only when it is the output
/// of the document in the editor now.
mod copying {
    use super::*;

    #[test]
    fn the_output_of_the_document_in_the_editor_is_copied() {
        assert_eq!(copyable("const x = 1;", 3, 3), "const x = 1;");
    }

    /// An edit has been made and its output has not landed, whether its ask
    /// has started or not: the output on screen is the last one.
    #[test]
    fn the_output_of_an_earlier_document_is_not_copied() {
        assert_eq!(copyable("const x = 1;", 4, 3), "");
        assert_eq!(copyable("const x = 1;", 1, 0), "");
    }

    /// An ask that ends after a later edit says nothing of that edit.
    #[test]
    fn an_ask_that_ends_after_a_later_edit_is_not_the_latest() {
        // Asked at edit 2; the visitor typed again (edit 3) before it ended.
        assert_eq!(copyable("old", 3, 2), "");
        // The ask for edit 3 ends.
        assert_eq!(copyable("new", 3, 3), "new");
    }

    #[test]
    fn nothing_is_copied_when_there_is_no_output() {
        assert_eq!(copyable("", 3, 3), "");
    }
}

/// #863 item 3: an editor that cannot be made is one alert that says so, with
/// the bridge's reason after it.
#[test]
fn editors_that_were_not_made_say_so_and_why() {
    let said = not_loaded(&BridgeError::Load("Failed to fetch".to_owned()));
    assert!(said.starts_with("The code editor could not be loaded."));
    assert!(said.ends_with("(Failed to fetch)"));
}
