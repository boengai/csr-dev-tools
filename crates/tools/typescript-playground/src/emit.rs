//! What the page does with the answer to an emit.

use bridges::BridgeError;

/// The output the JavaScript pane shows, and the fault the status slot says,
/// after an emit.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Emitted {
    pub(crate) output: String,
    pub(crate) fault: Option<String>,
}

/// An emit that ended is the JavaScript, and no fault. One that failed leaves
/// the pane empty, as `main`'s does, and says why: the TypeScript worker that
/// could not emit is the one that checks the document, so the page may not say
/// `No errors` for a document nobody checked. The next emit that ends clears it.
pub(crate) fn emitted(answer: Result<String, BridgeError>) -> Emitted {
    match answer {
        Ok(output) => Emitted {
            output,
            fault: None,
        },
        Err(error) => Emitted {
            output: String::new(),
            fault: Some(error.to_string()),
        },
    }
}

/// What Copy takes: the output, once it is the output of the document that is
/// in the editor now. `edits` counts the changes of the document, and
/// `shown_for` is the count the output was asked for at. From the keystroke
/// until the new output lands the pane keeps the last one, which is no longer
/// the document's, so Copy has nothing.
pub(crate) fn copyable(output: &str, edits: u32, shown_for: u32) -> &str {
    if edits == shown_for { output } else { "" }
}

/// What the status slot says when the editors could not be made, as `main`
/// does since #1023, with the reason the bridge gives.
pub(crate) fn not_loaded(error: &BridgeError) -> String {
    format!(
        "The code editor could not be loaded. Check your connection and reload the page. ({error})"
    )
}
