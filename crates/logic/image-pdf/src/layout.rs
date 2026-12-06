//! Where each image goes: one to a page, or four to a page in two columns and
//! two rows. Sizes are in points, from the page's top left corner.

use krilla::Document;
use krilla::geom::{Size, Transform};
use krilla::image::Image;
use krilla::page::PageSettings;

use crate::{Error, Rotation, rotate};

/// A4 portrait, to whole points.
const PAGE_W: f32 = 595.0;
const PAGE_H: f32 = 842.0;
const MARGIN: f32 = 36.0;
/// The space between two cells of the grid.
const GAP: f32 = 18.0;

/// How the images are put on the pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Each on a page of its own, turned as its card says.
    OnePerPage,
    /// Four to a page, in reading order, upright.
    Grid,
}

/// A box on a page.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl Layout {
    /// The places a page has, in the order they are filled.
    fn cells(self) -> Vec<Frame> {
        let inner = Frame {
            x: MARGIN,
            y: MARGIN,
            width: PAGE_W - 2.0 * MARGIN,
            height: PAGE_H - 2.0 * MARGIN,
        };
        match self {
            Self::OnePerPage => vec![inner],
            Self::Grid => {
                let width = (inner.width - GAP) / 2.0;
                let height = (inner.height - GAP) / 2.0;
                [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
                    .into_iter()
                    .map(|(column, row)| Frame {
                        x: inner.x + column * (width + GAP),
                        y: inner.y + row * (height + GAP),
                        width,
                        height,
                    })
                    .collect()
            }
        }
    }
}

/// The box of an image of `width` by `height` pixels, as large as `cell` holds
/// without cutting it, in the middle of the cell.
#[expect(
    clippy::cast_precision_loss,
    reason = "an image's sides are far below the integers an f32 holds exactly"
)]
fn contain(width: u32, height: u32, cell: Frame) -> Frame {
    let aspect = width as f32 / height as f32;
    // The side that would not fit is the one the cell holds to its own.
    let drawn_w = cell.width.min(cell.height * aspect);
    let drawn_h = cell.height.min(cell.width / aspect);
    Frame {
        x: cell.x + (cell.width - drawn_w) / 2.0,
        y: cell.y + (cell.height - drawn_h) / 2.0,
        width: drawn_w,
        height: drawn_h,
    }
}

/// Draws the pages of `images`, and says how many of them are to be turned.
pub(crate) fn draw(
    document: &mut Document,
    layout: Layout,
    images: &[(Image, Rotation)],
) -> Result<usize, Error> {
    let cells = layout.cells();
    let mut turned = 0;
    for of_page in images.chunks(cells.len()) {
        let mut settings = PageSettings::from_wh(PAGE_W, PAGE_H).ok_or(Error::Failed)?;
        // A page of the grid is never turned.
        if let (Layout::OnePerPage, [(_, rotation)]) = (layout, of_page)
            && *rotation != Rotation::None
        {
            settings = settings.with_art_box(Some(rotate::placeholder(*rotation)?));
            turned += 1;
        }
        let mut page = document.start_page_with(settings);
        let mut surface = page.surface();
        for ((image, _), cell) in of_page.iter().zip(&cells) {
            let (width, height) = image.size();
            let place = contain(width, height, *cell);
            let size = Size::from_wh(place.width, place.height).ok_or(Error::Failed)?;
            surface.push_transform(&Transform::from_translate(place.x, place.y));
            surface.draw_image(image.clone(), size);
            surface.pop();
        }
        surface.finish();
        page.finish();
    }
    Ok(turned)
}

#[cfg(test)]
mod tests;
