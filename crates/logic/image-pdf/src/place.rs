//! Where an image goes in its cell: the Exif orientation put right, then the
//! person's turn, then the picture made as large as the cell holds and put in
//! its middle, after `main`'s `placeImage`.
//!
//! The maps are affine, in the y-down pixel space of a page seen from its top
//! left, written as the six numbers of a PDF `cm`: `x' = a·x + c·y + e` and
//! `y' = b·x + d·y + f`.

use crate::Rotation;

/// A box on a page, in points from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

pub(crate) type Matrix = [f32; 6];

/// `outer` after `inner`.
fn compose(outer: Matrix, inner: Matrix) -> Matrix {
    [
        outer[0] * inner[0] + outer[2] * inner[1],
        outer[1] * inner[0] + outer[3] * inner[1],
        outer[0] * inner[2] + outer[2] * inner[3],
        outer[1] * inner[2] + outer[3] * inner[3],
        outer[0] * inner[4] + outer[2] * inner[5] + outer[4],
        outer[1] * inner[4] + outer[3] * inner[5] + outer[5],
    ]
}

/// The stored pixels `(u, v)` of a `w` by `h` image to the upright picture's
/// pixels, for an Exif orientation.
fn exif_affine(orientation: u8, w: f32, h: f32) -> Matrix {
    match orientation {
        // Mirrored left to right.
        2 => [-1.0, 0.0, 0.0, 1.0, w, 0.0],
        // A half turn.
        3 => [-1.0, 0.0, 0.0, -1.0, w, h],
        // Mirrored top to bottom.
        4 => [1.0, 0.0, 0.0, -1.0, 0.0, h],
        // Transposed.
        5 => [0.0, 1.0, 1.0, 0.0, 0.0, 0.0],
        // A quarter turn clockwise.
        6 => [0.0, 1.0, -1.0, 0.0, h, 0.0],
        // Transversed.
        7 => [0.0, -1.0, -1.0, 0.0, h, w],
        // A quarter turn counter-clockwise.
        8 => [0.0, -1.0, 1.0, 0.0, 0.0, w],
        _ => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    }
}

/// The upright pixels of a `w` by `h` picture to its pixels after a clockwise
/// turn, as CSS `rotate` does it.
fn turn_affine(turn: Rotation, w: f32, h: f32) -> Matrix {
    match turn {
        Rotation::None => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        Rotation::Quarter => [0.0, 1.0, -1.0, 0.0, h, 0.0],
        Rotation::Half => [-1.0, 0.0, 0.0, -1.0, w, h],
        Rotation::ThreeQuarters => [0.0, -1.0, 1.0, 0.0, 0.0, w],
    }
}

/// The box of a picture of `width` by `height` pixels, as large as `cell` holds
/// without cutting it, in the middle of the cell.
#[expect(
    clippy::cast_precision_loss,
    reason = "an image's sides are far below the integers an f32 holds exactly"
)]
pub(crate) fn contain(width: u32, height: u32, cell: Frame) -> Frame {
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

/// The matrix that draws an image of `size` pixels, laid out at its own size
/// with its first pixel at the origin, so that the viewer sees the stored image
/// with its Exif `orientation` applied, then turned clockwise by `turn`,
/// contained in `cell` and centred in it.
#[expect(
    clippy::cast_precision_loss,
    reason = "an image's sides are far below the integers an f32 holds exactly"
)]
pub(crate) fn matrix(size: (u32, u32), orientation: u8, turn: Rotation, cell: Frame) -> Matrix {
    let (w, h) = size;
    // The size after the orientation, then after the turn.
    let upright = if orientation >= 5 { (h, w) } else { (w, h) };
    let shown = match turn {
        Rotation::Quarter | Rotation::ThreeQuarters => (upright.1, upright.0),
        Rotation::None | Rotation::Half => upright,
    };
    let frame = contain(shown.0, shown.1, cell);
    let scale = frame.width / shown.0 as f32;
    let to_page = [scale, 0.0, 0.0, scale, frame.x, frame.y];
    let (upright_w, upright_h) = (upright.0 as f32, upright.1 as f32);
    compose(
        to_page,
        compose(
            turn_affine(turn, upright_w, upright_h),
            exif_affine(orientation, w as f32, h as f32),
        ),
    )
}

#[cfg(test)]
mod tests;
