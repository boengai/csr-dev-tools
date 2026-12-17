//! `main`'s `utils/background-removal.spec.ts` and `BackgroundRemover`'s own
//! choices. The worker's side of the bytes is in `worker-bg-removal`'s tests.

use super::*;

/// `main`: "rejects for non-image blobs without contacting the worker".
#[test]
fn a_file_that_is_not_an_image_makes_no_request() {
    assert_eq!(
        request("/m", "text/plain", b"text"),
        Err("Please select an image file (PNG, JPG, or WEBP)")
    );
    assert_eq!(request("/m", "", b"text"), Err(NOT_AN_IMAGE));
}

/// `main`: "transfers the image bytes to the worker": the type is `image/png`
/// and the file's four bytes go whole.
#[test]
fn a_request_is_the_url_the_type_and_the_file() {
    assert_eq!(
        request("/m.onnx", "image/png", b"fake"),
        Ok([&[1, 7, 0][..], b"/m.onnx", &[9], b"image/png", b"fake",].concat())
    );
}

#[test]
fn a_long_url_keeps_both_bytes_of_its_length() {
    let url = "a".repeat(300);
    let bytes = request(&url, "image/png", &[]).unwrap();
    assert_eq!(bytes.get(..3), Some(&[1, 44, 1][..]));
}

#[test]
fn a_url_or_a_type_too_long_to_say_makes_no_request() {
    assert_eq!(request(&"a".repeat(65_536), "image/png", &[]), Err(FAILED));
    assert!(request(&"a".repeat(65_535), "image/png", &[]).is_ok());
    let kind = |length: usize| format!("image/{}", "a".repeat(length - 6));
    assert_eq!(request("/m", &kind(256), &[]), Err(FAILED));
    assert!(request("/m", &kind(255), &[]).is_ok());
}

fn reply(flags: u8, width: u32, height: u32, pixels: usize) -> Vec<u8> {
    let mut bytes = vec![flags];
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.extend((0..pixels).map(|i| u8::try_from(i % 251).unwrap()));
    bytes
}

/// `main`: a 2 × 2 answer of 16 bytes is a 2 × 2 image.
#[test]
fn an_answer_is_the_size_and_its_pixels() {
    assert_eq!(
        answer(reply(0, 2, 2, 16)),
        Some(Cutout {
            recycle: false,
            width: 2,
            height: 2,
            rgba: (0..16).collect(),
        })
    );
}

#[test]
fn the_first_bit_of_the_flags_asks_for_the_worker_to_go() {
    assert!(answer(reply(1, 1, 1, 4)).unwrap().recycle);
    assert!(answer(reply(3, 1, 1, 4)).unwrap().recycle);
    assert!(!answer(reply(2, 1, 1, 4)).unwrap().recycle);
}

#[test]
fn an_answer_that_is_not_its_size_in_pixels_is_refused() {
    assert_eq!(answer(reply(0, 2, 2, 15)), None);
    assert_eq!(answer(reply(0, 2, 2, 17)), None);
    assert_eq!(answer(reply(0, 0, 2, 0)), None);
    assert_eq!(answer(reply(0, u32::MAX, u32::MAX, 4)), None);
    for length in 0..9 {
        let whole = reply(0, 1, 1, 4);
        assert_eq!(answer(whole[..length].to_vec()), None, "{length}");
    }
}

#[test]
fn the_choices_are_mains_in_mains_order() {
    let shown: Vec<_> = Background::ALL
        .iter()
        .map(|choice| (choice.value(), choice.label()))
        .collect();
    assert_eq!(
        shown,
        [
            ("transparent", "Transparent"),
            ("white", "White"),
            ("custom", "Custom")
        ]
    );
    assert_eq!(Background::default(), Background::Transparent);
    for choice in Background::ALL {
        assert_eq!(Background::from_value(choice.value()), Some(choice));
    }
    assert_eq!(Background::from_value("black"), None);
}

/// `main`: "composites foreground onto a colored background" (`#ff0000`).
#[test]
fn only_white_and_custom_put_a_colour_behind_the_cut_out() {
    assert_eq!(Background::Transparent.colour("#ff0000"), None);
    assert_eq!(Background::White.colour("#ff0000"), Some("#ffffff"));
    assert_eq!(Background::Custom.colour("#ff0000"), Some("#ff0000"));
    assert_eq!(INITIAL_COLOUR, "#ff0000");
}

#[test]
fn an_image_is_taken_up_to_two_to_the_26_pixels() {
    assert!(fits(8192, 8192));
    assert!(fits(1, 1 << 26));
    assert!(!fits(8192, 8193));
    assert!(!fits(1, (1 << 26) + 1));
    assert!(!fits(u32::MAX, u32::MAX));
}

#[test]
fn the_words_are_mains() {
    assert_eq!(DOWNLOAD_NAME, "background-removed.png");
    assert_eq!(FAILED, "Background removal failed. Try a different image.");
}

/// #927: a file is bounded where it is picked, and a model that did not load is
/// told apart from an image that did not.
#[test]
fn a_picked_file_may_hold_64_mib() {
    assert_eq!(MAX_FILE_BYTES, 67_108_864);
}

#[test]
fn a_model_that_did_not_load_says_how_to_retry() {
    assert!(
        "Failed to load the model: HTTP 503".starts_with(MODEL_FAILED),
        "the worker's refusals begin so"
    );
    assert_eq!(
        model_retry("Failed to load the model: HTTP 503"),
        "Failed to load the model: HTTP 503. Change the background or add the image again to retry."
    );
}
