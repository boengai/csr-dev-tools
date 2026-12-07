//! The `DOMPurify` bridge (`js/src/dompurify.ts`): the sanitiser of the
//! markup pane, of SVG Viewer and of Mermaid Renderer's diagrams, configured as
//! React configures it, and of the PDF preview's pages, which React writes as
//! the Typst worker made them. It is a copy of its own, apart from the one an
//! Engine may carry (ADR-0033 §2).
//!
//! Each call returns [`SanitizedMarkup`]. Empty input is not sent: it comes
//! back empty, without loading the bridge.

#[cfg(target_arch = "wasm32")]
mod browser;

use crate::{BridgeError, SanitizedMarkup};

/// Which of the bridge's four configs runs.
#[derive(Clone, Copy)]
enum Pass {
    Markup,
    Svg,
    Diagram,
    TypstPage,
}

/// Sanitises `markup` as React's markup pane does, with the bridge at `url`:
/// HTML and SVG, filter primitives included.
///
/// # Errors
///
/// [`BridgeError::Load`] if the bridge did not load, and
/// [`BridgeError::Engine`] if it threw.
pub async fn sanitize_markup(url: &str, markup: &str) -> Result<SanitizedMarkup, BridgeError> {
    sanitize(url, markup, Pass::Markup).await
}

/// Sanitises `source` as React's SVG Viewer reads its own input, with the
/// bridge at `url`: SVG only, so HTML tags go and their text stays. SVG filter
/// primitives go too.
///
/// React shows and copies [`sanitize_markup`] of this result, and downloads the
/// result itself. The two differ when this one starts with a `<style>`, as it
/// can when an HTML element wrapped the SVG.
///
/// # Errors
///
/// As [`sanitize_markup`].
pub async fn sanitize_svg(url: &str, source: &str) -> Result<SanitizedMarkup, BridgeError> {
    sanitize(url, source, Pass::Svg).await
}

/// Sanitises `svg`, a diagram [`mermaid::render`](crate::mermaid::render) drew,
/// as React's `renderMermaid` does, with the bridge at `url`: SVG with its
/// filter primitives, so HTML tags go and their text stays.
///
/// React downloads this result, and shows and copies [`sanitize_markup`] of it.
///
/// # Errors
///
/// As [`sanitize_markup`].
pub async fn sanitize_diagram(url: &str, svg: &str) -> Result<SanitizedMarkup, BridgeError> {
    sanitize(url, svg, Pass::Diagram).await
}

/// Sanitises `svg`, one page of the Typst worker's output, for the PDF preview,
/// with the bridge at `url`. SVG as [`sanitize_svg`] reads it, and the `<use>`
/// elements that draw Typst's glyphs, whose reference must be a fragment. The
/// caller writes each page into a shadow root of its own, which keeps a fragment
/// to that page.
/// No `<style>` and no `style` attribute, which Typst writes none of.
///
/// # Errors
///
/// As [`sanitize_markup`].
pub async fn sanitize_typst_page(url: &str, svg: &str) -> Result<SanitizedMarkup, BridgeError> {
    sanitize(url, svg, Pass::TypstPage).await
}

#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(
        clippy::unused_async,
        reason = "the host has no browser to wait on, and the signature is the same on both targets"
    )
)]
async fn sanitize(url: &str, markup: &str, pass: Pass) -> Result<SanitizedMarkup, BridgeError> {
    if markup.is_empty() {
        return Ok(SanitizedMarkup::new(String::new()));
    }
    #[cfg(target_arch = "wasm32")]
    {
        browser::sanitize(url, markup, pass)
            .await
            .map(SanitizedMarkup::new)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (url, pass);
        Err(BridgeError::Load(
            "no browser to load a bridge in".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::now;

    /// ADR-0033 §2: empty input is not sent. The host cannot load a bridge,
    /// so an `Ok` here asked for none.
    #[test]
    fn empty_markup_comes_back_empty_without_a_load() {
        for sanitized in [
            now(sanitize_markup("/bridge.js", "")),
            now(sanitize_svg("/bridge.js", "")),
            now(sanitize_diagram("/bridge.js", "")),
            now(sanitize_typst_page("/bridge.js", "")),
        ] {
            let markup = sanitized.and_then(Result::ok);
            assert_eq!(markup.as_ref().map(SanitizedMarkup::as_str), Some(""));
        }
    }

    /// Markup that was not sanitised must not come back as if it were.
    #[test]
    fn without_a_browser_no_markup_is_sanitised() {
        let refused = Some(Some(BridgeError::Load(
            "no browser to load a bridge in".to_owned(),
        )));
        assert_eq!(
            now(sanitize_markup("/bridge.js", "<b>x</b>")).map(Result::err),
            refused
        );
        assert_eq!(
            now(sanitize_svg("/bridge.js", " ")).map(Result::err),
            refused
        );
        assert_eq!(
            now(sanitize_diagram("/bridge.js", "<svg/>")).map(Result::err),
            refused
        );
        assert_eq!(
            now(sanitize_typst_page("/bridge.js", "<svg/>")).map(Result::err),
            refused
        );
    }
}
