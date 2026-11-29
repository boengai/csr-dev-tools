//! Full outputs, compared with the ones React's `qrcode` package gave before
//! the split. Every expected value here came from a wasm-pack build of that
//! crate, not from this one.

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

/// Version, level, and the SHA-256 of the SVG and of the PNG data URL for data
/// that fills that capacity. The levels rotate; the rest of the 160 pairs were
/// compared outside the repository, to keep a debug run short.
const DIGESTS: [(usize, &str, &str, &str); 19] = [
    (
        1,
        "L",
        "a6e1b11517dc519193e3fd40ece203662d61445d094715f53b5eaa63681a4345",
        "aeeccf318f8912b96b49d4a6e6f10495b18a6e0ad84237e1ac0740f06c6bcae8",
    ),
    (
        2,
        "M",
        "d14a196e3ea4d052258e5bb8675b856085f6786108d9135b5a7d237d4fa2f687",
        "d7bb3111fc3b7a3eb6c248f619d559a799f7d32a46e1aab3da502541c168fe4c",
    ),
    (
        3,
        "Q",
        "956e53e2c7a156491c1e00c1b706068987e46c784984dcc73115588da9a9982d",
        "28204dfde2c1182a6e8c6ddbfb4b8f2da5920cc62e2cbd63e3216d45d094a871",
    ),
    (
        4,
        "H",
        "d66c1bcfcf66e73346a54e0a3261a7fb385b21c25085d6fa3d2c142c07059623",
        "98acd1e3062989a80e2c964c564d61961c05c56c791d45a1fcc370698eb97557",
    ),
    (
        5,
        "L",
        "9a2f0269b4d1badaadfdfcf7627e48f205320abf69e3c92e34f66a362298be92",
        "517fd23ff7a26703dc9b4fa4a2cc60110daac382dafbec27af0aacb236f9740b",
    ),
    (
        6,
        "M",
        "d6f4768079542f6123b92bb243ec74097ce416d0e8f1dc002fbc668a513da9a9",
        "d042afc35b8fb11dcd26bf649c928e7b70b1adda756a0ab7d9cf7d0a6f74bd38",
    ),
    (
        7,
        "Q",
        "158678a204a6451d95c8d35dde76202bba4982a1669c4a305465ed5f4ae096a6",
        "d0c208b6c668fe9102ed5d4da8744d69b94a563a5794a93fde85ec4d6a338c2c",
    ),
    (
        8,
        "H",
        "bda347451648c38aa3aea969736cdbdeb4062bbbdef9c1decc496fb2d3351793",
        "b8fc33e037ac07ae88a75f9a9fbf42e2eede5f1ff25e5f81d3426f06859f608a",
    ),
    (
        9,
        "L",
        "f62e4883cec9e8a863f71a7c8f276820fa0a6c396a07bf4393a1ef2b6bc39c79",
        "1c34dc849d1411ecf2a9791c6f3e273887be133b3a3fc9d19c0f76eea9f3ead9",
    ),
    (
        10,
        "M",
        "16a39e5fb8b5c3c416dd991bf53012b30df4bcbe95a6c01dd8f783dcd2ebab05",
        "9351972b09f83982ee9a42a10d6855d28c1968a7943d3adf17b5735a54ab497a",
    ),
    (
        11,
        "Q",
        "c3cefab2895e2fab480140a1d085e933c9d894eefa846a1ec373a7d5e6d301d0",
        "7368d128c3399cb5de0f6b05ab337d6fb702e527b9f7aecce13e1aac93446453",
    ),
    (
        12,
        "H",
        "5203f5b32a23b86ec6255f0fbee4c1555bbd1852af6f74f080d051c1050d2b59",
        "6a5571e0cba36cfd968ec3f0e427d8d2e38598fbe5d0f13f30a300ef9fdc5190",
    ),
    (
        13,
        "L",
        "931c539fc9a4d8f1bca8a465231796c41ad6114a6f8d5ffc548280dc1c801594",
        "5bd8ad7983aab7a746f1ecca713a20338a34198fe00c1942cba35efc2bbd8967",
    ),
    (
        14,
        "M",
        "449266dc63653b2291ef0d8e6a54e01e9553477a5619fe868586d0b7a7ee865e",
        "fec0924a15eb7836d061c8062c86fc76c98863cd318716d12b208eb288f55d35",
    ),
    (
        1,
        "M",
        "994195517473d6677f2956b66fc5f08919764802a84cc23a0aa4e4fb7757ed1d",
        "5340f5f81851bdba5190ee96cc0fed1102ebeed938fc817da8a52a4d78ad145e",
    ),
    (
        1,
        "Q",
        "5332045e24559e8a8d4ad83412805c713bbbff40aa8a81a8191f044aa11b4f4c",
        "02299c0d34c98bf19476aef37e61ef36cb588e2c389838f1deb020305ec1b844",
    ),
    (
        1,
        "H",
        "fd08c6005989d8874b47140b07b55fdc7c7b3943592e38a33eb20d4391450652",
        "1ee5116d7a6cd1391d2651c247839747a33eb7cfc6001e1883f8534335f97959",
    ),
    (
        21,
        "M",
        "4d5624f6f95f7805adb57cb34e25bba516466d88f70cd067e199b4bcdc955c10",
        "e8737440038ff49844cbe362e35c2969d454af00800bae2542bab90bd70be3a6",
    ),
    (
        27,
        "Q",
        "7c379fdcfb8bed701e666ebc4f6e3da0163988d0639f70bfc1614de11f03599b",
        "6003cba0544ea97fb3988a9e9cd3bb6cef9dc6eee17e5c98c2ff7ffc999e4d11",
    ),
];

/// Printable ASCII that differs from row to row, so that every mask gets chosen.
fn payload(length: usize) -> String {
    let printable: Vec<char> = (' '..='~').collect();
    (0..length)
        .map(|i| printable[(i * 7 + i / 95) % printable.len()])
        .collect()
}

fn digest(text: &str) -> String {
    bytes_to_hex(&sha256::compute(text.as_bytes()))
}

#[test]
fn symbols_filled_to_capacity_match() {
    for (version, level, svg, png) in DIGESTS {
        let column = "LMQH".find(level).unwrap();
        let data = payload(CAPACITY[version - 1][column]);
        let made = qr_svg_string(&data, 400, "#000000", "#ffffff", level).unwrap();
        assert_eq!(digest(&made), svg, "SVG, version {version} {level}");
        let made = qr_png_data_url(&data, 400, "#123456", "#fedcba", level).unwrap();
        assert_eq!(digest(&made), png, "PNG, version {version} {level}");
    }
}

#[test]
fn a_whole_png_data_url_matches() {
    assert_eq!(
        qr_png_data_url("Hello", 25, "#000000", "#ffffff", "M").unwrap(),
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABkAAAAZCAIAAABLixI0AAAArElEQVR4nK1UQQ7AMAji/592l2XpENQmeljSFpGiHWIvEHvxckFFPmqQXwIXMTsFEoQ769dfQt5x1cgRF4B8x55LusMJE79kdwqnCBntfMH0ToMpR1TzojQXCclLWUN7nxNczrkkdVaFTJM1BJeEnpswY4GrPjrVDJYqSGDOR3oVMZn7UJfKJWP4tt2STWi5YFpZ+VVzFTua63cA+7xCDWpM/hPamsKvldjkegB3rKiQjbd6GAAAAABJRU5ErkJggg=="
    );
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
