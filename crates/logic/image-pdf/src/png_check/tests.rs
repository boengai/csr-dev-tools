use super::*;
use crate::tests::fixtures::{PNG_SIGNATURE, PngSpec, cat, chunk, ihdr, png, u32be, zlib};

fn header_of(width: u32, height: u32, depth: u8, color_type: u8, interlace: u8) -> Option<Header> {
    let data = ihdr(width, height, depth, color_type, interlace);
    header(&data[8..21])
}

fn spec(width: u32, height: u32) -> PngSpec {
    PngSpec::new(width, height)
}

/// A PNG whose IDAT is the stored `idat` bytes, as given.
fn with_idat(width: u32, height: u32, idat: &[u8]) -> Vec<u8> {
    PngSpec {
        idat: Some(idat.to_vec()),
        ..spec(width, height)
    }
    .build()
}

#[test]
fn a_sound_png_is_read() {
    assert!(is_sound(&png(7, 5)));
    assert!(
        is_sound(&cat(&[&png(4, 4), &[1, 2, 3]])),
        "bytes after IEND"
    );
}

#[test]
fn the_chunks_are_walked_to_the_end_and_in_any_number() {
    let filler: Vec<Vec<u8>> = (0..20_000).map(|_| chunk("tEXt", &[65, 0, 66])).collect();
    let many = PngSpec {
        after: filler,
        ..spec(4, 4)
    };
    assert!(is_sound(&many.build()));
    let whole = png(30, 20);
    let at = whole.windows(4).position(|w| w == b"IDAT").unwrap() - 4;
    let (head, rest) = whole.split_at(at);
    let length = u32::from_be_bytes(rest[..4].try_into().unwrap()) as usize;
    let (first, second) = rest[8..8 + length].split_at(40);
    let split = cat(&[
        head,
        &chunk("IDAT", first),
        &chunk("IDAT", second),
        &chunk("IEND", &[]),
    ]);
    assert!(is_sound(&split));
    let too_tall = cat(&[
        &PNG_SIGNATURE,
        &ihdr(1, 1033, 8, 0, 0),
        &chunk("IDAT", &[1]),
        &chunk("IDAT", &[2]),
        &chunk("IEND", &[]),
    ]);
    assert!(!is_sound(&too_tall));
}

#[test]
fn what_is_not_a_png_is_refused() {
    let whole = png(100, 100);
    let at = |bytes: &[u8]| is_sound(bytes);
    assert!(!at(&[]));
    assert!(!at(&whole[..200]));
    assert!(!at(&PNG_SIGNATURE));
    for broken in 0..8 {
        let mut other = whole.clone();
        other[broken] ^= 1;
        assert!(!at(&other), "signature byte {broken}");
    }
    // The shortest file that could be a PNG is 45 bytes: the signature, IHDR and IEND.
    let smallest = cat(&[&PNG_SIGNATURE, &ihdr(1, 1, 8, 0, 0), &chunk("IEND", &[])]);
    assert_eq!(smallest.len(), 45);
    assert!(!at(&smallest), "no data");
    assert!(!at(&smallest[..44]));
}

#[test]
fn the_header_comes_first_and_once_and_is_13_bytes() {
    let sound = |after: Vec<u8>| {
        cat(&[
            &PNG_SIGNATURE,
            &after,
            &chunk("IDAT", &zlib(&[0, 0])),
            &chunk("IEND", &[]),
        ])
    };
    assert!(is_sound(&sound(ihdr(1, 1, 8, 0, 0))));
    assert!(!is_sound(&sound(cat(&[
        &ihdr(1, 1, 8, 0, 0),
        &ihdr(1, 1, 8, 0, 0)
    ]))));
    assert!(!is_sound(&sound(chunk("IHDR", &[0, 0, 0, 1]))));
    assert!(!is_sound(&sound(cat(&[
        &chunk("tEXt", &[1]),
        &ihdr(1, 1, 8, 0, 0)
    ]))));
    let long = chunk(
        "IHDR",
        &[&u32be(1)[..], &u32be(1), &[8, 0, 0, 0, 0, 0]].concat(),
    );
    assert!(!is_sound(&sound(long)));
}

#[test]
fn a_header_is_read_in_its_own_fields() {
    let found = header_of(7, 5, 8, 2, 0).unwrap();
    assert_eq!((found.width, found.height, found.color_type), (7, 5, 2));
    assert_eq!((found.bits_per_pixel, found.interlaced), (24, false));
    assert!(header_of(7, 5, 8, 2, 1).unwrap().interlaced);
}

#[test]
fn each_colour_type_has_its_depths() {
    let depths: [(u8, &[u8], u32); 5] = [
        (0, &[1, 2, 4, 8, 16], 1),
        (2, &[8, 16], 3),
        (3, &[1, 2, 4, 8], 1),
        (4, &[8, 16], 2),
        (6, &[8, 16], 4),
    ];
    for (color_type, allowed, samples) in depths {
        for depth in 0..=17_u8 {
            let found = header_of(2, 2, depth, color_type, 0);
            if allowed.contains(&depth) {
                let bits = found.unwrap().bits_per_pixel;
                assert_eq!(bits, samples * u32::from(depth), "{color_type} {depth}");
            } else {
                assert!(found.is_none(), "{color_type} {depth}");
            }
        }
    }
    for color_type in [1, 5, 7, 255] {
        assert!(header_of(2, 2, 8, color_type, 0).is_none(), "{color_type}");
    }
}

#[test]
fn a_header_with_a_field_out_of_range_is_refused() {
    assert!(header_of(0, 4, 8, 2, 0).is_none());
    assert!(header_of(4, 0, 8, 2, 0).is_none());
    assert!(header_of(0x7FFF_FFFF, 1, 8, 2, 0).is_some());
    assert!(header_of(1, 0x7FFF_FFFF, 8, 2, 0).is_some());
    assert!(header_of(0x8000_0000, 1, 8, 2, 0).is_none());
    assert!(header_of(1, 0x8000_0000, 8, 2, 0).is_none());
    assert!(header_of(1, 1, 8, 2, 2).is_none());
    for field in [10, 11] {
        let mut data = ihdr(2, 2, 8, 2, 0)[8..21].to_vec();
        data[field] = 1;
        assert!(header(&data).is_none(), "{field}");
    }
    assert!(header(&[0; 12]).is_none());
}

#[test]
fn a_palette_picture_needs_a_palette_of_whole_entries() {
    let indexed = |palette: Option<Vec<u8>>| {
        PngSpec {
            color_type: 3,
            after: palette
                .map(|bytes| chunk("PLTE", &bytes))
                .into_iter()
                .collect(),
            idat: Some(zlib(&[0, 0, 0, 0, 0, 0])),
            ..spec(2, 2)
        }
        .build()
    };
    assert!(is_sound(&indexed(Some(vec![0; 3]))));
    assert!(is_sound(&indexed(Some(vec![0; 768]))));
    assert!(!is_sound(&indexed(None)));
    assert!(!is_sound(&indexed(Some(vec![]))));
    assert!(!is_sound(&indexed(Some(vec![0; 4]))));
    assert!(!is_sound(&indexed(Some(vec![0; 771]))));
    // A palette is not asked of a colour picture, but is judged when it is there.
    let colour = |palette: Vec<u8>| PngSpec {
        after: vec![chunk("PLTE", &palette)],
        ..spec(4, 4)
    };
    assert!(is_sound(&colour(vec![0; 6]).build()));
    assert!(!is_sound(&colour(vec![0; 7]).build()));
}

#[test]
fn a_chunk_must_fit_the_file_and_be_named_in_letters() {
    let with = |chunk_bytes: Vec<u8>| {
        cat(&[
            &PNG_SIGNATURE,
            &ihdr(4, 4, 8, 2, 0),
            &chunk_bytes,
            &chunk("IDAT", &zlib(&[0; 52])),
            &chunk("IEND", &[]),
        ])
    };
    assert!(is_sound(&with(chunk("tEXt", &[1, 2]))));
    assert!(is_sound(&with(chunk("AZaz", &[]))));
    for name in ["ID\u{1}T", "ID4T", "ID T", "ID@T", "ID[T", "ID`T", "ID{T"] {
        assert!(!is_sound(&with(chunk(name, &[1]))), "{name:?}");
    }
    assert!(!is_sound(&with(cat(&[
        &u32be(1_000_000),
        b"tEXt",
        &[1, 2, 3]
    ]))));
    assert!(!is_sound(&with(cat(&[
        &u32be(u32::MAX),
        b"tEXt",
        &[1, 2, 3]
    ]))));
    assert!(!is_sound(&with(cat(&[
        &u32be(0x8000_0000),
        b"tEXt",
        &[1, 2, 3]
    ]))));
    // A chunk whose data fits and whose checksum does not.
    let mut bytes = png(4, 4);
    bytes.truncate(bytes.len() - 12 - 2);
    assert!(!is_sound(&bytes));
}

#[test]
fn the_end_has_to_be_there_and_nothing_after_it_is_read() {
    let without = PngSpec {
        with_iend: false,
        ..spec(4, 4)
    };
    assert!(!is_sound(&without.build()));
    let junk = cat(&[&png(4, 4), &[0xFF; 40]]);
    assert!(is_sound(&junk));
    // A chunk after the end that is not whole is not looked at.
    assert!(is_sound(&cat(&[
        &png(4, 4),
        &u32be(u32::MAX),
        b"IDAT",
        &[1; 20]
    ])));
}

mod length;
