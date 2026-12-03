//! What the Tool holds, and how each thing the visitor does changes it: the
//! `useState` of `main`'s `ImageColorPicker.tsx` and its handlers, apart from
//! the drawing. The state is a handful of signals, so the session is `Copy`
//! and its methods are what the body's callbacks call.

use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use logic_color_picker::{Palette, PickedColor, can_read, is_image, pixel_under};
use platform::file::FileRef;
use ui::primitives::toast;

use crate::load::{Failure, load};

/// What the Tool says of a file that is not an image, and of one it cannot read.
pub(crate) const NOT_AN_IMAGE: &str = "Upload a valid image file";
pub(crate) const FAILED: &str = "Failed to load image";
pub(crate) const TOO_LARGE: &str = "Image is too large";

/// Why a file of this type and size is not read, if it is not: what the toast
/// says. `main` checks the type, before it reads the file; the size is the
/// Tool's own.
pub(crate) fn refusal(mime_type: &str, size: u64) -> Option<&'static str> {
    if !is_image(mime_type) {
        Some(NOT_AN_IMAGE)
    } else if !can_read(size) {
        Some(TOO_LARGE)
    } else {
        None
    }
}

/// A point on the image as it is shown: where it is, from the top left of the
/// image, and how large the image is shown, both in the page's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Point {
    pub(crate) offset: (f64, f64),
    pub(crate) shown: (f64, f64),
}

/// Reads the colour of the pixel of an image at a column and a row.
type Read = Box<dyn Fn(u32, u32) -> Option<PickedColor>>;

/// The image added: the URL the page shows it by, its own size, and the way
/// to read a pixel of it. Dropping it frees what holds the image.
pub(crate) struct Shown {
    url: String,
    size: (u32, u32),
    read: Read,
}

impl Shown {
    pub(crate) fn new(url: String, size: (u32, u32), read: Read) -> Self {
        Self { url, size, read }
    }

    /// `readCanvasColorAt`: the colour of the pixel of the image under a point.
    fn color_at(&self, point: Point) -> Option<PickedColor> {
        let (column, row) = pixel_under(point.offset, point.shown, self.size)?;
        (self.read)(column, row)
    }
}

/// The Tool's state, which lives as long as the body is shown.
#[derive(Clone, Copy)]
pub(crate) struct Session {
    shown: Signal<Option<Rc<Shown>>>,
    palette: Signal<Palette>,
    hover: Signal<Option<PickedColor>>,
    /// Counts the files asked for, so that a file read after a newer one, or
    /// after the dialog closed, is dropped (`main`'s `useStaleSafeAsync`).
    latest: Signal<u64>,
}

pub(crate) fn use_session() -> Session {
    Session {
        shown: use_signal(|| None),
        palette: use_signal(Palette::default),
        hover: use_signal(|| None),
        latest: use_signal(|| 0),
    }
}

impl Session {
    /// The URL of the image added, for the page to show.
    pub(crate) fn url(&self) -> Option<String> {
        self.shown.read().as_ref().map(|shown| shown.url.clone())
    }

    pub(crate) fn palette(&self) -> Palette {
        self.palette.cloned()
    }

    /// The colour under the pointer, as the pointer last left it.
    pub(crate) fn hover(&self) -> Option<PickedColor> {
        self.hover.cloned()
    }

    /// Takes the first of the files picked, `main`'s `handleFileChange`. A file
    /// that is no image, or is too large to read, is a toast, and what was shown
    /// stays.
    pub(crate) fn add(&mut self, files: &[FileRef]) {
        let Some(file) = files.first() else { return };
        // A file that is refused is the latest asked for too: one still being
        // read must not replace what the visitor has since turned away from.
        let ticket = self.next_ticket();
        if let Some(message) = refusal(&file.mime_type(), file.size()) {
            toast::error(message);
            return;
        }
        let (mut session, file) = (*self, file.clone());
        // From the body's own scope, which outlives the picker that is on the
        // page while the image is read.
        spawn(async move {
            let loaded = load(&file, || session.is_latest(ticket)).await;
            session.arrived(ticket, loaded);
        });
    }

    /// An image has been read and drawn, or could not be. One that is not the
    /// latest asked for is dropped. A new image starts a new palette.
    pub(crate) fn arrived(&mut self, ticket: u64, loaded: Result<Shown, Failure>) {
        if !self.is_latest(ticket) {
            return;
        }
        match loaded {
            Ok(shown) => {
                self.shown.set(Some(Rc::new(shown)));
                self.palette.write().clear();
                // The colour under the pointer was read from the image before.
                self.hover.set(None);
            }
            Err(failure) => {
                if let Failure::Unreadable(error) = &failure {
                    warn!("an image could not be read: {error}");
                }
                toast::error(failure.message());
            }
        }
    }

    /// A click on the image: the colour under it joins the palette.
    pub(crate) fn pick(&mut self, point: Point) {
        if let Some(color) = self.color_at(point) {
            self.palette.write().pick(color);
        }
    }

    /// The pointer over the image: the colour under it, or none when it cannot
    /// be read. Moving within one pixel changes nothing, so nothing is drawn.
    pub(crate) fn look_at(&mut self, point: Point) {
        let color = self.color_at(point);
        if *self.hover.peek() != color {
            self.hover.set(color);
        }
    }

    /// Clear Palette.
    pub(crate) fn clear(&mut self) {
        self.palette.write().clear();
    }

    fn color_at(&self, point: Point) -> Option<PickedColor> {
        self.shown.peek().as_ref()?.color_at(point)
    }

    /// Whether no file has been asked for since `ticket` was.
    fn is_latest(&self, ticket: u64) -> bool {
        ticket == self.latest.cloned()
    }

    /// Asks for the next file, which makes every earlier one stale.
    fn next_ticket(&mut self) -> u64 {
        self.latest += 1;
        self.latest.cloned()
    }
}

#[cfg(test)]
mod tests;
