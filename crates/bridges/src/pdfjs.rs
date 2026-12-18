//! The pdf.js bridge (`js/src/pdfjs.ts`): one opened PDF file behind a handle,
//! which is what React's `PdfBytesPreview` and Combine PDF's page thumbnails do
//! with pdf.js (ADR-0033 §2, and its hayro amendment).
//!
//! [`open`] parses the file once, in pdf.js's own worker. [`Doc::render_page`]
//! draws any of its pages as a PNG, and every page shares the font and glyph
//! caches of that one parse. [`Doc::close`], or dropping the [`Doc`], frees the
//! document and stops its worker. React's `PdfBytesPreview` does this with
//! `loadingTask.destroy()`, and the thumbnails of Combine PDF never freed theirs.
//!
//! Two files make the bridge: the module, `platform::bridges::PDFJS`, and the
//! worker pdf.js starts, `platform::bridges::PDFJS_WORKER`. Nothing downloads
//! either until [`open`] or [`warm`] runs. The worker is a file of its own, since a
//! worker cannot be part of the module that starts it.
//!
//! A file encrypted with an empty user password opens, as it does in React: pdf.js
//! tries the empty password itself. [`open`] has no password to give for any
//! other, so a file that needs one is [`BridgeError::Engine`], with pdf.js's
//! message, which React shows as it is. Combine PDF decrypts with
//! `logic-pdf-decrypt` for pdf-lib's sake, which the thumbnails do not need.
//!
//! pdf.js's modern build, which React ships too, needs a recent browser: it uses
//! `Math.sumPrecise` and `Uint8Array.prototype.toHex`. Its JPEG 2000 and JBIG2
//! decoders and ICC colour profiles need a `wasmUrl`, which React sets no more
//! than this does, so images and colours that need them are not drawn right.

#[cfg(target_arch = "wasm32")]
mod browser;

use crate::BridgeError;

/// One page, drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The image's height in pixels.
    pub height: u32,
    /// The page as a PNG file. A caller shows it through a platform object URL,
    /// or as a data URL, as React does.
    pub png: Vec<u8>,
    /// The image's width in pixels.
    pub width: u32,
}

/// One opened PDF file. Dropping it closes it, as [`Doc::close`] does, though
/// that waits for the worker to stop and a drop does not.
#[must_use = "dropping a Doc closes the document at once"]
pub struct Doc {
    #[cfg(target_arch = "wasm32")]
    opened: browser::Opened,
    /// No document is ever opened on the host.
    #[cfg(not(target_arch = "wasm32"))]
    never: std::convert::Infallible,
}

/// Loads the bridge at `url` and opens the PDF file in `bytes`. `worker_url`
/// is where pdf.js finds its worker, the URL of the worker file.
///
/// The file is copied into the page's JavaScript heap, and pdf.js hands that
/// copy to its worker, so none of the borrowed bytes is needed once the call
/// has started. Dropping the future before it ends closes the document that
/// the load goes on to open, so it does not leave a worker running.
///
/// A file with an owner password and no user password opens, as in React.
///
/// # Errors
///
/// [`BridgeError::Load`] if the bridge did not load, so the next call tries
/// again. [`BridgeError::Engine`], with pdf.js's message unchanged, if the file
/// cannot be opened: it is empty ("The PDF file is empty, i.e. its size is zero
/// bytes."), is not a PDF or is damaged ("Invalid PDF structure."), or needs a
/// password ("No password given"). The worker the failed load started is stopped.
#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(
        clippy::unused_async,
        reason = "the host has no browser to wait on, and the signature is the same on both targets"
    )
)]
pub async fn open(url: &str, worker_url: &str, bytes: &[u8]) -> Result<Doc, BridgeError> {
    #[cfg(target_arch = "wasm32")]
    {
        let opened = browser::Opened::new(url, worker_url, bytes).await?;
        Ok(Doc { opened })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (url, worker_url, bytes);
        Err(BridgeError::Load(
            "no browser to load a bridge in".to_owned(),
        ))
    }
}

/// Starts downloading the bridge at `url` and the worker file at `worker_url`,
/// for a caller whose user is about to pick a PDF: when [`open`] runs it finds
/// both loaded or on their way. Nothing waits and nothing is reported: a
/// download that fails is asked for again by [`open`]. It does nothing on the
/// host.
pub fn warm(url: &str, worker_url: &str) {
    #[cfg(target_arch = "wasm32")]
    crate::loader::warm(url, worker_url);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (url, worker_url);
}

impl Doc {
    /// How many pages the file has.
    #[must_use]
    pub fn page_count(&self) -> u32 {
        #[cfg(target_arch = "wasm32")]
        {
            self.opened.page_count()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match self.never {}
        }
    }

    /// Draws the page at the 0-based `index` as a PNG. `scale` is the page's
    /// size in pixels over its size in points, as in React: `0.3` for a
    /// thumbnail of Combine PDF and `0.6` for the preview of a built file.
    ///
    /// Each call draws on a canvas of its own, so pages may be drawn at once.
    /// Dropping the future stops nothing: the page is drawn and thrown away.
    /// A page that would take more than 16,777,216 pixels, which Safari
    /// cannot draw, is an error.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] if `index` is not a page of the file, `scale` is
    /// not a number above zero, the page is too large at that scale, the
    /// document is closed, or pdf.js fails to draw it, with its message.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(
            clippy::unused_async,
            reason = "the host has no browser to wait on, and the signature is the same on both targets"
        )
    )]
    pub async fn render_page(&self, index: u32, scale: f64) -> Result<Page, BridgeError> {
        #[cfg(target_arch = "wasm32")]
        {
            self.opened.render_page(index, scale).await
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (index, scale);
            match self.never {}
        }
    }

    /// Frees the document in pdf.js's worker and stops the worker, then waits
    /// for it. Dropping the [`Doc`] starts the same and does not wait.
    ///
    /// # Errors
    ///
    /// [`BridgeError::Engine`] if pdf.js threw while it stopped.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(
            clippy::unused_async,
            reason = "the host has no browser to wait on, and the signature is the same on both targets"
        )
    )]
    pub async fn close(self) -> Result<(), BridgeError> {
        #[cfg(target_arch = "wasm32")]
        {
            self.opened.close().await
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match self.never {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::now;

    /// Whatever the file, the host cannot load the bridge, so an `Ok` or an
    /// `Engine` here would mean the facade judged the file itself.
    #[test]
    fn the_bridge_judges_the_file_so_every_open_asks_for_it() {
        for bytes in [&b"%PDF-1.7"[..], b"", b"not a pdf"] {
            assert_eq!(
                now(open("/bridge.js", "/worker.mjs", bytes)).map(Result::err),
                Some(Some(BridgeError::Load(
                    "no browser to load a bridge in".to_owned()
                )))
            );
        }
    }
}
