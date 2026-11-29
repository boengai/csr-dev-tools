//! Whole outputs, compared with the ones React's `qrcode` package gave before
//! the split. Every expected value here came from a wasm-pack build of that
//! crate, not from this one.
//!
//! A PNG is compared decoded, header and every pixel. Its compressed bytes
//! depend on the zlib backend `flate2` gets, and other crates in the same cargo
//! build can change that. Before the split was merged, the bytes of the two
//! wasm-pack builds, each of one package, were compared outside the
//! repository.

use std::io::Read;

use flate2::read::ZlibDecoder;
use logic_qrcode::{qr_png_data_url, qr_svg_string};
use logic_shared::{bytes_to_hex, sha256};

/// Byte-mode capacities of versions 1 to 40 at levels L, M, Q and H, from
/// ISO/IEC 18004 table 7.
const CAPACITY: [[usize; 4]; 40] = [
    [17, 14, 11, 7],
    [32, 26, 20, 14],
    [53, 42, 32, 24],
    [78, 62, 46, 34],
    [106, 84, 60, 44],
    [134, 106, 74, 58],
    [154, 122, 86, 64],
    [192, 152, 108, 84],
    [230, 180, 130, 98],
    [271, 213, 151, 119],
    [321, 251, 177, 137],
    [367, 287, 203, 155],
    [425, 331, 241, 177],
    [458, 362, 258, 194],
    [520, 412, 292, 220],
    [586, 450, 322, 250],
    [644, 504, 364, 280],
    [718, 560, 394, 310],
    [792, 624, 442, 338],
    [858, 666, 482, 382],
    [929, 711, 509, 403],
    [1003, 779, 565, 439],
    [1091, 857, 611, 461],
    [1171, 911, 661, 511],
    [1273, 997, 715, 535],
    [1367, 1059, 751, 593],
    [1465, 1125, 805, 625],
    [1528, 1190, 868, 658],
    [1628, 1264, 908, 698],
    [1732, 1370, 982, 742],
    [1840, 1452, 1030, 790],
    [1952, 1538, 1112, 842],
    [2068, 1628, 1168, 898],
    [2188, 1722, 1228, 958],
    [2303, 1809, 1283, 983],
    [2431, 1911, 1351, 1051],
    [2563, 1989, 1423, 1093],
    [2699, 2099, 1499, 1139],
    [2809, 2213, 1579, 1219],
    [2953, 2331, 1663, 1273],
];

/// Version, level, and the SHA-256 of the SVG and of the PNG's [`image`] for
/// data that fills that capacity. The levels rotate; the rest of the 160 pairs were
/// compared outside the repository, to keep a debug run short.
const DIGESTS: [(usize, &str, &str, &str); 19] = [
    (
        1,
        "L",
        "a6e1b11517dc519193e3fd40ece203662d61445d094715f53b5eaa63681a4345",
        "b77bcdd5ef831d061bbb4a4981ba625a23eef0a69c82997e3e1413bf38dcf433",
    ),
    (
        2,
        "M",
        "d14a196e3ea4d052258e5bb8675b856085f6786108d9135b5a7d237d4fa2f687",
        "5ee45610a56320bcb9e1cf668d7ec0aa33e22d62e84af39e1b90b544350207ab",
    ),
    (
        3,
        "Q",
        "956e53e2c7a156491c1e00c1b706068987e46c784984dcc73115588da9a9982d",
        "6d3cf10adfdcd27dd5488332faa72bb0c6ebb0ed8bf0d173eb8c95f8595fd5fd",
    ),
    (
        4,
        "H",
        "d66c1bcfcf66e73346a54e0a3261a7fb385b21c25085d6fa3d2c142c07059623",
        "8b6e5387e69b17adf48bfe674aec2785d3a43e7634c7ca622267af1f40672849",
    ),
    (
        5,
        "L",
        "9a2f0269b4d1badaadfdfcf7627e48f205320abf69e3c92e34f66a362298be92",
        "84790a775a7d20d968a00ac42faefda67d076a2eb53349f94d1bf01dd866ed3c",
    ),
    (
        6,
        "M",
        "d6f4768079542f6123b92bb243ec74097ce416d0e8f1dc002fbc668a513da9a9",
        "660183b3aece650d7f05c81ac977fdcb983485068ebad2a610212c523b6cba92",
    ),
    (
        7,
        "Q",
        "158678a204a6451d95c8d35dde76202bba4982a1669c4a305465ed5f4ae096a6",
        "200544333ec4b5c8ac6dff1d7858560733aacb4e39ba619a99c97937739ffeeb",
    ),
    (
        8,
        "H",
        "bda347451648c38aa3aea969736cdbdeb4062bbbdef9c1decc496fb2d3351793",
        "8eac0f61545196a4220f570d416a46b5ea30f352683d44fd55a9b467574003f1",
    ),
    (
        9,
        "L",
        "f62e4883cec9e8a863f71a7c8f276820fa0a6c396a07bf4393a1ef2b6bc39c79",
        "bf788b45bd819b4339028dd8fa176e31bb67a7df86e24ee7348045ef575a32e6",
    ),
    (
        10,
        "M",
        "16a39e5fb8b5c3c416dd991bf53012b30df4bcbe95a6c01dd8f783dcd2ebab05",
        "c9adf97b52ad5b648f5b3085cd694ffc61abf86cf201e50e3b9f9086a8912ff0",
    ),
    (
        11,
        "Q",
        "c3cefab2895e2fab480140a1d085e933c9d894eefa846a1ec373a7d5e6d301d0",
        "cc3f54b9f52806f097d9e4e4c7d7e9de7ead53702d459abdd5edd6be656ecf3a",
    ),
    (
        12,
        "H",
        "5203f5b32a23b86ec6255f0fbee4c1555bbd1852af6f74f080d051c1050d2b59",
        "f9d750ce0b17353866a57d2c780a4c7b8ca36836c87d2b1f257130808ea667f1",
    ),
    (
        13,
        "L",
        "931c539fc9a4d8f1bca8a465231796c41ad6114a6f8d5ffc548280dc1c801594",
        "2f65ee7461baae0047812b32e18eeaa5546bd7f498a2b84757ea2a03e30d03e0",
    ),
    (
        14,
        "M",
        "449266dc63653b2291ef0d8e6a54e01e9553477a5619fe868586d0b7a7ee865e",
        "954b1e4c6c741358b32247b8df87c99e6bfe3711d1d752177b6690a9837ea6d4",
    ),
    (
        1,
        "M",
        "994195517473d6677f2956b66fc5f08919764802a84cc23a0aa4e4fb7757ed1d",
        "69c9e0f363c77503d5130b02cf5212ef74e2679d749c49350fbca36c7b3e7c66",
    ),
    (
        1,
        "Q",
        "5332045e24559e8a8d4ad83412805c713bbbff40aa8a81a8191f044aa11b4f4c",
        "6fd76759dd70b25119ac8d7dcf9687d84ecb50bbf7468c58c7a527b197314942",
    ),
    (
        1,
        "H",
        "fd08c6005989d8874b47140b07b55fdc7c7b3943592e38a33eb20d4391450652",
        "46be8e6ec646bb87f8a7da1229a06bb8f4fd81bc844e099192459b320ec4412f",
    ),
    (
        21,
        "M",
        "4d5624f6f95f7805adb57cb34e25bba516466d88f70cd067e199b4bcdc955c10",
        "572b60b4e14c8741f4b8e60d7cd633a885621803527e3548767c473c25560c19",
    ),
    (
        27,
        "Q",
        "7c379fdcfb8bed701e666ebc4f6e3da0163988d0639f70bfc1614de11f03599b",
        "a0979797beda6c2823f4cc949db3d56fa4a53be125b7d29a653c66b16d5b939c",
    ),
];

/// Printable ASCII that differs from row to row, so that every mask gets chosen.
fn payload(length: usize) -> String {
    let printable: Vec<char> = (' '..='~').collect();
    (0..length)
        .map(|i| printable[(i * 7 + i / 95) % printable.len()])
        .collect()
}

fn digest(bytes: &[u8]) -> String {
    bytes_to_hex(&sha256::compute(bytes))
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bytes, mut held, mut bits) = (Vec::new(), 0u32, 0);
    for symbol in text.trim_end_matches('=').chars() {
        held = held * 64 + u32::try_from(ALPHABET.find(symbol)?).ok()?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from(held >> bits).ok()?);
            held %= 1 << bits;
        }
    }
    Some(bytes)
}

/// What a PNG data URL shows: the header, then the inflated pixels. `None`
/// unless it is a PNG of exactly those two chunks and the end.
fn image(url: &str) -> Option<Vec<u8>> {
    let png = base64_decode(url.strip_prefix("data:image/png;base64,")?)?;
    let mut rest = png.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let mut chunks = Vec::new();
    while let Some((length, after)) = rest.split_first_chunk::<4>() {
        let length = usize::try_from(u32::from_be_bytes(*length)).ok()?;
        let (chunk, after) = after.split_at_checked(4 + length)?;
        chunks.push(chunk.split_at_checked(4)?);
        rest = after.get(4..)?;
    }
    let [(b"IHDR", header), (b"IDAT", data), (b"IEND", [])] = chunks[..] else {
        return None;
    };
    let mut image = header.to_vec();
    ZlibDecoder::new(data).read_to_end(&mut image).ok()?;
    Some(image)
}

#[test]
fn symbols_filled_to_capacity_match() {
    for (version, level, svg, png) in DIGESTS {
        let column = "LMQH".find(level).unwrap();
        let data = payload(CAPACITY[version - 1][column]);
        let made = qr_svg_string(&data, 400, "#000000", "#ffffff", level).unwrap();
        assert_eq!(
            digest(made.as_bytes()),
            svg,
            "SVG, version {version} {level}"
        );
        let made = qr_png_data_url(&data, 400, "#123456", "#fedcba", level).unwrap();
        assert_eq!(
            digest(&image(&made).unwrap()),
            png,
            "PNG, version {version} {level}"
        );
    }
}

#[test]
fn a_whole_png_shows_the_same_image() {
    let made = qr_png_data_url("Hello", 25, "#000000", "#ffffff", "M").unwrap();
    let before = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABkAAAAZCAIAAABLixI0AAAArElEQVR4nK1UQQ7AMAji/592l2XpENQmeljSFpGiHWIvEHvxckFFPmqQXwIXMTsFEoQ769dfQt5x1cgRF4B8x55LusMJE79kdwqnCBntfMH0ToMpR1TzojQXCclLWUN7nxNczrkkdVaFTJM1BJeEnpswY4GrPjrVDJYqSGDOR3oVMZn7UJfKJWP4tt2STWi5YFpZ+VVzFTua63cA+7xCDWpM/hPamsKvldjkegB3rKiQjbd6GAAAAABJRU5ErkJggg==";
    let shown = image(&made).unwrap();
    // 25 by 25 pixels: 13 header bytes, then a filter byte and 75 per row.
    assert_eq!(shown.len(), 13 + 25 * 76);
    assert_eq!(Some(shown), image(before));
}

#[test]
fn each_capacity_is_the_largest_input_its_level_takes() {
    for (level, name) in ["L", "M", "Q", "H"].into_iter().enumerate() {
        let largest = CAPACITY[39][level];
        assert!(qr_svg_string(&payload(largest), 400, "#000000", "#ffffff", name).is_ok());
        assert_eq!(
            qr_svg_string(&payload(largest + 1), 400, "#000000", "#ffffff", name),
            Err("Data too large for QR code".to_owned())
        );
    }
}
