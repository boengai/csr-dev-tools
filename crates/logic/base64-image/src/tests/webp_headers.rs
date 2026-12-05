//! Each raster format's header, read as a browser reads it.

use super::samples::*;

#[test]
fn a_lossless_webp_is_read_from_its_first_five_bytes() {
    let webp = sample_webp(&lossless_chunk(300, 200));
    assert_eq!(size_of(&webp), Some((300, 200)));
    assert_eq!(
        size_of(&sample_webp(&lossless_chunk(16384, 16384))),
        Some((16384, 16384))
    );
    assert_eq!(
        size_of(&sample_webp(&lossless_chunk(16384, 1))),
        Some((16384, 1))
    );
    for cut in 0..webp.len() {
        assert_eq!(size_of(&webp[..cut]).is_some(), cut >= 25, "cut at {cut}");
    }
    let mut unsigned = webp.clone();
    unsigned[20] = 0x2e;
    assert_eq!(size_of(&unsigned), None);
    let mut named = webp.clone();
    named[12] = b'X';
    assert_eq!(size_of(&named), None);
}

#[test]
fn the_riff_size_ends_a_webp_early_and_may_be_more_than_there_is() {
    let mut webp = sample_webp(&lossless_chunk(3, 2));
    webp[4..8].copy_from_slice(&0xffff_u32.to_le_bytes());
    assert_eq!(size_of(&webp), Some((3, 2)));
    for size in [0_u32, 4, 10, 11] {
        webp[4..8].copy_from_slice(&size.to_le_bytes());
        assert_eq!(size_of(&webp), None, "{size}");
    }
    webp[4..8].copy_from_slice(&12_u32.to_le_bytes());
    assert_eq!(size_of(&webp), None, "the chunk is cut off");
    webp[4..8].copy_from_slice(&16_u32.to_le_bytes());
    assert_eq!(size_of(&webp), None, "the chunk's data is cut off");
    webp[4..8].copy_from_slice(&17_u32.to_le_bytes());
    assert_eq!(size_of(&webp), Some((3, 2)));
    webp[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(size_of(&webp), Some((3, 2)));
    let mut riff = webp.clone();
    riff[8..12].copy_from_slice(b"WAVE");
    assert_eq!(size_of(&riff), None);
}

#[test]
fn a_lossy_webp_needs_a_key_frame_a_start_code_and_a_size() {
    let frame = |tag: [u8; 3], code: [u8; 3], width: u16, height: u16, chunk: u32| {
        let mut data = b"VP8 ".to_vec();
        data.extend(chunk.to_le_bytes());
        data.extend(tag);
        data.extend(code);
        data.extend(width.to_le_bytes());
        data.extend(height.to_le_bytes());
        data.resize(8 + usize::try_from(chunk).unwrap().max(10), 0);
        sample_webp(&data)
    };
    let good = [0x50, 0x01, 0x00];
    assert_eq!(
        size_of(&frame(good, [0x9d, 1, 0x2a], 300, 200, 40)),
        Some((300, 200))
    );
    assert_eq!(
        size_of(&frame(good, [0x9d, 1, 0x2a], 0x4001, 0xc002, 40)),
        Some((1, 2)),
        "14 bits"
    );
    assert_eq!(
        size_of(&frame([0x51, 1, 0], [0x9d, 1, 0x2a], 3, 2, 40)),
        None,
        "not a key frame"
    );
    assert_eq!(
        size_of(&frame([0x52, 1, 0], [0x9d, 1, 0x2a], 3, 2, 40)),
        Some((3, 2)),
        "profile 1"
    );
    assert_eq!(
        size_of(&frame([0x58, 1, 0], [0x9d, 1, 0x2a], 3, 2, 40)),
        None,
        "an unknown profile 4"
    );
    assert_eq!(
        size_of(&frame([0x40, 1, 0], [0x9d, 1, 0x2a], 3, 2, 40)),
        None,
        "not shown"
    );
    assert_eq!(
        size_of(&frame(good, [0x9d, 1, 0x2b], 3, 2, 40)),
        None,
        "the start code"
    );
    assert_eq!(size_of(&frame(good, [0x9d, 1, 0x2a], 0, 2, 40)), None);
    assert_eq!(size_of(&frame(good, [0x9d, 1, 0x2a], 2, 0, 40)), None);
    assert_eq!(
        size_of(&frame(good, [0x9d, 1, 0x2a], 2, 2, 10)),
        None,
        "a first part as long as the chunk"
    );
    assert_eq!(
        size_of(&frame(good, [0x9d, 1, 0x2a], 2, 2, 11)),
        Some((2, 2))
    );
}

#[test]
fn an_extended_webp_is_its_canvas_and_the_image_it_holds_must_agree() {
    let image = |canvas: (u32, u32), inner: (u32, u32)| {
        sample_webp(
            &[
                extended_chunk(canvas.0, canvas.1),
                lossless_chunk(inner.0, inner.1),
            ]
            .concat(),
        )
    };
    assert_eq!(size_of(&image((9, 8), (9, 8))), Some((9, 8)));
    assert_eq!(size_of(&image((9, 8), (1, 1))), None);
    assert_eq!(size_of(&image((9, 8), (9, 7))), None);
    assert_eq!(size_of(&image((20000, 3), (16384, 3))), None);
    let odd = [
        extended_chunk(1, 1),
        b"ICCP".to_vec(),
        3_u32.to_le_bytes().to_vec(),
        vec![1, 2, 3, 0],
        lossless_chunk(1, 1),
    ]
    .concat();
    assert_eq!(size_of(&sample_webp(&odd)), Some((1, 1)));
    let cut = [
        extended_chunk(1, 1),
        b"ICCP".to_vec(),
        30_u32.to_le_bytes().to_vec(),
        vec![1, 2, 3, 0],
    ]
    .concat();
    assert_eq!(size_of(&sample_webp(&cut)), None);
    assert_eq!(
        size_of(&sample_webp(&extended_chunk(9, 8))),
        None,
        "no image"
    );
    let alpha = [
        extended_chunk(9, 8),
        b"ALPH".to_vec(),
        2_u32.to_le_bytes().to_vec(),
        vec![0, 0],
    ]
    .concat();
    assert_eq!(
        size_of(&sample_webp(&alpha)),
        Some((9, 8)),
        "the lossy image has yet to come"
    );
    let animated = [extended_chunk(9, 8), b"ANMF".to_vec(), vec![0; 8]].concat();
    assert_eq!(size_of(&sample_webp(&animated)), Some((9, 8)));
    assert_eq!(
        size_of(&sample_webp(
            &[extended_chunk(9, 8), b"ANMF".to_vec()].concat()
        )),
        None
    );
}

#[test]
fn a_lossy_image_in_an_extended_webp_must_agree_with_the_canvas() {
    // A canvas one pixel high ends in zeros, so a chunk length read from the
    // wrong place is none, and the first partition would not fit it.
    let lossy = |width: u16, height: u16| {
        let mut chunk = b"VP8 ".to_vec();
        chunk.extend(12_u32.to_le_bytes());
        chunk.extend([0x50, 0x01, 0x00, 0x9d, 0x01, 0x2a]);
        chunk.extend(width.to_le_bytes());
        chunk.extend(height.to_le_bytes());
        chunk.resize(8 + 12, 0);
        sample_webp(&[extended_chunk(9, 1), chunk].concat())
    };
    assert_eq!(size_of(&lossy(9, 1)), Some((9, 1)));
    // Its first partition is in the chunk, so the image is read, and differs.
    assert_eq!(size_of(&lossy(3, 1)), None);
}

#[test]
fn a_chunk_length_of_up_to_four_gibibytes_ends_the_walk_without_a_wrap() {
    for length in [u32::MAX, u32::MAX - 1, u32::MAX - 12, 1 << 31] {
        let mut bytes = sample_webp(&extended_chunk(9, 8));
        bytes[16..20].copy_from_slice(&length.to_le_bytes());
        assert_eq!(size_of(&bytes), None, "{length}");
        let mut skipped = sample_webp(
            &[
                extended_chunk(9, 8),
                b"ICCP".to_vec(),
                length.to_le_bytes().to_vec(),
                lossless_chunk(9, 8),
            ]
            .concat(),
        );
        assert_eq!(size_of(&skipped), None, "{length} chunk");
        skipped[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(size_of(&skipped), None, "{length} chunk, any RIFF size");
    }
}
