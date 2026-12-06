//! `main`'s `transpile` and what the page says when it fails.

use bridges::BridgeError;

use crate::emit::{Emitted, emitted};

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
