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
