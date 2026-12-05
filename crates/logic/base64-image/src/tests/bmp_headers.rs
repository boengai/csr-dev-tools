//! Each raster format's header, read as a browser reads it.

use super::samples::*;

#[test]
fn a_bmp_needs_its_header_a_known_depth_and_a_palette_where_it_has_one() {
    assert_eq!(size_of(&sample_bmp(3, 2, 24, 0)), Some((3, 2)));
    assert_eq!(size_of(&sample_bmp(3, -2, 24, 0)), Some((3, 2)));
    assert_eq!(size_of(&sample_bmp(-3, 2, 24, 0)), None);
    assert_eq!(size_of(&sample_bmp(0, 2, 24, 0)), None);
    assert_eq!(size_of(&sample_bmp(3, 0, 24, 0)), None);
    assert_eq!(
        size_of(&sample_bmp(23170, 23170, 24, 0)),
        Some((23170, 23170))
    );
    assert_eq!(size_of(&sample_bmp(23171, 23171, 24, 0)), None);
    // 2^29 pixels do not load, and no side is of more than 65535.
    assert_eq!(size_of(&sample_bmp(32768, 16384, 24, 0)), None);
    assert_eq!(
        size_of(&sample_bmp(65535, 8191, 24, 0)),
        Some((65535, 8191))
    );
    assert_eq!(size_of(&sample_bmp(65536, 1, 24, 0)), None);
    assert_eq!(size_of(&sample_bmp(1, 65536, 24, 0)), None);
    assert_eq!(size_of(&sample_bmp(1, -65536, 24, 0)), Some((1, 65536)));
    assert_eq!(size_of(&sample_bmp(1, -65535, 24, 0)), Some((1, 65535)));
    assert_eq!(size_of(&sample_bmp(1, 65535, 24, 0)), Some((1, 65535)));
    for bits in 0..=33 {
        let known = [1, 4, 8, 16, 24, 32].contains(&bits);
        assert_eq!(
            size_of(&sample_bmp(3, 2, bits, 0)).is_some(),
            known,
            "{bits} bits"
        );
    }
    for (compression, bits, loads) in [
        (1, 8, true),
        (2, 4, true),
        (3, 16, true),
        (3, 32, true),
        (1, 4, false),
        (2, 8, false),
        (3, 24, false),
        (1, 24, false),
        (4, 24, false),
        (5, 8, false),
        (6, 24, false),
    ] {
        assert_eq!(
            size_of(&sample_bmp(3, 2, bits, compression)).is_some(),
            loads,
            "{compression} {bits}"
        );
    }
    let bmp = sample_bmp(3, 2, 24, 0);
    for cut in 0..54 {
        assert_eq!(size_of(&bmp[..cut]), None, "cut at {cut}");
    }
    assert_eq!(size_of(&bmp[..54]), Some((3, 2)));
}

#[test]
fn a_bmp_palette_is_the_colours_it_uses_or_all_of_them() {
    let mut bytes = sample_bmp(3, 2, 8, 0);
    bytes.truncate(54 + 1023);
    assert_eq!(size_of(&bytes), None, "256 colours of 4 bytes");
    bytes.push(0);
    assert_eq!(size_of(&bytes), Some((3, 2)));
    let mut few = bytes[..54 + 8].to_vec();
    few[46] = 2;
    assert_eq!(size_of(&few), Some((3, 2)), "two colours used");
    few[46] = 3;
    assert_eq!(size_of(&few), None);
    let mut many = bytes.clone();
    many[46..50].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(size_of(&many), Some((3, 2)), "no more than 256 are read");
    assert_eq!(size_of(&sample_bmp(3, 2, 1, 0)[..54 + 8]), Some((3, 2)));
    assert_eq!(size_of(&sample_bmp(3, 2, 1, 0)[..54 + 7]), None);
}

#[test]
fn a_bmp_header_of_a_size_a_browser_reads_is_read() {
    for size in 0..=130_u32 {
        let mut bytes = sample_bmp(3, 2, 24, 0);
        bytes[14..18].copy_from_slice(&size.to_le_bytes());
        let known = matches!(
            size,
            16 | 20 | 24 | 28 | 32 | 36 | 40 | 42 | 44 | 46 | 48 | 52 | 56 | 60 | 64 | 108 | 124
        );
        assert_eq!(size_of(&bytes).is_some(), known, "{size}");
    }
    let mut core = b"BM".to_vec();
    core.resize(14, 0);
    core.extend(12_u32.to_le_bytes());
    core.extend([3, 0, 2, 0, 1, 0, 24, 0]);
    assert_eq!(size_of(&core), Some((3, 2)));
    assert_eq!(size_of(&core[..core.len() - 1]), None);
    core[24] = 7;
    assert_eq!(size_of(&core), None);
    core[24] = 8;
    assert_eq!(size_of(&core), None, "no palette");
    core.resize(26 + 768, 0);
    assert_eq!(size_of(&core), Some((3, 2)));
}
