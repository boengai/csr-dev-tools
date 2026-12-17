//! Whole outputs, compared with the ones React's `qrcode` package gave before
//! the split. Every expected value here came from that crate's own build, not
//! from this one. They were taken again after `main` fixed the quiet zone and
//! the second copy of the format bits (#490), from the crate as `main` has it.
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
        "90486be4c6cc5cb45f3a6aff1b7fd7b022354b801ed470a37eb41f19c15c1740",
        "1f068a1f867efc6adc9aca7c1d5f25826ed079a47a52ec5fee769628719e66d0",
    ),
    (
        2,
        "M",
        "b58e07e5287ca15798061bd101dae6b4770de49d8bbec570d2533cf27b0019cf",
        "e0018675f5a810bfa6749ff4fc875c80f7ef6cbe33e537062e56102d39dcdcf4",
    ),
    (
        3,
        "Q",
        "f3de56a4f0c0de9c119ca80122010efba74da88a6e9dde44feaed972af0c3b9b",
        "87dd8b3db758691ad7d02253531652df0c81f20b01b882184f867be4041f6dca",
    ),
    (
        4,
        "H",
        "e722b270fb3f2847fc167a867153ef829ecbc89173ddb0f76f20f127ccd38edd",
        "a0cde8f6a1a72dc6d25d6209354a13b6f769923778a28a9ae27ff12ff8d8d1bb",
    ),
    (
        5,
        "L",
        "1a3e30f3676a28881c14c6a3a0b30711ed60dc67615b7c22b4b5a6fc9949bf73",
        "1defec46aeef90be1cb9ceee38621904993329c0b3bf112d42673a72d141e31e",
    ),
    (
        6,
        "M",
        "a1002469afdc2638dbefb0c35c30bfeb7d16cbfc4a06fb4764d1bc9a004dd5a7",
        "5479a819adb2d8da2e956196bdaef9ed4cdb3b5e34d5d54d38ddcfea3c03d7ce",
    ),
    (
        7,
        "Q",
        "b5bbada7daa9186a5869985519276d2cd5154a07d969ea7c05e3fb81b30ae3d2",
        "b533f1a75e35409625370b7e46cc8babfee17a55e03f40ea914660486aee54d3",
    ),
    (
        8,
        "H",
        "9902a093d249dc7bfd905e809790fea0c63f6dc429c1ca0924473fc8dbd64227",
        "da5d4969c1d105ab39632a867da021c2ee418d77d5f713851aa398ab2a5b1b53",
    ),
    (
        9,
        "L",
        "8c5cfa28c1db53233ff4a9eb9463ade20a2c878f0a64a2f5a39917c86a59286c",
        "677eed77708966f3b5681e21b69b93062b306d5e19c8194a400170a7794f433c",
    ),
    (
        10,
        "M",
        "9be25d69dec980a66ba80fe47c046123425c9aa5e1d7db2870794b826c7f7463",
        "e2166904d6ca8fe3cddd7fdb709384613e8d5717f22e229512c0b30ba25f5167",
    ),
    (
        11,
        "Q",
        "9b338d2c2767b7dbf7c2e56b027b715504dd7113c658ae2207516beaf30c3791",
        "5a4aa804f3f0791a99065647bb9faadb71cba222193422743055af820a486a47",
    ),
    (
        12,
        "H",
        "9ae773ed5a3d2415def9c736e1fdea9f8e59364192c67975d8321bbcb18d255b",
        "0b7b9fe79b340bb1d6972dfe2e60b71ed7654dd911e30e792b34223953b4b6de",
    ),
    (
        13,
        "L",
        "b4134f7b08e112c7beb90bc3ada72de7bf47f9f1dc5c0c3f6af7ba6d076dfb38",
        "f772587d07a09b84b36be754da30cf28dfc4a94fdf331c0e36f67b6c9210be98",
    ),
    (
        14,
        "M",
        "b7fc9acc6368222dbf5e73b2f210e0c78527859d04ad1d52f347eabc72159b3b",
        "0eb4b3752de6bb09f020906e7d0af7a31fef31383de25e66d631bb487f1351c7",
    ),
    (
        1,
        "M",
        "869599934478cb369f37cf508702dacfa432433f333dc56994ac113b5c2458fc",
        "bee090168dd382c4da9a8912448478ce9ffd6687791b229684033c8448fa3de6",
    ),
    (
        1,
        "Q",
        "c5368d714eeb18ab07093e0cecb0484f418338c3754b9d8e5a82c19bfcf2128c",
        "6d00affa6985f467d89da356ad36a2deb69c75852555ba71f2cb9cdcbd232ebf",
    ),
    (
        1,
        "H",
        "8081735e285aeeef60803c0981f254663ab62100d7b70ef8746842282c91ae94",
        "ba28fa8d3a57f6c5188a042e81d1ba811d45e2b53ca0cd64acdce5401ac5a6c2",
    ),
    (
        21,
        "M",
        "e136b73eb6d1cbb396a88dc61c4c0e6522ed186daf830b22aea897840aefa985",
        "457264e3753c9a864fd4fac8e28fa74f16af1f7758bdad0241ab2b072d540145",
    ),
    (
        27,
        "Q",
        "3979931ba6c7c544775a42f5b7fcd72bf91772f179553269287e4ad21da01608",
        "18683347df9c54164e5b83b9237515899680de6578c3f4419159031fa4331218",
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
    let before = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABkAAAAZCAIAAABLixI0AAAArElEQVR4nK1UQQ7AIAzi/5/uLssygVJN7GGJitDSOtS9QN2Llwsu9GhAfhdYpNkJSBDur5+/hDzjysgtLgBa48xl3eELO37Z7gSnCFnjfKHpnQfTHaMmNSpm4aJEdGk1vPdBU72DtNJzacmjhuGy0P8mmrHAUR+7rBlss6AEy3VTy5znvlxRKlmbb7tbsgkjF5pWJr8yV9jxXMsB2udVblBr5z/hrQl+XYmbXA+kf6iQpqDCSwAAAABJRU5ErkJggg==";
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
