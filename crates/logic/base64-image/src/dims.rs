//! The size of an image from its header, as the browser reads it to load the
//! image: before a pixel is decoded, so no size the header claims is allocated.

use crate::{raster, svg};

/// What an `<img>` reports as `naturalWidth` and `naturalHeight` for `bytes`
/// that a data URI types as SVG (`svg`) or as anything else, or `None` where it
/// would not load. A browser takes an SVG by its type and any other image by its
/// first bytes, whatever the type says.
pub fn dimensions(bytes: &[u8], svg: bool) -> Option<(u32, u32)> {
    if svg {
        svg::dimensions(bytes)
    } else {
        raster::dimensions(bytes)
    }
}
