#![expect(
    clippy::cast_precision_loss,
    reason = "a test picture's sides are a few hundred pixels"
)]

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

/// Where the matrix puts the point `(x, y)` of the stored image.
fn map(m: Matrix, x: f32, y: f32) -> (f32, f32) {
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}

/// The corner of `frame` a point is nearest, by which side of its middle it is.
fn corner(frame: Frame, (x, y): (f32, f32)) -> &'static str {
    match (
        y < frame.y + frame.height / 2.0,
        x < frame.x + frame.width / 2.0,
    ) {
        (true, true) => "tl",
        (true, false) => "tr",
        (false, true) => "bl",
        (false, false) => "br",
    }
}

/// Where the stored top left and top right pixels are shown when the browser
/// draws the picture with its orientation, per orientation 1 to 8.
const SHOWN: [(&str, &str); 8] = [
    ("tl", "tr"),
    ("tr", "tl"),
    ("br", "bl"),
    ("bl", "br"),
    ("tl", "bl"),
    ("tr", "br"),
    ("br", "tr"),
    ("bl", "tl"),
];

const TURNS: [Rotation; 4] = [
    Rotation::None,
    Rotation::Quarter,
    Rotation::Half,
    Rotation::ThreeQuarters,
];

fn turned(corner: &str, quarters: usize) -> &'static str {
    let ring = ["tl", "tr", "br", "bl"];
    ring[(ring.iter().position(|c| *c == corner).unwrap() + quarters) % 4]
}

const CELL: Frame = Frame {
    x: 36.0,
    y: 100.0,
    width: 200.0,
    height: 300.0,
};

#[test]
fn each_orientation_and_turn_puts_the_stored_corners_where_the_viewer_shows_them() {
    let (w, h) = (120_u32, 60_u32);
    for (index, (top_left, top_right)) in SHOWN.into_iter().enumerate() {
        let orientation = u8::try_from(index + 1).unwrap();
        for (quarters, turn) in TURNS.into_iter().enumerate() {
            let m = matrix((w, h), orientation, turn, CELL);
            // The picture is shown this size: stood up by the orientation, then
            // by the turn.
            let stood = (orientation >= 5) != (quarters % 2 == 1);
            let shown = if stood { (h, w) } else { (w, h) };
            let frame = contain(shown.0, shown.1, CELL);
            let at = |x: f32, y: f32| corner(frame, map(m, x, y));
            let what = format!("orientation {orientation}, {quarters} quarters");
            assert_eq!(at(0.0, 0.0), turned(top_left, quarters), "{what}");
            assert_eq!(at(w as f32, 0.0), turned(top_right, quarters), "{what}");
        }
    }
}

#[test]
fn the_picture_fills_the_frame_it_is_contained_in_exactly() {
    let (w, h) = (120_u32, 60_u32);
    for orientation in 1..=8 {
        for (quarters, turn) in TURNS.into_iter().enumerate() {
            let m = matrix((w, h), orientation, turn, CELL);
            let stood = (orientation >= 5) != (quarters % 2 == 1);
            let shown = if stood { (h, w) } else { (w, h) };
            let frame = contain(shown.0, shown.1, CELL);
            let points = [
                (0.0, 0.0),
                (w as f32, 0.0),
                (0.0, h as f32),
                (w as f32, h as f32),
            ]
            .map(|(x, y)| map(m, x, y));
            let min_x = points.iter().map(|p| p.0).fold(f32::MAX, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::MIN, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::MAX, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::MIN, f32::max);
            let found = frame_of(min_x, min_y, max_x - min_x, max_y - min_y);
            assert!(
                close(found, frame),
                "{orientation} {quarters}: {found:?} {frame:?}"
            );
        }
    }
}

fn frame_of(x: f32, y: f32, width: f32, height: f32) -> Frame {
    frame(x, y, width, height)
}

#[test]
fn a_turned_picture_is_contained_by_its_turned_size() {
    // 120 by 60 in a 200 by 300 cell: upright it takes the width; on its side
    // it is 60 by 120 and takes the height, 300 / 120 of the stored width.
    let upright = matrix((120, 60), 1, Rotation::None, CELL);
    assert!((upright[0] - 200.0 / 120.0).abs() < 1e-4, "{upright:?}");
    let on_its_side = matrix((120, 60), 1, Rotation::Quarter, CELL);
    assert!((on_its_side[1].abs() - 2.5).abs() < 1e-4, "{on_its_side:?}");
    let by_exif = matrix((120, 60), 6, Rotation::None, CELL);
    assert!((by_exif[1].abs() - 2.5).abs() < 1e-4, "{by_exif:?}");
    // The two together stand it up again.
    let both = matrix((120, 60), 6, Rotation::Quarter, CELL);
    assert!((both[0].abs() - 200.0 / 120.0).abs() < 1e-4, "{both:?}");
}

#[test]
fn a_square_cell_is_filled_by_a_square_picture_in_any_turn() {
    let cell = frame(0.0, 0.0, 50.0, 50.0);
    for turn in TURNS {
        let m = matrix((10, 10), 1, turn, cell);
        assert!((m[0].abs() + m[1].abs() - 5.0).abs() < 1e-4, "{m:?}");
    }
}
