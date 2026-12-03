//! The colours picked, newest first, and the most it keeps.

use crate::PickedColor;

/// `slice(0, 10)`: the palette keeps this many colours.
pub const PALETTE_LIMIT: usize = 10;

/// A colour picked, with the number that tells it from every other the
/// palette has held (`main`'s `_id`), which keys it on the page: clicking one
/// colour twice makes two entries that are equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swatch {
    pub id: u32,
    pub color: PickedColor,
}

/// The colours picked since the image was added or the palette cleared.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Palette {
    swatches: Vec<Swatch>,
    next_id: u32,
}

impl Palette {
    /// The swatches, newest first.
    pub fn swatches(&self) -> &[Swatch] {
        &self.swatches
    }

    pub fn len(&self) -> usize {
        self.swatches.len()
    }

    pub fn is_empty(&self) -> bool {
        self.swatches.is_empty()
    }

    /// A pick: the colour goes first, and the eleventh is dropped.
    pub fn pick(&mut self, color: PickedColor) {
        self.swatches.insert(
            0,
            Swatch {
                id: self.next_id,
                color,
            },
        );
        self.swatches.truncate(PALETTE_LIMIT);
        self.next_id = self.next_id.wrapping_add(1);
    }

    /// Clear Palette, and a new image: no colours. The numbers go on from where
    /// they were, as `main`'s counter does, so a swatch is never mistaken for
    /// one that was cleared.
    pub fn clear(&mut self) {
        self.swatches.clear();
    }
}
