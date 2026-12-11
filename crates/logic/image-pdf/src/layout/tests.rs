use super::*;

fn frame(x: f32, y: f32, width: f32, height: f32) -> Frame {
    Frame {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn one_per_page_is_the_page_less_its_margin() {
    assert_eq!(
        Layout::OnePerPage.cells(),
        [frame(36.0, 36.0, 523.0, 770.0)]
    );
}

#[test]
fn the_grid_is_two_by_two_in_reading_order() {
    // `main`'s CELL_W, CELL_H and GAP, with its y turned to count down.
    assert_eq!(
        Layout::Grid.cells(),
        [
            frame(36.0, 36.0, 252.5, 376.0),
            frame(306.5, 36.0, 252.5, 376.0),
            frame(36.0, 430.0, 252.5, 376.0),
            frame(306.5, 430.0, 252.5, 376.0),
        ]
    );
}
