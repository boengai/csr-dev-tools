//! `readImagePixels` in `src/utils/canvas.ts` without the canvas: a whole image
//! read tile by tile, then prepared for resampling.

use std::fmt;

use crate::num::{TooLarge, filled};
use crate::pixels::{PreparedPixels, RgbaPixels, Size, byte_len};
use crate::plan::{TILE_SIDE, Tile, tiles};
use crate::resample::prepare;

/// Why an image could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError<E> {
    /// The image has no pixels. React throws `Cannot read an empty image`.
    Empty,
    /// The image's pixels do not fit in memory addressing.
    TooLarge,
    /// A tile came back with other than `width * height * 4` bytes.
    TileSize(Tile),
    /// The tile reader failed.
    Tile(E),
}

impl<E: fmt::Display> fmt::Display for ReadError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("Cannot read an empty image"),
            Self::TooLarge => f.write_str("The image is too large to read"),
            Self::TileSize(tile) => write!(
                f,
                "The {}x{} tile at ({}, {}) did not hold its pixels",
                tile.width, tile.height, tile.x, tile.y
            ),
            Self::Tile(error) => error.fmt(f),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for ReadError<E> {}

/// Reads an image of size `natural` through `read_tile`, which gives the
/// straight-alpha RGBA bytes of the tile it is asked for (draw the whole image
/// 1:1, offset so the tile lands on a scratch canvas, then `getImageData`).
/// Tiles come from [`plan_read_tiles`]: an image up to 4096 × 4096 is one.
///
/// The result is premultiplied in place unless opaque, so the caller holds
/// one full-size copy of the image, not two.
pub fn read_image_pixels<E>(
    natural: Size,
    mut read_tile: impl FnMut(Tile) -> Result<Vec<u8>, E>,
) -> Result<PreparedPixels, ReadError<E>> {
    if natural.width == 0 || natural.height == 0 {
        return Err(ReadError::Empty);
    }
    // Before any tile is read or copied.
    let len = byte_len(natural.width, natural.height).ok_or(ReadError::TooLarge)?;
    let width = natural.width as usize;
    let mut read = |tile: Tile| {
        let rgba = read_tile(tile).map_err(ReadError::Tile)?;
        let expected = tile.width as usize * tile.height as usize * 4;
        if rgba.len() == expected {
            Ok(rgba)
        } else {
            Err(ReadError::TileSize(tile))
        }
    };

    let rgba = if natural.width <= TILE_SIDE && natural.height <= TILE_SIDE {
        read(Tile {
            x: 0,
            y: 0,
            width: natural.width,
            height: natural.height,
        })?
    } else {
        let mut rgba = filled(len, 0_u8).map_err(|TooLarge| ReadError::TooLarge)?;
        for tile in tiles(natural) {
            let pixels = read(tile)?;
            let row_bytes = tile.width as usize * 4;
            for (row, source) in pixels.chunks_exact(row_bytes).enumerate() {
                let start = ((tile.y as usize + row) * width + tile.x as usize) * 4;
                rgba[start..start + row_bytes].copy_from_slice(source);
            }
        }
        rgba
    };
    Ok(prepare(RgbaPixels::from_grid(
        width,
        natural.height as usize,
        rgba,
    )))
}
