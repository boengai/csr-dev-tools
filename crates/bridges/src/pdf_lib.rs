//! The pdf-lib bridge (`js/src/pdf-lib.ts`): the page merge of React's
//! `combinePdfPages`, from the bytes of some PDFs and the pages to take from
//! each, to one PDF (ADR-0033 §2, and its hayro-write amendment).
//!
//! Only the merge is here. Image to PDF is built with `krilla`. Encrypted
//! files are decrypted before they come here, by `logic-pdf-decrypt`: pdf-lib
//! does not decrypt, and it copies blank pages out of an encrypted file when it
//! is told to ignore the encryption, so the bridge does not tell it to, and an
//! encrypted file is reported as skipped.
//!
//! Page thumbnails are not here either: they are the pdf.js bridge's.

#[cfg(target_arch = "wasm32")]
mod browser;

use crate::BridgeError;

/// The pages to take from one PDF file, one entry of [`merge`]'s input.
///
/// A file that Combine PDF takes pages from in a different order than the file
/// holds, or between the pages of another file, is named by more than one
/// entry, each with its own run of pages. The entries pass the same slice, and
/// the bridge reads that file once, copying it into the page once. Two slices
/// with equal bytes in different places are two files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source<'a> {
    /// The file, decrypted.
    pub bytes: &'a [u8],
    /// The 0-based pages to take, in order. The same page may come twice. A
    /// page the file does not have is passed over, as in React.
    pub pages: &'a [u32],
}

/// The merged file, and what was left out of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Merged {
    /// How many pages `pdf` has.
    pub page_count: u32,
    /// The merged PDF. Empty when no page was taken, which pdf-lib would
    /// otherwise save as a one-page blank file.
    pub pdf: Vec<u8>,
    /// The index in the input of each entry whose file could not be read: it is
    /// encrypted, is not a PDF, or is too damaged for pdf-lib. An entry that
    /// names no page is not read, so it is never listed. A file named by more
    /// than one entry is listed for each of them. React lists a file once, by
    /// name, so a caller maps the indices to its files and drops the repeats.
    pub skipped: Vec<u32>,
}

/// Loads the bridge at `url` and merges the pages `sources` name, entry by
/// entry, in the order given, into one PDF.
///
/// The files are copied into the page's JavaScript heap, so none of the
/// borrowed bytes is needed once the call has started. An entry that names no
/// page is neither copied nor read, and with no page named at all there is nothing to merge:
/// the bridge is not loaded and [`Merged::default`] comes back.
///
/// The output is what pdf-lib's `copyPages` makes: every page annotation is
/// kept, and none of the catalog (`/AcroForm`, `/Outlines`, `/Names`,
/// `/Dests`), so a link to a page inside the file does not work. That is
/// `main`'s behaviour, which the port keeps.
///
/// # Errors
///
/// [`BridgeError::Load`] if the bridge did not load, so the next call tries
/// again. [`BridgeError::Engine`], with pdf-lib's message, if a file it read
/// fails while it is copied or the merged file cannot be written. A file it
/// cannot read is no error: it is in [`Merged::skipped`], and the rest merge.
#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(
        clippy::unused_async,
        reason = "the host has no browser to wait on, and the signature is the same on both targets"
    )
)]
pub async fn merge(url: &str, sources: &[Source<'_>]) -> Result<Merged, BridgeError> {
    if sources.iter().all(|source| source.pages.is_empty()) {
        return Ok(Merged::default());
    }
    #[cfg(target_arch = "wasm32")]
    {
        browser::merge(url, sources).await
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

    /// With no page named there is nothing to merge: the host cannot load a
    /// bridge, so an `Ok` here asked for none.
    #[test]
    fn no_page_named_is_an_empty_merge_without_a_load() {
        let file = b"%PDF-1.7";
        let none: [Source<'_>; 0] = [];
        let empty_entries = [
            Source {
                bytes: file,
                pages: &[],
            },
            Source {
                bytes: b"",
                pages: &[],
            },
        ];
        for sources in [&none[..], &empty_entries[..]] {
            assert_eq!(
                now(merge("/bridge.js", sources)),
                Some(Ok(Merged::default()))
            );
        }
    }

    /// A page named, in whatever file, asks for the bridge, which the host
    /// cannot load. The bridge judges the file, not the facade.
    #[test]
    fn a_named_page_asks_for_the_bridge() {
        for bytes in [&b"%PDF-1.7"[..], b"", b"not a pdf"] {
            let sources = [Source { bytes, pages: &[0] }];
            assert_eq!(
                now(merge("/bridge.js", &sources)).map(Result::err),
                Some(Some(BridgeError::Load(
                    "no browser to load a bridge in".to_owned()
                )))
            );
        }
    }
}
