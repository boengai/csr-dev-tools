//! The drag of a table, and the `MiniMap`'s drag and mask.

use logic_diagram::Position;
use logic_diagram::canvas::{dragged_to, minimap_drag, minimap_mask, past_drag_threshold};
use logic_diagram::geometry::{MiniMap, Point, Rect, Viewport};

fn at(x: f64, y: f64) -> Point {
    Point { x, y }
}

#[test]
fn a_press_drags_once_it_moves_more_than_a_pixel() {
    let from = at(10.0, 10.0);
    for to in [from, at(11.0, 10.0), at(10.0, 9.0), at(10.5, 10.5)] {
        assert!(!past_drag_threshold(from, to), "{to:?}");
    }
    for to in [at(11.1, 10.0), at(10.0, 8.9), at(10.8, 10.8)] {
        assert!(past_drag_threshold(from, to), "{to:?}");
    }
}

#[test]
fn a_dragged_table_keeps_its_place_under_the_pointer() {
    let viewport = Viewport {
        x: 10.0,
        y: 20.0,
        zoom: 2.0,
    };
    assert_eq!(
        dragged_to(viewport, at(110.0, 220.0), at(5.0, 7.0)),
        Position { x: 45.0, y: 93.0 }
    );
}

#[test]
fn the_minimap_drags_the_view_the_other_way() {
    let view = |zoom| Viewport {
        x: 10.0,
        y: 20.0,
        zoom,
    };
    assert_eq!(
        minimap_drag(view(0.5), 4.0, -6.0, 3.0),
        Viewport {
            x: 4.0,
            y: 29.0,
            zoom: 0.5
        }
    );
    assert_eq!(
        minimap_drag(view(2.0), 4.0, -6.0, 3.0),
        Viewport {
            x: -14.0,
            y: 56.0,
            zoom: 2.0
        }
    );
}

#[test]
fn the_mask_covers_the_view_box_and_its_margin_but_not_the_view() {
    let rect = |x, y, width, height| Rect {
        x,
        y,
        width,
        height,
    };
    let map = MiniMap {
        view: rect(1.0, 2.0, 3.0, 4.0),
        bounds: rect(0.0, 0.0, 0.0, 0.0),
        view_scale: 2.0,
        view_box: rect(10.0, 20.0, 30.0, 40.0),
    };
    assert_eq!(minimap_mask(&map), "M0,10h50v60h-50z M1,2h3v4h-3z");
}
