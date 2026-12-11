//! Byte builders for PNG and JPEG files: just enough structure for the readers,
//! after `main`'s `src/test/fixtures/image-bytes.ts`. A zlib stream is built of
//! stored blocks, so a test says exactly what it inflates to.

pub(crate) fn u32be(n: u32) -> [u8; 4] {
    n.to_be_bytes()
}

pub(crate) fn cat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// A zlib stream that holds `data` as it is.
pub(crate) fn zlib(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut blocks = data.chunks(65_535).peekable();
    if blocks.peek().is_none() {
        out.extend([1, 0, 0, 0xFF, 0xFF]);
    }
    while let Some(block) = blocks.next() {
        let length = u16::try_from(block.len()).unwrap();
        out.push(u8::from(blocks.peek().is_none()));
        out.extend(length.to_le_bytes());
        out.extend((!length).to_le_bytes());
        out.extend(block);
    }
    let (mut a, mut b) = (1_u32, 0_u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    out.extend(((b << 16) | a).to_be_bytes());
    out
}

/// A chunk. Its checksum is zero: neither reader looks at it.
pub(crate) fn chunk(kind: &str, data: &[u8]) -> Vec<u8> {
    cat(&[
        &u32be(u32::try_from(data.len()).unwrap()),
        kind.as_bytes(),
        data,
        &[0; 4],
    ])
}

pub(crate) const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

pub(crate) fn ihdr(width: u32, height: u32, depth: u8, color_type: u8, interlace: u8) -> Vec<u8> {
    chunk(
        "IHDR",
        &cat(&[
            &u32be(width),
            &u32be(height),
            &[depth, color_type, 0, 0, interlace],
        ]),
    )
}

/// The scanlines of a `width` by `height` image of `channels` 8-bit samples, each
/// led by filter 0, as a PNG holds them before they are deflated. `at` makes the
/// sample of a pixel and a channel.
pub(crate) fn scanlines(
    width: u32,
    height: u32,
    channels: u32,
    at: impl Fn(u32, u32, u32) -> u8,
) -> Vec<u8> {
    let mut raw = Vec::new();
    for y in 0..height {
        raw.push(0);
        for x in 0..width {
            raw.extend((0..channels).map(|channel| at(x, y, channel)));
        }
    }
    raw
}

/// Pseudo-random samples: filler that is not a run of one byte.
pub(crate) fn noise(x: u32, y: u32, channel: u32) -> u8 {
    u8::try_from((x * 31 + y * 17 + channel * 7) % 251).unwrap()
}

/// How a PNG is put together, 8-bit RGB with one IDAT of a stored stream and an
/// IEND, unless a test says otherwise.
pub(crate) struct PngSpec {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) color_type: u8,
    pub(crate) depth: u8,
    pub(crate) interlace: u8,
    /// Chunks between the header and the data.
    pub(crate) after: Vec<Vec<u8>>,
    /// What the IDAT holds, when it is not the image's own scanlines.
    pub(crate) idat: Option<Vec<u8>>,
    pub(crate) with_iend: bool,
}

impl PngSpec {
    pub(crate) fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            color_type: 2,
            depth: 8,
            interlace: 0,
            after: Vec::new(),
            idat: None,
            with_iend: true,
        }
    }

    pub(crate) fn build(&self) -> Vec<u8> {
        let idat = self.idat.clone().unwrap_or_else(|| {
            let channels = match self.color_type {
                0 | 3 => 1,
                4 => 2,
                6 => 4,
                _ => 3,
            };
            zlib(&scanlines(self.width, self.height, channels, noise))
        });
        let mut png = cat(&[
            &PNG_SIGNATURE,
            &ihdr(
                self.width,
                self.height,
                self.depth,
                self.color_type,
                self.interlace,
            ),
        ]);
        for chunk in &self.after {
            png.extend(chunk);
        }
        png.extend(chunk("IDAT", &idat));
        if self.with_iend {
            png.extend(chunk("IEND", &[]));
        }
        png
    }
}

pub(crate) fn png(width: u32, height: u32) -> Vec<u8> {
    PngSpec::new(width, height).build()
}

/// An ICC header and tag table. Every tag points at the last 20 bytes.
pub(crate) fn icc_profile(space: &str, class: &str, size: usize, tags: &[&str]) -> Vec<u8> {
    let mut profile = vec![0; size];
    profile[..4].copy_from_slice(&u32be(u32::try_from(size).unwrap()));
    profile[8] = 4;
    profile[12..16].copy_from_slice(class.as_bytes());
    profile[16..20].copy_from_slice(space.as_bytes());
    profile[36..40].copy_from_slice(b"acsp");
    profile[128..132].copy_from_slice(&u32be(u32::try_from(tags.len()).unwrap()));
    for (i, tag) in tags.iter().enumerate() {
        let at = 132 + i * 12;
        let offset = u32::try_from(size - 20).unwrap();
        profile[at..at + 4].copy_from_slice(tag.as_bytes());
        profile[at + 4..at + 8].copy_from_slice(&u32be(offset));
        profile[at + 8..at + 12].copy_from_slice(&u32be(20));
    }
    profile
}

pub(crate) const RGB_TAGS: [&str; 6] = ["rXYZ", "gXYZ", "bXYZ", "rTRC", "gTRC", "bTRC"];

/// A display profile of a colour space, with the tags a viewer converts with.
pub(crate) fn display_profile(space: &str) -> Vec<u8> {
    let tags: &[&str] = if space == "GRAY" {
        &["kTRC"]
    } else {
        &RGB_TAGS
    };
    icc_profile(space, "mntr", 224, tags)
}

pub(crate) fn iccp_chunk(profile: &[u8]) -> Vec<u8> {
    chunk("iCCP", &cat(&[b"test", &[0, 0], &zlib(profile)]))
}

// A JPEG header with the segments the reader cares about, then scan data.

pub(crate) fn segment(marker: u8, payload: &[u8]) -> Vec<u8> {
    let length = u16::try_from(payload.len() + 2).unwrap();
    cat(&[&[0xFF, marker], &length.to_be_bytes(), payload])
}

pub(crate) fn sof(width: u16, height: u16, components: u8, marker: u8) -> Vec<u8> {
    let mut payload = vec![8];
    payload.extend(height.to_be_bytes());
    payload.extend(width.to_be_bytes());
    payload.push(components);
    for id in 1..=components {
        payload.extend([id, 0x11, 0]);
    }
    segment(marker, &payload)
}

pub(crate) fn sos() -> Vec<u8> {
    segment(0xDA, &[3, 1, 0, 2, 0x11, 3, 0x11, 0, 63, 0])
}

pub(crate) const SOI: [u8; 2] = [0xFF, 0xD8];
pub(crate) const EOI: [u8; 2] = [0xFF, 0xD9];
pub(crate) const SCAN: [u8; 7] = [0x12, 0xFF, 0x00, 0x34, 0xFF, 0x00, 0x56];

/// An Exif APP1 holding only an orientation entry, in either byte order.
pub(crate) fn exif(value: u16, little_endian: bool) -> Vec<u8> {
    let u16b = |n: u16| {
        if little_endian {
            n.to_le_bytes()
        } else {
            n.to_be_bytes()
        }
    };
    let tiff = cat(&[
        if little_endian { b"II" } else { b"MM" },
        &u16b(42),
        if little_endian {
            &[8, 0, 0, 0]
        } else {
            &[0, 0, 0, 8]
        },
        &u16b(1),
        &u16b(0x0112),
        &u16b(3),
        if little_endian {
            &[1, 0, 0, 0]
        } else {
            &[0, 0, 0, 1]
        },
        &u16b(value),
        &[0, 0],
        &[0; 4],
    ]);
    segment(0xE1, &cat(&[b"Exif\0\0", &tiff]))
}

pub(crate) fn icc_segment(profile: &[u8], seq: u8, count: u8) -> Vec<u8> {
    segment(0xE2, &cat(&[b"ICC_PROFILE\0", &[seq, count], profile]))
}

/// A JPEG of `width` by `height` with `header` segments after its start.
pub(crate) fn jpeg(header: &[&[u8]], scan: &[u8], width: u16, height: u16) -> Vec<u8> {
    let mut bytes = SOI.to_vec();
    for segment in header {
        bytes.extend(*segment);
    }
    bytes.extend(sof(width, height, 3, 0xC0));
    bytes.extend(sos());
    bytes.extend(scan);
    bytes.extend(EOI);
    bytes
}

/// A JPEG of 4 by 3 with `header` segments.
pub(crate) fn small_jpeg(header: &[&[u8]]) -> Vec<u8> {
    jpeg(header, &SCAN, 4, 3)
}
