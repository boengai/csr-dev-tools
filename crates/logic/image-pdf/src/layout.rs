//! Where each image goes: one to a page, or four to a page in two columns and
//! two rows. Sizes are in points, from the page's top left corner.

use krilla::Document;
use krilla::geom::{Size, Transform};
use krilla::page::PageSettings;

use crate::place::{self, Frame};
use crate::{Error, Placed, Rotation, rotate};

/// A4 portrait, to whole points.
const PAGE_W: f32 = 595.0;
const PAGE_H: f32 = 842.0;
const MARGIN: f32 = 36.0;
/// The space between two cells of the grid.
const GAP: f32 = 18.0;

/// How the images are put on the pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Each on a page of its own, the page turned as its card says.
    OnePerPage,
    /// Four to a page, in reading order, each turned as its card says inside
    /// its cell.
    Grid,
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

/// Draws the pages of `images`, and says how many of them are to be turned.
pub(crate) fn draw(
    document: &mut Document,
    layout: Layout,
    images: &[Placed],
) -> Result<usize, Error> {
    let cells = layout.cells();
    let mut turned = 0;
    for of_page in images.chunks(cells.len()) {
        let mut settings = PageSettings::from_wh(PAGE_W, PAGE_H).ok_or(Error::Failed)?;
        // A page of the grid is never turned: its images are, in their cells.
        if let (Layout::OnePerPage, [placed]) = (layout, of_page)
            && placed.rotation != Rotation::None
        {
            settings = settings.with_art_box(Some(rotate::placeholder(placed.rotation)?));
            turned += 1;
        }
        let mut page = document.start_page_with(settings);
        let mut surface = page.surface();
        for (placed, cell) in of_page.iter().zip(&cells) {
            let (width, height) = placed.image.size();
            // The page's own turn, which one to a page leaves to `/Rotate`.
            let turn = match layout {
                Layout::OnePerPage => Rotation::None,
                Layout::Grid => placed.rotation,
            };
            let m = place::matrix((width, height), placed.orientation, turn, *cell);
            #[expect(
                clippy::cast_precision_loss,
                reason = "an image's sides are far below the integers an f32 holds exactly"
            )]
            let size = Size::from_wh(width as f32, height as f32).ok_or(Error::Failed)?;
            surface.push_transform(&Transform::from_row(m[0], m[1], m[2], m[3], m[4], m[5]));
            surface.draw_image(placed.image.clone(), size);
            surface.pop();
        }
        surface.finish();
        page.finish();
    }
    Ok(turned)
}

#[cfg(test)]
mod tests;
