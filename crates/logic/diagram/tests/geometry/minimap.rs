//! The `MiniMap`'s view box, against the `svg` that `MiniMap` renders.

use logic_diagram::geometry::{
    FIT_PADDING, MINIMAP_HEIGHT, MINIMAP_WIDTH, Rect, Size, Viewport, fit_view, minimap,
};

use crate::corpus::corpus;

#[test]
fn the_view_box_is_the_one_the_minimap_renders() {
    let rows = corpus().minimap;
    assert!(rows.len() >= 60);
    let (mut fitted, mut empty, mut panned_empty) = (0, 0, 0);
    for row in rows {
        let nodes: Vec<Rect> = row.nodes.iter().map(crate::corpus::Rect::get).collect();
        let pane = Size {
            width: row.pane[0],
            height: row.pane[1],
        };
        let viewport = if row.fit_view {
            fit_view(&nodes, pane, FIT_PADDING).unwrap_or_default_viewport()
        } else {
            Viewport {
                x: row.viewport[0],
                y: row.viewport[1],
                zoom: row.viewport[2],
            }
        };
        let element = row.element.map_or(
            Size {
                width: MINIMAP_WIDTH,
                height: MINIMAP_HEIGHT,
            },
            |size| Size {
                width: size[0],
                height: size[1],
            },
        );
        let got = minimap(&nodes, viewport, pane, element).view_box;
        assert_eq!(
            [got.x, got.y, got.width, got.height],
            row.view_box,
            "{} nodes, fit {}",
            nodes.len(),
            row.fit_view
        );
        fitted += usize::from(row.fit_view && !nodes.is_empty());
        empty += usize::from(nodes.is_empty());
        panned_empty += usize::from(nodes.is_empty() && !row.fit_view && row.viewport[0] != 0.0);
    }
    assert!(fitted > 15 && empty > 2 && panned_empty > 0);
}

trait OrDefault {
    fn unwrap_or_default_viewport(self) -> Viewport;
}

impl OrDefault for Option<Viewport> {
    fn unwrap_or_default_viewport(self) -> Viewport {
        self.unwrap_or_default()
    }
}

#[test]
fn a_view_scale_that_is_not_a_number_stays_one_whichever_side_it_comes_from() {
    // Math.max of 0 / 0 and anything is NaN; Rust's `f64::max` would answer the other.
    let nothing = Viewport {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };
    let wide = |width: f64, height: f64| Size { width, height };
    let across = minimap(&[], nothing, wide(0.0, 100.0), wide(0.0, 100.0));
    assert!(across.view_scale.is_nan());
    let down = minimap(&[], nothing, wide(100.0, 0.0), wide(100.0, 0.0));
    assert!(down.view_scale.is_nan());
}
