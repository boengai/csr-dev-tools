//! The Mermaid bridge (`js/src/mermaid.ts`): what React's `mermaid-renderer.ts`
//! does around `mermaid.render`, from a diagram's text to its SVG (ADR-0033 §2).
//!
//! The config is React's and is fixed in the bridge, with `securityLevel:
//! 'strict'`, no HTML labels and no click callbacks. A diagram's own
//! `%%{…}%%` directives are removed, and its frontmatter is honoured as in
//! React, apart from the keys mermaid keeps secure. The bridge runs on the
//! main thread, because mermaid measures text in the document.
//!
//! It is the largest bridge by far, so nothing loads it until [`render`] runs
//! on a diagram. A diagram of spaces, tabs and line breaks does not load it
//! either; any other blank text, such as no-break spaces, is the bridge's to
//! judge, so it loads first.

#[cfg(target_arch = "wasm32")]
mod browser;

use crate::BridgeError;

/// What mermaid says for a diagram with no text. The bridge throws the same
/// words, for a diagram that holds nothing but directives.
const EMPTY: &str = "Empty diagram input";

/// A drawn diagram.
///
/// `svg` is mermaid's output, already through mermaid's own sanitiser, with
/// the labels it drew as HTML redrawn as SVG text. It is not a
/// [`SanitizedMarkup`](crate::SanitizedMarkup): React runs `DOMPurify` over it
/// once more, with the `svg` and `svgFilters` profiles, before it shows,
/// copies or downloads it, and the caller does the same through
/// [`dompurify`](crate::dompurify).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    /// Mermaid's name for what it drew, as `flowchart-v2` or `sequence`.
    pub diagram_type: String,
    /// How many `$$…$$` math labels the SVG leaves out, which React tells the
    /// user about. The SVG carries the count in a `data-hidden-math-labels`
    /// attribute, as React's does.
    pub hidden_math_labels: u32,
    /// The SVG, as a string.
    pub svg: String,
}

/// Loads the bridge at `url` and draws the diagram in `source`.
///
/// Nothing a render makes stays in the page, whether it succeeded or not. Two
/// calls at once are drawn one after the other, and each gets its own id.
/// Mermaid's size limits are the ones React has: 500 edges, over which mermaid
/// throws (`Edge limit exceeded`), and 50,000 characters, counted after the
/// directives are removed, over which it throws nothing and draws a one-box
/// flowchart that says the text size was exceeded. That is a successful
/// [`Rendered`], as in React; a caller that wants a limit of its own checks the
/// length first.
///
/// # Errors
///
/// [`BridgeError::Load`] if the bridge did not load, so the next call tries
/// again. [`BridgeError::Engine`], with mermaid's own message, as React shows
/// it, if the text is not a diagram it can draw or has too many edges, and
/// `Empty diagram input` if it is blank, or holds only directives.
#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(
        clippy::unused_async,
        reason = "the host has no browser to wait on, and the signature is the same on both targets"
    )
)]
pub async fn render(url: &str, source: &str) -> Result<Rendered, BridgeError> {
    if source
        .chars()
        .all(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))
    {
        return Err(BridgeError::Engine(EMPTY.to_owned()));
    }
    #[cfg(target_arch = "wasm32")]
    {
        browser::render(url, source).await
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = url;
        Err(BridgeError::Load(
            "no browser to load a bridge in".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::now;

    /// A blank diagram is refused before the bridge is asked for: the host
    /// cannot load one, so an `Engine` error here asked for none.
    #[test]
    fn a_blank_diagram_is_refused_without_a_load() {
        for blank in ["", " ", "\n\t \r\n"] {
            assert_eq!(
                now(render("/bridge.js", blank)).map(Result::err),
                Some(Some(BridgeError::Engine(EMPTY.to_owned()))),
                "{blank:?}"
            );
        }
    }

    /// Text that is not plainly blank goes to the bridge, which judges it:
    /// JavaScript trims what Rust's `trim` leaves, and the reverse.
    #[test]
    fn any_other_text_asks_for_the_bridge() {
        for text in [
            "flowchart TD\n  A --> B",
            "%%{init: {}}%%",
            "\u{a0}",
            "\u{85}",
        ] {
            assert_eq!(
                now(render("/bridge.js", text)).map(Result::err),
                Some(Some(BridgeError::Load(
                    "no browser to load a bridge in".to_owned()
                ))),
                "{text:?}"
            );
        }
    }
}
