//! The `DOMPurify` bridge (`js/src/dompurify.ts`): the sanitiser of the
//! markup pane and of SVG Viewer, configured as React configures it. It is a
//! copy of its own, apart from the one an Engine may carry (ADR-0033 §2).
//!
//! Each call returns [`SanitizedMarkup`]. Empty input is not sent: it comes
//! back empty, without loading the bridge.

#[cfg(target_arch = "wasm32")]
mod browser;

use crate::{BridgeError, SanitizedMarkup};

/// Which of the bridge's two configs runs.
#[derive(Clone, Copy)]
enum Pass {
    Markup,
    Svg,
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
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    /// The host never waits on a browser, so one poll finishes the call.
    fn now<T>(call: impl Future<Output = T>) -> Option<T> {
        match pin!(call).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(value) => Some(value),
            Poll::Pending => None,
        }
    }

    /// ADR-0033 §2: empty input is not sent. The host cannot load a bridge,
    /// so an `Ok` here asked for none.
    #[test]
    fn empty_markup_comes_back_empty_without_a_load() {
        for sanitized in [
            now(sanitize_markup("/bridge.js", "")),
            now(sanitize_svg("/bridge.js", "")),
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
    }
}
