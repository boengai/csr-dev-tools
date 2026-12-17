//! The viewport transform and zoom (`pointToRendererPoint`,
//! `rendererPointToPoint`, and d3-zoom's `scaleTo` and `scaleBy` as xyflow
//! configures them).

use super::types::{Point, Size, Viewport};

/// The scale extent of the canvas (`minZoom` and `maxZoom` of React Flow).
pub const MIN_ZOOM: f64 = 0.5;
pub const MAX_ZOOM: f64 = 2.0;
/// What the toolbar's zoom in multiplies the scale by (and zoom out divides by).
pub const ZOOM_STEP: f64 = 1.2;

impl Viewport {
    /// A point of the screen, in the pane's units, as a point of the flow
    /// (`pointToRendererPoint`).
    #[must_use]
    pub fn to_flow(&self, point: Point) -> Point {
        Point {
            x: (point.x - self.x) / self.zoom,
            y: (point.y - self.y) / self.zoom,
        }
    }

    /// A point of the flow as a point of the screen (`rendererPointToPoint`).
    #[must_use]
    pub fn to_screen(&self, point: Point) -> Point {
        Point {
            x: point.x * self.zoom + self.x,
            y: point.y * self.zoom + self.y,
        }
    }

    /// The viewport with the scale `zoom`, kept inside `MIN_ZOOM..=MAX_ZOOM`,
    /// where the flow point under `around` stays under it (d3-zoom `scaleTo`).
    #[must_use]
    pub fn scale_to(&self, zoom: f64, around: Point) -> Self {
        let fixed = self.to_flow(around);
        let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        Self {
            x: around.x - fixed.x * zoom,
            y: around.y - fixed.y * zoom,
            zoom,
        }
    }

    /// The viewport with the scale times `factor` (d3-zoom `scaleBy`).
    #[must_use]
    pub fn scale_by(&self, factor: f64, around: Point) -> Self {
        self.scale_to(self.zoom * factor, around)
    }

    /// The toolbar's zoom in: `ZOOM_STEP` times the scale, about the middle
    /// of a pane of `pane`.
    #[must_use]
    pub fn zoom_in(&self, pane: Size) -> Self {
        self.scale_by(ZOOM_STEP, center(pane))
    }

    /// The toolbar's zoom out: the scale over `ZOOM_STEP`.
    #[must_use]
    pub fn zoom_out(&self, pane: Size) -> Self {
        self.scale_by(1.0 / ZOOM_STEP, center(pane))
    }

    /// Whether zoom in is off, as the toolbar's button is (`maxZoomReached`).
    #[must_use]
    pub fn at_max_zoom(&self) -> bool {
        self.zoom >= MAX_ZOOM
    }

    /// Whether zoom out is off (`minZoomReached`).
    #[must_use]
    pub fn at_min_zoom(&self) -> bool {
        self.zoom <= MIN_ZOOM
    }
}

fn center(pane: Size) -> Point {
    Point {
        x: pane.width / 2.0,
        y: pane.height / 2.0,
    }
}
