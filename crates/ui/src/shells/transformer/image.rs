//! The `image` output kind, `main`'s `outputKind: 'image'` and its
//! `TransformerImage`: what a Tool's `compute` returns for it, and how the
//! shell keeps and draws it.
//!
//! The preview is drawn from the data URL the Tool gives, as `main` does, so
//! the output holds no object URL: there is nothing to revoke when the output
//! changes or the Tool closes, and the browser keeps no bytes beyond the
//! page's own. Download reads the bytes out of the same URL when it is pressed
//! and never before, so drawing a preview costs no decode.

mod data_url;
mod download;
mod draw;

use std::rc::Rc;

pub(super) use self::draw::{image_output, image_with_text_output};
use super::kind::Image;
use super::tool::TransformerProps;
use crate::components::field_list::Field;

/// The props of an `image` output, `main`'s `outputKind: 'image'`: a preview of
/// the [`TransformerImage`] `compute` returns, with a Download under it, as
/// wide as the output. The source is the one the constructor gives it
/// (`transformer`, `transformer_textarea`, `transformer_code`). An image with a
/// text form is `TransformerProps<ImageWithText<F>>`, `F` being a [`TextForm`](super::TextForm).
pub type TransformerImageShellProps = TransformerProps<Image>;

/// What a Tool makes for an `image` output, `main`'s `TransformerImage`:
/// [`new`](Self::new), and [`with_copy`](Self::with_copy) for a Tool with a text
/// form. The shell keeps every output kind as rows, and an image is one row for
/// each part, so this is those rows as the Tool made them: running a Tool then
/// builds nothing beyond them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformerImage(Vec<Field>);

/// The rows of an image, by label.
const ALT: &str = "alt";
const FILENAME: &str = "filename";
const SRC: &str = "src";
const COPY: &str = "copy";

impl TransformerImage {
    /// An image: `alt` is what the preview shows for a screen reader, and
    /// `filename` what Download names the file ("qr-code.png") and what its
    /// toast names. `src` is what the preview loads and Download saves: a `data:`
    /// URL, `;base64` or percent-encoded. One that is not is previewed as the
    /// browser takes it, and its Download fails.
    pub fn new(
        alt: impl Into<String>,
        filename: impl Into<String>,
        src: impl Into<String>,
    ) -> Self {
        Self(vec![
            Field::new(ALT, alt),
            Field::new(FILENAME, filename),
            Field::new(SRC, src),
        ])
    }

    /// This image with the text form that Copy takes (a QR code's SVG), for a
    /// Tool whose props name one ([`TextForm`](super::TextForm)).
    #[must_use]
    pub fn with_copy(mut self, copy: impl Into<String>) -> Self {
        self.0.retain(|row| row.label != COPY);
        self.0.push(Field::new(COPY, copy));
        self
    }

    /// The rows the shell keeps.
    pub(super) fn into_rows(self) -> Rc<[Field]> {
        Rc::from(self.0)
    }
}

/// The image in the rows the shell keeps, borrowed: drawing reads it on every
/// run, and a data URL is large.
#[derive(Clone, Copy)]
pub(super) struct ImageView<'a> {
    pub(super) alt: &'a str,
    pub(super) filename: &'a str,
    pub(super) src: &'a str,
    pub(super) copy: Option<&'a str>,
}

impl<'a> ImageView<'a> {
    /// The image in `rows`, or `None` for no rows, which is the empty state:
    /// a blank source and an error leave none.
    pub(super) fn of(rows: &'a [Field]) -> Option<Self> {
        let part = |label: &str| {
            rows.iter()
                .find(|row| row.label == label)
                .map(|row| row.value.as_str())
        };
        Some(Self {
            alt: part(ALT)?,
            filename: part(FILENAME)?,
            src: part(SRC)?,
            copy: part(COPY),
        })
    }
}

#[cfg(test)]
mod tests;
