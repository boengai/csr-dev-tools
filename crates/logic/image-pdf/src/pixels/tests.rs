use png::{BitDepth, Encoder};

use super::*;
use crate::tests::fixtures::{PngSpec, chunk, display_profile, iccp_chunk, scanlines, zlib};

/// A PNG of `width` by `height` whose data is `data`.
fn encode(
    (width, height): (u32, u32),
    color: ColorType,
    depth: BitDepth,
    data: &[u8],
    set: impl FnOnce(&mut Encoder<'_, &mut Vec<u8>>),
) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, width, height);
    encoder.set_color(color);
    encoder.set_depth(depth);
    set(&mut encoder);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(data).unwrap();
    writer.finish().unwrap();
    bytes
}

fn plain(color: ColorType, data: &[u8]) -> Vec<u8> {
    encode((2, 1), color, BitDepth::Eight, data, |_| {})
}

fn decoded(bytes: &[u8]) -> Pixels {
    decode(bytes, u64::MAX).unwrap().unwrap()
}

fn read(bytes: &[u8]) -> (Vec<u8>, Option<Vec<u8>>) {
    let pixels = decoded(bytes);
    (
        pixels.color_channel().to_vec(),
        pixels.alpha_channel().map(<[u8]>::to_vec),
    )
}

#[test]
fn rgb_is_taken_as_it_is_with_no_mask() {
    let png = plain(ColorType::Rgb, &[1, 2, 3, 4, 5, 6]);
    assert_eq!(read(&png), (vec![1, 2, 3, 4, 5, 6], None));
}

#[test]
fn rgba_has_a_mask_only_when_a_pixel_is_not_opaque() {
    let opaque = plain(ColorType::Rgba, &[1, 2, 3, 255, 4, 5, 6, 255]);
    assert_eq!(read(&opaque), (vec![1, 2, 3, 4, 5, 6], None));
    let clear = plain(ColorType::Rgba, &[1, 2, 3, 255, 4, 5, 6, 7]);
    assert_eq!(read(&clear), (vec![1, 2, 3, 4, 5, 6], Some(vec![255, 7])));
}

#[test]
fn grey_is_made_rgb() {
    let png = plain(ColorType::Grayscale, &[9, 200]);
    assert_eq!(read(&png), (vec![9, 9, 9, 200, 200, 200], None));
}

#[test]
fn grey_with_alpha_is_made_rgb_and_a_mask() {
    let png = plain(ColorType::GrayscaleAlpha, &[9, 0, 200, 255]);
    assert_eq!(
        read(&png),
        (vec![9, 9, 9, 200, 200, 200], Some(vec![0, 255]))
    );
    let opaque = plain(ColorType::GrayscaleAlpha, &[9, 255, 200, 255]);
    assert_eq!(read(&opaque), (vec![9, 9, 9, 200, 200, 200], None));
}

#[test]
fn a_palette_is_expanded_with_its_transparency() {
    let png = encode((2, 1), ColorType::Indexed, BitDepth::Eight, &[1, 0], |e| {
        e.set_palette(vec![10, 20, 30, 40, 50, 60]);
        e.set_trns(vec![128]);
    });
    assert_eq!(
        read(&png),
        (vec![40, 50, 60, 10, 20, 30], Some(vec![255, 128]))
    );
}

#[test]
fn sixteen_bits_keep_the_high_byte() {
    let data = [
        0x12, 0xFF, 0x34, 0xFF, 0x56, 0xFF, 0xAB, 0, 0xCD, 0, 0xEF, 0,
    ];
    let png = encode((2, 1), ColorType::Rgb, BitDepth::Sixteen, &data, |_| {});
    assert_eq!(read(&png), (vec![0x12, 0x34, 0x56, 0xAB, 0xCD, 0xEF], None));
}

#[test]
fn one_bit_grey_is_scaled_to_eight() {
    let png = encode((2, 1), ColorType::Grayscale, BitDepth::One, &[0x40], |_| {});
    assert_eq!(read(&png), (vec![0, 0, 0, 255, 255, 255], None));
}

#[test]
fn an_animation_of_two_frames_is_its_first_picture() {
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, 1, 1);
    encoder.set_color(ColorType::Grayscale);
    encoder.set_animated(2, 0).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[0]).unwrap();
    writer.write_image_data(&[255]).unwrap();
    writer.finish().unwrap();
    assert_eq!(read(&bytes), (vec![0, 0, 0], None));
}

#[test]
fn an_animation_of_one_frame_is_a_picture() {
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, 1, 1);
    encoder.set_color(ColorType::Grayscale);
    encoder.set_animated(1, 0).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[7]).unwrap();
    writer.finish().unwrap();
    assert_eq!(read(&bytes), (vec![7, 7, 7], None));
}

#[test]
fn a_wrong_checksum_does_not_matter() {
    let mut png = plain(ColorType::Grayscale, &[9, 200]);
    // The header chunk's CRC: after the signature, its length, name and data.
    let crc = 8 + 4 + 4 + 13;
    png[crc] ^= 0xFF;
    assert_eq!(read(&png).0, [9, 9, 9, 200, 200, 200]);
}

#[test]
fn bytes_that_are_not_a_png_fail() {
    for bytes in [&b""[..], b"not really a png"] {
        assert_eq!(decode(bytes, u64::MAX).unwrap().map(|_| ()), None);
    }
}

#[test]
fn a_file_cut_short_fails() {
    let png = plain(ColorType::Rgb, &[1, 2, 3, 4, 5, 6]);
    assert_eq!(
        decode(&png[..png.len() - 20], u64::MAX)
            .unwrap()
            .map(|_| ()),
        None
    );
}

/// A header that declares `width` by `height` of grey, and no pixels.
fn declaring(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    // Depth 8, grey, no CRC to speak of, then an empty data chunk.
    bytes.extend(b"\x08\0\0\0\0\0\0\0\0\0\0\0\0IDAT\0\0\0\0");
    bytes
}

#[test]
fn more_pixels_than_the_limit_are_refused_before_they_are_held() {
    assert_eq!(
        decode(&declaring(10_001, 10_000), u64::MAX).err(),
        Some(Error::TooLarge {
            width: 10_001,
            height: 10_000
        })
    );
    assert_eq!(
        decode(&declaring(100_000, 100_000), u64::MAX).err(),
        Some(Error::TooLarge {
            width: 100_000,
            height: 100_000
        })
    );
    // At the limit it is read, and fails for its missing pixels.
    assert_eq!(
        decode(&declaring(10_000, 10_000), u64::MAX)
            .unwrap()
            .map(|_| ()),
        None
    );
}

/// A PNG of 2 by 1 of `color_type` with `profile` in its iCCP chunk.
fn profiled(color_type: u8, profile: &[u8]) -> Vec<u8> {
    let channels = match color_type {
        2 => 3,
        4 => 2,
        6 => 4,
        _ => 1,
    };
    let mut after = vec![iccp_chunk(profile)];
    if color_type == 3 {
        after.push(chunk("PLTE", &[10, 20, 30, 40, 50, 60]));
    }
    PngSpec {
        color_type,
        after,
        idat: Some(zlib(&scanlines(2, 1, channels, |x, _, _| {
            u8::try_from(x % 2).unwrap()
        }))),
        ..PngSpec::new(2, 1)
    }
    .build()
}

#[test]
fn an_rgb_profile_is_given_with_a_colour_picture() {
    let profile = display_profile("RGB ");
    for color_type in [2, 3, 6] {
        let pixels = decoded(&profiled(color_type, &profile));
        assert_eq!(pixels.icc_profile(), Some(&profile[..]), "{color_type}");
    }
}

#[test]
fn no_profile_is_given_for_a_grey_picture_or_a_profile_that_does_not_fit() {
    let rgb = display_profile("RGB ");
    for color_type in [0, 4] {
        assert_eq!(
            decoded(&profiled(color_type, &rgb)).icc_profile(),
            None,
            "{color_type}"
        );
    }
    let grey = profiled(2, &display_profile("GRAY"));
    assert_eq!(decoded(&grey).icc_profile(), None);
    assert_eq!(decoded(&profiled(2, &[1, 2, 3])).icc_profile(), None);
    let none = plain(ColorType::Rgb, &[0; 6]);
    assert_eq!(decoded(&none).icc_profile(), None);
}

#[test]
fn room_is_asked_for_once_and_for_no_more_than_is_used() {
    let data = [1; 4 * 100];
    let png = encode((100, 1), ColorType::Rgba, BitDepth::Eight, &data, |_| {});
    let pixels = decoded(&png);
    assert_eq!(pixels.color.capacity(), 3 * 100);
    assert_eq!(pixels.alpha.map(|alpha| alpha.capacity()), Some(100));
}

#[test]
fn a_buffer_there_is_no_memory_for_is_none() {
    assert!(buffer(64).is_some_and(|buffer| buffer.capacity() >= 64));
    assert_eq!(buffer(usize::MAX), None);
}

#[test]
fn a_png_with_more_pixels_than_are_left_is_refused() {
    let png = plain(ColorType::Grayscale, &[9, 200]);
    assert!(decode(&png, 2).is_ok());
    assert_eq!(decode(&png, 1).err(), Some(Error::TooLargeTogether));
}

/// An animation of one frame of `frame` sides, beside a picture of 2 by 1 that
/// is not of it.
fn with_a_stand_in(frame: (u32, u32), data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, 2, 1);
    encoder.set_color(ColorType::Grayscale);
    encoder.set_animated(1, 0).unwrap();
    encoder.set_sep_def_img(true).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[1, 2]).unwrap();
    writer.set_frame_dimension(frame.0, frame.1).unwrap();
    writer.write_image_data(data).unwrap();
    writer.finish().unwrap();
    bytes
}

#[test]
fn the_still_image_is_taken_whatever_the_animation_holds() {
    for (frame, data) in [((2, 1), &[30, 40][..]), ((1, 1), &[30][..])] {
        let png = with_a_stand_in(frame, data);
        assert_eq!(read(&png), (vec![1, 1, 1, 2, 2, 2], None), "{frame:?}");
    }
}
