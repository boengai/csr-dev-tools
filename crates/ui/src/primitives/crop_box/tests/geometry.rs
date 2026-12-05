//! The arithmetic, checked against what `react-image-crop` 11.1.2 does for the
//! same input (each expected value was read from its code, step by step).

use super::super::geometry::{
    Arrow, Crop, Drag, Grab, Handle, Limits, Size, nudged, resized_by_key,
};

const IMAGE: Size = Size {
    width: 200.0,
    height: 100.0,
};

fn limits(aspect: Option<f64>) -> Limits {
    Limits {
        image: IMAGE,
        aspect,
        min_width: 10.0,
        min_height: 10.0,
    }
}

fn crop(x: f64, y: f64, width: f64, height: f64) -> Crop {
    Crop {
        x,
        y,
        width,
        height,
    }
}

const MIDDLE: Crop = Crop {
    x: 50.0,
    y: 20.0,
    width: 100.0,
    height: 60.0,
};

#[test]
fn dragging_the_crop_moves_it_by_the_pointer_and_holds_it_inside_the_image() {
    let drag = Drag::begin((60.0, 30.0), MIDDLE, Grab::Move);
    assert_eq!(
        drag.crop_at((70.0, 25.0), MIDDLE, &limits(None)),
        crop(60.0, 15.0, 100.0, 60.0)
    );
    assert_eq!(
        drag.crop_at((500.0, 500.0), MIDDLE, &limits(None)),
        crop(100.0, 40.0, 100.0, 60.0)
    );
    assert_eq!(
        drag.crop_at((-500.0, -500.0), MIDDLE, &limits(None)),
        crop(0.0, 0.0, 100.0, 60.0)
    );
}

#[test]
fn drawing_a_new_crop_grows_from_where_the_pointer_went_down() {
    let drag = Drag::begin((40.0, 30.0), Crop::default(), Grab::Draw);
    let free = limits(None);
    assert_eq!(
        drag.crop_at((90.0, 70.0), Crop::default(), &free),
        crop(40.0, 30.0, 50.0, 40.0)
    );
    // Towards the top left, the crop grows the other way.
    assert_eq!(
        drag.crop_at((10.0, 5.0), Crop::default(), &free),
        crop(10.0, 5.0, 30.0, 25.0)
    );
    assert_eq!(
        drag.crop_at((90.0, 5.0), Crop::default(), &free),
        crop(40.0, 5.0, 50.0, 25.0)
    );
    assert_eq!(
        drag.crop_at((10.0, 70.0), Crop::default(), &free),
        crop(10.0, 30.0, 30.0, 40.0)
    );
}

#[test]
fn a_crop_drawn_with_the_pointer_beyond_the_image_stops_at_its_edge() {
    let drag = Drag::begin((40.0, 30.0), Crop::default(), Grab::Draw);
    assert_eq!(
        drag.crop_at((900.0, 900.0), Crop::default(), &limits(None)),
        crop(40.0, 30.0, 160.0, 70.0)
    );
    assert_eq!(
        drag.crop_at((-900.0, -900.0), Crop::default(), &limits(None)),
        crop(0.0, 0.0, 40.0, 30.0)
    );
}

#[test]
fn a_crop_is_never_drawn_smaller_than_the_minimum() {
    let drag = Drag::begin((40.0, 30.0), Crop::default(), Grab::Draw);
    let drawn = drag.crop_at((42.0, 31.0), Crop::default(), &limits(None));
    assert_eq!((drawn.width, drawn.height), (10.0, 10.0));
    let west = drag.crop_at((38.0, 31.0), Crop::default(), &limits(None));
    assert_eq!((west.x, west.width), (30.0, 10.0));
}

#[test]
fn a_corner_handle_moves_its_corner_and_keeps_the_opposite_one() {
    let drag = Drag::begin((150.0, 80.0), MIDDLE, Grab::Handle(Handle::Se));
    assert_eq!(
        drag.crop_at((170.0, 90.0), MIDDLE, &limits(None)),
        crop(50.0, 20.0, 120.0, 70.0)
    );
    let drag = Drag::begin((50.0, 20.0), MIDDLE, Grab::Handle(Handle::Nw));
    assert_eq!(
        drag.crop_at((40.0, 10.0), MIDDLE, &limits(None)),
        crop(40.0, 10.0, 110.0, 70.0)
    );
}

#[test]
fn the_pointers_offset_from_the_corner_is_kept() {
    // Down 3 px inside the south east corner: the corner is not pulled under it.
    let drag = Drag::begin((147.0, 77.0), MIDDLE, Grab::Handle(Handle::Se));
    assert_eq!(
        drag.crop_at((147.0, 77.0), MIDDLE, &limits(None)),
        MIDDLE,
        "no move, no change"
    );
    assert_eq!(
        drag.crop_at((157.0, 87.0), MIDDLE, &limits(None)),
        crop(50.0, 20.0, 110.0, 70.0)
    );
}

#[test]
fn a_side_handle_moves_one_side_only() {
    let east = Drag::begin((150.0, 50.0), MIDDLE, Grab::Handle(Handle::E));
    assert_eq!(
        east.crop_at((170.0, 70.0), MIDDLE, &limits(None)),
        crop(50.0, 20.0, 120.0, 60.0)
    );
    let north = Drag::begin((100.0, 20.0), MIDDLE, Grab::Handle(Handle::N));
    assert_eq!(
        north.crop_at((120.0, 5.0), MIDDLE, &limits(None)),
        crop(50.0, 5.0, 100.0, 75.0)
    );
    let west = Drag::begin((50.0, 50.0), MIDDLE, Grab::Handle(Handle::W));
    assert_eq!(
        west.crop_at((30.0, 50.0), MIDDLE, &limits(None)),
        crop(30.0, 20.0, 120.0, 60.0)
    );
    let south = Drag::begin((100.0, 80.0), MIDDLE, Grab::Handle(Handle::S));
    assert_eq!(
        south.crop_at((100.0, 95.0), MIDDLE, &limits(None)),
        crop(50.0, 20.0, 100.0, 75.0)
    );
}

#[test]
fn a_handle_cannot_cross_the_opposite_side_below_the_minimum() {
    let west = Drag::begin((50.0, 50.0), MIDDLE, Grab::Handle(Handle::W));
    let held = west.crop_at((400.0, 50.0), MIDDLE, &limits(None));
    assert_eq!((held.x, held.width), (140.0, 10.0));
}

#[test]
fn a_fixed_aspect_is_kept_while_a_corner_is_dragged() {
    let wide = Some(2.0);
    let first = crop(50.0, 20.0, 100.0, 50.0);
    let drag = Drag::begin((150.0, 70.0), first, Grab::Handle(Handle::Se));
    let held = drag.crop_at((170.0, 75.0), first, &limits(wide));
    assert_eq!(held, crop(50.0, 20.0, 120.0, 60.0));
    // At the bottom of the image the height stops it and the width follows.
    let held = drag.crop_at((190.0, 400.0), first, &limits(wide));
    assert_eq!(held, crop(50.0, 20.0, 140.0, 70.0));
    assert!((held.width / held.height - 2.0).abs() < 1e-9);
}

#[test]
fn a_tall_aspect_is_kept_too() {
    let tall = Some(0.5);
    let first = crop(50.0, 20.0, 40.0, 80.0);
    let drag = Drag::begin((90.0, 100.0), first, Grab::Handle(Handle::Se));
    let held = drag.crop_at((110.0, 100.0), first, &limits(tall));
    assert!((held.width / held.height - 0.5).abs() < 1e-9, "{held:?}");
    assert!(held.y + held.height <= IMAGE.height + 1e-9, "{held:?}");
}

#[test]
fn the_minimum_of_a_fixed_aspect_agrees_in_both_directions() {
    let at = |aspect| limits(Some(aspect)).minimum();
    assert_eq!(at(2.0), (10.0, 5.0));
    assert_eq!(at(0.5), (5.0, 10.0));
    assert_eq!(limits(None).minimum(), (10.0, 10.0));
    let big = Limits {
        min_width: 500.0,
        min_height: 500.0,
        ..limits(None)
    };
    assert_eq!(big.minimum(), (200.0, 100.0), "no more than the image");
    let none = Limits {
        min_width: 0.0,
        min_height: 0.0,
        ..limits(Some(2.0))
    };
    assert_eq!(none.minimum(), (0.0, 0.0));
}

#[test]
fn arrow_keys_move_the_crop_by_the_step_and_hold_it_inside_the_image() {
    assert_eq!(
        nudged(MIDDLE, Arrow::Left, 1.0, IMAGE),
        crop(49.0, 20.0, 100.0, 60.0)
    );
    assert_eq!(
        nudged(MIDDLE, Arrow::Right, 10.0, IMAGE),
        crop(60.0, 20.0, 100.0, 60.0)
    );
    assert_eq!(
        nudged(MIDDLE, Arrow::Up, 100.0, IMAGE),
        crop(50.0, 0.0, 100.0, 60.0)
    );
    assert_eq!(
        nudged(MIDDLE, Arrow::Down, 100.0, IMAGE),
        crop(50.0, 40.0, 100.0, 60.0)
    );
    assert_eq!(
        nudged(MIDDLE, Arrow::Right, 100.0, IMAGE),
        crop(100.0, 20.0, 100.0, 60.0)
    );
}

#[test]
fn a_side_handle_answers_only_the_keys_that_move_its_side() {
    let free = limits(None);
    let key = |ord, arrow| resized_by_key(MIDDLE, ord, arrow, 1.0, &free);
    assert_eq!(key(Handle::E, Arrow::Right), crop(50.0, 20.0, 101.0, 60.0));
    assert_eq!(key(Handle::E, Arrow::Left), crop(50.0, 20.0, 99.0, 60.0));
    assert_eq!(key(Handle::E, Arrow::Up), MIDDLE);
    assert_eq!(key(Handle::W, Arrow::Left), crop(49.0, 20.0, 101.0, 60.0));
    assert_eq!(key(Handle::W, Arrow::Right), crop(51.0, 20.0, 99.0, 60.0));
    assert_eq!(key(Handle::N, Arrow::Up), crop(50.0, 19.0, 100.0, 61.0));
    assert_eq!(key(Handle::N, Arrow::Down), crop(50.0, 21.0, 100.0, 59.0));
    assert_eq!(key(Handle::S, Arrow::Down), crop(50.0, 20.0, 100.0, 61.0));
    assert_eq!(key(Handle::S, Arrow::Up), crop(50.0, 20.0, 100.0, 59.0));
    assert_eq!(key(Handle::N, Arrow::Left), MIDDLE);
}

#[test]
fn a_corner_handle_moves_both_of_its_sides_by_one_key() {
    let free = limits(None);
    let key = |ord, arrow| resized_by_key(MIDDLE, ord, arrow, 5.0, &free);
    assert_eq!(key(Handle::Se, Arrow::Right), crop(50.0, 20.0, 105.0, 65.0));
    assert_eq!(key(Handle::Se, Arrow::Down), crop(50.0, 20.0, 105.0, 65.0));
    assert_eq!(key(Handle::Se, Arrow::Left), crop(50.0, 20.0, 95.0, 55.0));
    assert_eq!(key(Handle::Se, Arrow::Up), crop(50.0, 20.0, 95.0, 55.0));
    assert_eq!(key(Handle::Nw, Arrow::Left), crop(45.0, 15.0, 105.0, 65.0));
    assert_eq!(key(Handle::Nw, Arrow::Up), crop(45.0, 15.0, 105.0, 65.0));
    assert_eq!(key(Handle::Nw, Arrow::Right), crop(55.0, 25.0, 95.0, 55.0));
    assert_eq!(key(Handle::Ne, Arrow::Up), crop(50.0, 15.0, 105.0, 65.0));
    assert_eq!(key(Handle::Ne, Arrow::Down), crop(50.0, 25.0, 95.0, 55.0));
    assert_eq!(key(Handle::Sw, Arrow::Left), crop(45.0, 20.0, 105.0, 65.0));
    assert_eq!(key(Handle::Sw, Arrow::Down), crop(45.0, 20.0, 105.0, 65.0));
    assert_eq!(key(Handle::Sw, Arrow::Up), crop(55.0, 20.0, 95.0, 55.0));
}

#[test]
fn a_key_on_a_handle_cannot_grow_the_crop_out_of_the_image_or_shrink_it_past_the_minimum() {
    let free = limits(None);
    let edge = crop(100.0, 40.0, 100.0, 60.0);
    let grown = resized_by_key(edge, Handle::Se, Arrow::Right, 50.0, &free);
    assert_eq!(grown, edge, "already at the corner of the image");
    let small = crop(50.0, 20.0, 12.0, 12.0);
    let shrunk = resized_by_key(small, Handle::Se, Arrow::Left, 100.0, &free);
    assert_eq!((shrunk.width, shrunk.height), (10.0, 10.0));
}

#[test]
fn a_key_on_a_handle_keeps_a_fixed_aspect() {
    let wide = limits(Some(2.0));
    let first = crop(50.0, 20.0, 100.0, 50.0);
    let grown = resized_by_key(first, Handle::Se, Arrow::Right, 10.0, &wide);
    assert!((grown.width / grown.height - 2.0).abs() < 1e-9, "{grown:?}");
    assert!(grown.width >= 100.0, "{grown:?}");
}

#[test]
fn only_the_corners_are_corners() {
    let corners = Handle::ALL.iter().filter(|ord| ord.is_corner()).count();
    assert_eq!((Handle::ALL.len(), corners), (8, 4));
}
