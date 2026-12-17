//! The grid a set of tables is laid out on (`src/diagram/layout.ts`).

use crate::schema::Position;

const COLUMNS: usize = 3;
const HORIZONTAL_SPACING: f64 = 600.0;
const VERTICAL_SPACING: f64 = 550.0;

/// `gridLayoutPositions`: `count` positions, three to a row, 600 apart across
/// and 550 down.
pub fn grid_positions(count: usize) -> Vec<Position> {
    (0..count)
        .map(|index| Position {
            x: f64::from(u32::try_from(index % COLUMNS).unwrap_or(0)) * HORIZONTAL_SPACING,
            y: f64::from(u32::try_from(index / COLUMNS).unwrap_or(u32::MAX)) * VERTICAL_SPACING,
        })
        .collect()
}
