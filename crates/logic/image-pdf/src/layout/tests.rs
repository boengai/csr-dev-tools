use super::*;

fn frame(x: f32, y: f32, width: f32, height: f32) -> Frame {
    Frame {
        x,
        y,
        width,
        height,
    }
}

fn close(a: Frame, b: Frame) -> bool {
    [
        (a.x, b.x),
        (a.y, b.y),
        (a.width, b.width),
        (a.height, b.height),
    ]
    .into_iter()
    .all(|(a, b)| (a - b).abs() < 0.001)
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

#[test]
fn a_wide_image_takes_the_width_and_is_centred_down() {
    let cell = frame(36.0, 36.0, 523.0, 770.0);
    let place = contain(400, 200, cell);
    assert!(close(place, frame(36.0, 290.25, 523.0, 261.5)), "{place:?}");
}

#[test]
fn a_tall_image_takes_the_height_and_is_centred_across() {
    let cell = frame(36.0, 36.0, 523.0, 770.0);
    let place = contain(100, 300, cell);
    let width = 770.0 / 3.0;
    let expected = frame(36.0 + (523.0 - width) / 2.0, 36.0, width, 770.0);
    assert!(close(place, expected), "{place:?}");
}

#[test]
fn an_image_of_the_cells_shape_fills_it() {
    let cell = frame(10.0, 20.0, 100.0, 200.0);
    assert!(close(contain(1, 2, cell), cell));
}

#[test]
fn a_small_image_is_made_larger() {
    let place = contain(2, 2, frame(0.0, 0.0, 100.0, 200.0));
    assert!(close(place, frame(0.0, 50.0, 100.0, 100.0)), "{place:?}");
}
