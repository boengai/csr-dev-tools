//! An image added, read: its bytes decoded by the browser, drawn once on a
//! canvas that is not on the page, and shown by an object URL of its bytes.

use logic_color_picker::{can_draw, canvas_size, color_of, has_pixels};
use platform::Error;
use platform::file::FileRef;
use platform::image::{Canvas, Rect, decode};
use platform::object_url::ObjectUrl;

use crate::session::{FAILED, Shown, TOO_LARGE};

/// Why an image is not shown.
#[derive(Debug)]
pub(crate) enum Failure {
    /// The file would not read, or decode, or draw: `main`'s "Failed to load
    /// image". The browser's own words are logged.
    Unreadable(Error),
    /// It has no pixels, or more than the Tool draws.
    Size { too_large: bool },
    /// Another file was asked for while this one was read: nothing is said.
    Superseded,
}

impl Failure {
    /// What the toast says.
    pub(crate) fn message(&self) -> &'static str {
        match self {
            Self::Size { too_large: true } => TOO_LARGE,
            Self::Unreadable(_) | Self::Size { too_large: false } | Self::Superseded => FAILED,
        }
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Unreadable(error)
    }
}

/// What a shown image holds besides its pixels: the canvas they are read from,
/// and the URL it is shown by, which the browser keeps the bytes of until it
/// is revoked, when this is dropped.
struct Source {
    canvas: Canvas,
    _url: ObjectUrl,
}

impl Source {
    /// `getImageData(x, y, 1, 1)`: the colour of one pixel, which the browser
    /// can fail to give (a canvas it has lost). The first three bytes are the
    /// colour.
    fn read(&self, column: u32, row: u32) -> Option<logic_color_picker::PickedColor> {
        let (x, y) = (i32::try_from(column).ok()?, i32::try_from(row).ok()?);
        let pixels = self.canvas.read_pixels(x, y, 1, 1).ok()?;
        Some(color_of(pixels.rgba()))
    }
}

/// Reads `file`, which is an image of a size the Tool takes, and draws it on a
/// canvas the browser keeps its pixels where they are cheap to read
/// (`willReadFrequently`), at its own size, or scaled to the size a canvas
/// safely holds. `wanted` says whether the file is still the one asked for,
/// and is asked before each step that costs, so a superseded file stops there.
pub(crate) async fn load(file: &FileRef, wanted: impl Fn() -> bool) -> Result<Shown, Failure> {
    let (bytes, mime_type) = (file.read().await?, file.mime_type());
    if !wanted() {
        return Err(Failure::Superseded);
    }
    let image = decode(&bytes, &mime_type).await?;
    if !wanted() {
        return Err(Failure::Superseded);
    }
    let (width, height) = (image.width(), image.height());
    if !has_pixels(width, height) {
        return Err(Failure::Size { too_large: false });
    }
    if !can_draw(width, height) {
        return Err(Failure::Size { too_large: true });
    }
    let (canvas_width, canvas_height) = canvas_size(width, height);
    let canvas = Canvas::new_readable(canvas_width, canvas_height)?;
    canvas.draw_image(
        &image,
        Rect {
            x: 0.0,
            y: 0.0,
            width: f64::from(canvas_width),
            height: f64::from(canvas_height),
        },
    )?;
    let url = ObjectUrl::new(&bytes, &mime_type)?;
    let shown_by = url.as_str().to_owned();
    let source = Source { canvas, _url: url };
    Ok(Shown::new(
        shown_by,
        (canvas_width, canvas_height),
        Box::new(move |column, row| source.read(column, row)),
    ))
}
