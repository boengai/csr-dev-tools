//! SHA-1 following FIPS 180-4, for the Hash Generator's `SHA-1`. `main` takes
//! it from the browser's `crypto.subtle`, which Rust has no stand-in for.

const INIT_H: [u32; 5] = [
    0x6745_2301,
    0xefcd_ab89,
    0x98ba_dcfe,
    0x1032_5476,
    0xc3d2_e1f0,
];

/// The message padded to a multiple of 64 bytes: a `1` bit, zeros, and the
/// message's length in bits as a big-endian `u64`.
fn pad(message: &[u8]) -> Vec<u8> {
    let bit_len = (message.len() as u64).wrapping_mul(8);
    let padded_len = (message.len() + 9).div_ceil(64) * 64;
    let mut padded = Vec::with_capacity(padded_len);
    padded.extend_from_slice(message);
    padded.push(0x80);
    padded.resize(padded_len - 8, 0x00);
    padded.extend_from_slice(&bit_len.to_be_bytes());
    padded
}

/// One round of FIPS 180-4 §6.1.2: the working variables after `word`, the
/// round's word of the message schedule, at round `index`.
#[expect(
    clippy::many_single_char_names,
    reason = "a to e are the names FIPS 180-4 gives the working variables"
)]
fn round(index: usize, [a, b, c, d, e]: [u32; 5], word: u32) -> [u32; 5] {
    let (f, k) = match index {
        // Ch(b, c, d) and Maj(b, c, d) are written so that no `|` can become
        // a `^` without changing the result, as it can in the standard's form.
        0..=19 => (d ^ (b & (c ^ d)), 0x5a82_7999),
        20..=39 => (b ^ c ^ d, 0x6ed9_eba1),
        40..=59 => ((b | c) & (b | d) & (c | d), 0x8f1b_bcdc),
        _ => (b ^ c ^ d, 0xca62_c1d6),
    };
    let next = a
        .rotate_left(5)
        .wrapping_add(f)
        .wrapping_add(e)
        .wrapping_add(k)
        .wrapping_add(word);
    [next, a, b.rotate_left(30), c, d]
}

/// The SHA-1 digest of `message`.
pub(crate) fn compute(message: &[u8]) -> [u8; 20] {
    let mut h = INIT_H;
    for block in pad(message).as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for (word, bytes) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *word = u32::from_be_bytes(*bytes);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let mut working = h;
        for (i, &word) in w.iter().enumerate() {
            working = round(i, working, word);
        }
        for (state, round) in h.iter_mut().zip(working) {
            *state = state.wrapping_add(round);
        }
    }
    let mut digest = [0u8; 20];
    for (bytes, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(h) {
        *bytes = word.to_be_bytes();
    }
    digest
}

#[cfg(test)]
mod tests {
    use super::*;
    use logic_shared::bytes_to_hex;

    fn hex(input: &[u8]) -> String {
        bytes_to_hex(&compute(input))
    }

    #[test]
    fn sha1_empty() {
        assert_eq!(hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    }

    #[test]
    fn sha1_fips_180_examples() {
        assert_eq!(hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
        );
    }

    #[test]
    fn sha1_one_million_a() {
        assert_eq!(
            hex(&vec![b'a'; 1_000_000]),
            "34aa973cd4c4daa4f61eeb2bdbad27316534016f"
        );
    }

    #[test]
    fn sha1_words() {
        assert_eq!(hex(b"hello"), "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d");
        assert_eq!(hex(b"test"), "a94a8fe5ccb19ba61c4c0873d391e987982fbbd3");
        assert_eq!(
            hex(b"The quick brown fox jumps over the lazy dog"),
            "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12"
        );
    }

    /// Both sides of each point where the padding takes another block.
    #[test]
    fn sha1_padding_boundaries() {
        let cases = [
            (55, "c1c8bbdc22796e28c0e15163d20899b65621d65a"),
            (56, "c2db330f6083854c99d4b5bfb6e8f29f201be699"),
            (63, "03f09f5b158a7a8cdad920bddc29b81c18a551f5"),
            (64, "0098ba824b5c16427bd7a1122a5a442a25ec644d"),
            (65, "11655326c708d70319be2610e8a57d9a5b959d3b"),
            (119, "ee971065aaa017e0632a8ca6c77bb3bf8b1dfc56"),
            (120, "f34c1488385346a55709ba056ddd08280dd4c6d6"),
        ];
        for (len, digest) in cases {
            assert_eq!(hex(&vec![b'a'; len]), digest, "{len} bytes");
        }
    }

    #[test]
    fn padding_ends_with_the_length_in_bits() {
        let padded = pad(b"abc");
        assert_eq!(padded.len(), 64);
        assert_eq!(padded[3], 0x80);
        assert_eq!(padded[4..56], [0; 52]);
        assert_eq!(padded[56..], 24u64.to_be_bytes());
    }
}
