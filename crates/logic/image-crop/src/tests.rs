use super::*;

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn region(x: i64, y: i64, width: i64, height: i64) -> Region {
    Region {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn the_presets_are_main_s_five_in_its_order() {
    let labels = Aspect::ALL.map(Aspect::label);
    assert_eq!(labels, ["Free", "16:9", "4:3", "1:1", "3:2"]);
    assert_eq!(Aspect::default(), Aspect::Free);
    assert_eq!(Aspect::Free.ratio(), None);
    assert_eq!(Aspect::Wide.ratio(), Some(16.0 / 9.0));
    assert_eq!(Aspect::Standard.ratio(), Some(4.0 / 3.0));
    assert_eq!(Aspect::Square.ratio(), Some(1.0));
    assert_eq!(Aspect::Photo.ratio(), Some(3.0 / 2.0));
}

#[test]
fn javascript_rounds_a_half_up() {
    assert_eq!(round(2.5), 3.0);
    assert_eq!(round(-2.5), -2.0);
    assert_eq!(round(2.4), 2.0);
    assert_eq!(round(-0.4), 0.0);
}

#[test]
fn the_default_crop_is_eighty_percent_centred() {
    assert_eq!(default_crop(500, 400, None), rect(50.0, 40.0, 400.0, 320.0));
    assert_eq!(default_crop(0, 0, None), rect(0.0, 0.0, 0.0, 0.0));
}

#[test]
fn the_default_crop_of_a_shape_is_the_largest_that_fits() {
    // 80% of the width is 400 wide, and a square of it is 400 high: the whole height.
    assert_eq!(
        default_crop(500, 400, Some(1.0)),
        rect(50.0, 0.0, 400.0, 400.0)
    );
    // Wider than the image is tall: the height is the limit.
    assert_eq!(
        default_crop(400, 100, Some(1.0)),
        rect(150.0, 0.0, 100.0, 100.0)
    );
    assert_eq!(
        default_crop(400, 300, Some(16.0 / 9.0)),
        rect(40.0, 60.0, 320.0, 180.0)
    );
}

#[test]
fn a_crop_is_scaled_to_the_files_own_pixels() {
    let scaled = scale_to_natural(rect(10.0, 20.0, 100.0, 50.0), (500, 400), (1000, 800));
    assert_eq!(scaled, region(20, 40, 200, 100));
    let rounded = scale_to_natural(rect(10.0, 10.0, 33.0, 33.0), (100, 100), (300, 300));
    assert_eq!(rounded, region(30, 30, 99, 99));
    let odd = scale_to_natural(rect(1.0, 1.0, 3.0, 3.0), (3, 3), (4, 4));
    assert_eq!(odd, region(1, 1, 4, 4), "1.33 rounds to 1, 4 to 4");
}

#[test]
fn an_image_shown_at_no_size_has_an_empty_crop() {
    let nothing = region(0, 0, 0, 0);
    assert_eq!(
        scale_to_natural(rect(1.0, 1.0, 1.0, 1.0), (0, 5), (9, 9)),
        nothing
    );
    assert_eq!(
        scale_to_natural(rect(1.0, 1.0, 1.0, 1.0), (5, 0), (9, 9)),
        nothing
    );
}

#[test]
fn a_region_is_held_inside_the_image_and_a_pixel_big() {
    assert_eq!(
        clamp_region(region(5, 6, 20, 30), 100, 100),
        region(5, 6, 20, 30)
    );
    assert_eq!(
        clamp_region(region(-5, -6, 20, 30), 100, 100),
        region(0, 0, 20, 30)
    );
    assert_eq!(
        clamp_region(region(90, 95, 50, 50), 100, 100),
        region(90, 95, 10, 5)
    );
    assert_eq!(
        clamp_region(region(500, 500, 5, 5), 100, 100),
        region(99, 99, 1, 1)
    );
    assert_eq!(
        clamp_region(region(0, 0, 0, -3), 100, 100),
        region(0, 0, 1, 1)
    );
    assert_eq!(clamp_region(region(0, 0, 5, 5), 1, 1), region(0, 0, 1, 1));
}

#[test]
fn a_crop_of_too_many_pixels_is_refused() {
    assert!(region(0, 0, 8192, 8192).within_limit());
    assert!(!region(0, 0, 8193, 8192).within_limit());
    assert!(!region(0, 0, i64::MAX, i64::MAX).within_limit());
    assert!(!region(0, 0, -1, 5).within_limit());
}

#[test]
fn the_download_is_named_as_main_names_it() {
    assert_eq!(download_name("photo.png"), "cropped-photo.png");
    assert_eq!(download_name("my.photo.JPG"), "cropped-my.photo.JPG");
    assert_eq!(download_name("photo"), "cropped-photo.photo");
    assert_eq!(download_name("photo."), "cropped-photo..png");
    assert_eq!(download_name(".png"), "cropped-.png");
    assert_eq!(download_name(""), "cropped-.png");
    assert_eq!(download_name("a b.webp"), "cropped-a b.webp");
}

#[test]
fn a_file_with_no_type_is_saved_as_a_png() {
    assert_eq!(output_format(""), "image/png");
    assert_eq!(output_format("image/webp"), "image/webp");
}

const VIEW: View = View {
    display: (500, 400),
    natural: (1000, 800),
};

#[test]
fn before_the_image_is_shown_a_preset_is_only_kept() {
    let mut state = CropState::default();
    state.choose(Aspect::Square);
    assert_eq!(state.aspect, Aspect::Square);
    assert_eq!((state.view, state.crop, state.region), (None, None, None));
    state.committed(rect(1.0, 1.0, 5.0, 5.0));
    assert_eq!((state.crop, state.region), (None, None));
}

#[test]
fn loading_the_image_starts_the_crop_at_the_default_of_the_preset() {
    let mut state = CropState::default();
    state.choose(Aspect::Wide);
    state.loaded(VIEW);
    let crop = default_crop(500, 400, Aspect::Wide.ratio());
    assert_eq!(state.crop, Some(crop));
    assert_eq!(
        state.region,
        Some(clamp_region(
            scale_to_natural(crop, (500, 400), (1000, 800)),
            1000,
            800
        ))
    );
    assert_eq!(state.view, Some(VIEW));
}

#[test]
fn a_preset_after_the_image_resets_the_crop_in_both_units() {
    let mut state = CropState::default();
    state.loaded(VIEW);
    state.committed(rect(10.0, 10.0, 20.0, 20.0));
    assert_eq!(state.region, Some(region(20, 20, 40, 40)));
    state.choose(Aspect::Square);
    assert_eq!(state.crop, Some(rect(50.0, 0.0, 400.0, 400.0)));
    assert_eq!(state.region, Some(region(100, 0, 800, 800)));
}

#[test]
fn a_committed_crop_is_scaled_and_held_inside_the_file() {
    let mut state = CropState::default();
    state.loaded(VIEW);
    state.committed(rect(450.0, 350.0, 100.0, 100.0));
    assert_eq!(state.crop, Some(rect(450.0, 350.0, 100.0, 100.0)));
    assert_eq!(state.region, Some(region(900, 700, 100, 100)));
}

#[test]
fn a_crop_after_the_image_was_resized_is_scaled_by_the_new_size() {
    let mut state = CropState::default();
    resized_before_commit(&mut state);
    // Shown at 250 by 200 now: 10 pixels on the screen are 40 in the file.
    state.committed(rect(10.0, 10.0, 20.0, 20.0));
    assert_eq!(state.region, Some(region(40, 40, 80, 80)));
}

fn resized_before_commit(state: &mut CropState) {
    state.loaded(VIEW);
    let kept = state.region;
    state.resized((250, 200));
    assert_eq!(state.region, kept, "the crop in the file's pixels is kept");
    assert_eq!(state.crop, Some(default_crop(500, 400, None)));
    assert_eq!(state.view.map(|view| view.natural), Some((1000, 800)));
}

#[test]
fn a_resize_before_the_image_is_shown_is_nothing() {
    let mut state = CropState::default();
    state.resized((250, 200));
    assert_eq!(state, CropState::default());
}

#[test]
fn a_run_before_any_crop_cuts_the_default() {
    let state = CropState::default();
    assert_eq!(state.region_for((1000, 800)), region(100, 80, 800, 640));
    let mut wide = CropState::default();
    wide.choose(Aspect::Wide);
    assert_eq!(wide.region_for((1600, 900)), region(160, 90, 1280, 720));
    let mut chosen = CropState::default();
    chosen.loaded(VIEW);
    assert_eq!(chosen.region_for((1, 1)), chosen.region.unwrap());
}
