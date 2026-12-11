//! The `jsonpath-plus` bridge (`js/src/jsonpath.ts`): the evaluator behind
//! React's `JSONPath` Evaluator, with today's syntax (ADR-0033 §1, §2).

#[cfg(target_arch = "wasm32")]
mod browser;

use crate::BridgeError;

/// One match of a path in a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    /// Where the value is, as `$['store']['book'][0]`.
    pub path: String,
    /// The value as JSON, indented by two. None for a value with no JSON, which
    /// only a filter that writes into its copy of the document leaves there.
    pub value_json: Option<String>,
}

/// Loads the bridge at `url` and evaluates `path` against the document in
/// `json_text`. Both are trimmed as JavaScript trims. A blank path matches
/// nothing, once the document has parsed.
///
/// The bridge keeps the document it parsed last, for as long as the page, and
/// parses again when the text differs. A filter or script runs on a copy of it,
/// so a write it makes is gone with the call and a later call with the same text
/// sees the document as pasted (#913).
///
/// A filter runs in `jsonpath-plus`'s safe evaluator, on the main thread.
///
/// # Errors
///
/// [`BridgeError::Load`] if the bridge did not load, and
/// [`BridgeError::Engine`], with the message React shows, if the document is
/// blank or not JSON, or if the evaluation threw. A document whose root is
/// `0`, `false`, `""` or `null` is one like another: `$` and `$..` match the
/// root, and a path under it matches nothing.
#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(
        clippy::unused_async,
        reason = "the host has no browser to wait on, and the signature is the same on both targets"
    )
)]
pub async fn evaluate(url: &str, json_text: &str, path: &str) -> Result<Vec<Match>, BridgeError> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::evaluate(url, json_text, path).await
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (url, json_text, path);
        Err(BridgeError::Load(
            "no browser to load a bridge in".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    #[test]
    fn without_a_browser_the_bridge_does_not_load() {
        let call = pin!(evaluate("/bridge.js", "{}", "$"));
        // The host never waits on a browser, so one poll finishes the call.
        let polled = call.poll(&mut Context::from_waker(Waker::noop()));
        assert!(
            matches!(polled, Poll::Ready(Err(BridgeError::Load(_)))),
            "{polled:?}"
        );
    }
}
