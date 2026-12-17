//! SHA-384 implementation — SHA-512 with different IVs, truncated to 384 bits.

use crate::sha512;

const INIT_H: [u64; 8] = [
    0xcbbb_9d5d_c105_9ed8,
    0x629a_292a_367c_d507,
    0x9159_015a_3070_dd17,
    0x152f_ecd8_f70e_5939,
    0x6733_2667_ffc0_0b31,
    0x8eb4_4a87_6858_1511,
    0xdb0c_2e0d_64f9_8fa7,
    0x47b5_481d_befa_4fa4,
];

pub fn compute(message: &[u8]) -> [u8; 48] {
    let full = sha512::compute_with_init(message, &INIT_H);
    let mut digest = [0u8; 48];
    digest.copy_from_slice(&full[..48]);
    digest
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytes_to_hex;

    #[test]
    fn sha384_empty() {
        let digest = compute(b"");
        assert_eq!(
            bytes_to_hex(&digest),
            "38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1da274edebfe76f65fbd51ad2f14898b95b"
        );
    }

    #[test]
    fn sha384_abc() {
        let digest = compute(b"abc");
        assert_eq!(
            bytes_to_hex(&digest),
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"
        );
    }

    #[test]
    fn sha384_hello() {
        assert_eq!(
            bytes_to_hex(&compute(b"hello")),
            "59e1748777448c69de6b800d7a33bbfb9ff1b463e44354c3553bcdb9c666fa90125a3c79f90397bdf5f6a13de828684f"
        );
    }

    #[test]
    fn sha384_large_input() {
        assert_eq!(
            bytes_to_hex(&compute(&[b'a'; 10_000])),
            "2bca3b131bb7e922bcd1de98c44786d32e6b6b2993e69c4987edf9dd49711eb501f0e98ad248d839f6bf9e116e25a97c"
        );
    }

    // The longest message whose length field fits its block, the first that
    // spills into another, and exactly one block.
    #[test]
    fn sha384_padding_boundaries() {
        assert_eq!(
            bytes_to_hex(&compute(&[b'a'; 111])),
            "3c37955051cb5c3026f94d551d5b5e2ac38d572ae4e07172085fed81f8466b8f90dc23a8ffcdea0b8d8e58e8fdacc80a"
        );
        assert_eq!(
            bytes_to_hex(&compute(&[b'a'; 112])),
            "187d4e07cb306103c69967bf544d0dfbe9042577599c73c330abc0cb64c61236d5ed565ee19119d8c31779a38f791fcd"
        );
        assert_eq!(
            bytes_to_hex(&compute(&[b'a'; 128])),
            "edb12730a366098b3b2beac75a3bef1b0969b15c48e2163c23d96994f8d1bef760c7e27f3c464d3829f56c0d53808b0b"
        );
    }
}
