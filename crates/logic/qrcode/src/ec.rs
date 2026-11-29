//! GF(256) arithmetic and Reed-Solomon error correction for QR codes, over the
//! QR code polynomial 0x11D (x^8 + x^4 + x^3 + x^2 + 1).

/// 0x11D without its x^8 term, which falls off the top of a byte.
const GF_POLY_LOW: u8 = 0x1D;

/// GF(256) exponent table: `GF_EXP[i]` = alpha^i
const GF_EXP: [u8; 512] = {
    let mut table = [0u8; 512];
    let mut value: u8 = 1;
    let mut i = 0;
    // The powers repeat every 255, so the upper half doubles the lower one and
    // a sum of two logarithms needs no modulo.
    while i < 512 {
        table[i] = value;
        let carries = value & 0x80 != 0;
        value <<= 1;
        if carries {
            value ^= GF_POLY_LOW;
        }
        i += 1;
    }
    table
};

/// GF(256) logarithm table: `GF_LOG[alpha^i]` = i
const GF_LOG: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut i: u8 = 0;
    while i < 255 {
        table[GF_EXP[i as usize] as usize] = i;
        i += 1;
    }
    table
};

/// Multiply two GF(256) elements using log/exp tables.
fn gf_mul(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        return 0;
    }
    let log_a = GF_LOG[a as usize] as usize;
    let log_b = GF_LOG[b as usize] as usize;
    GF_EXP[log_a + log_b]
}

/// Build the Reed-Solomon generator polynomial of given degree.
/// Returns coefficients in descending order (highest degree first).
fn generator_poly(degree: usize) -> Vec<u8> {
    let mut poly = vec![1u8]; // Start with [1] meaning "1"

    for &alpha_i in &GF_EXP[..degree] {
        // Multiply by (x - alpha^i), which is (x + alpha^i) in GF(256)
        let mut new_poly = vec![0u8; poly.len() + 1];
        for (j, &coefficient) in poly.iter().enumerate() {
            new_poly[j] ^= coefficient; // * x term
            new_poly[j + 1] = gf_mul(coefficient, alpha_i); // * alpha^i term
        }
        poly = new_poly;
    }

    poly
}

/// Compute Reed-Solomon error correction codewords.
/// Returns `ec_count` EC codewords for the given data.
pub(crate) fn rs_encode(data: &[u8], ec_count: usize) -> Vec<u8> {
    let gp = generator_poly(ec_count);

    // Polynomial long division
    let mut remainder = vec![0u8; ec_count];
    for &byte in data {
        let factor = byte ^ remainder[0];
        // Shift remainder left by 1
        remainder.rotate_left(1);
        remainder[ec_count - 1] = 0;
        // XOR with generator * factor
        for (slot, &coefficient) in remainder.iter_mut().zip(&gp[1..]) {
            *slot ^= gf_mul(coefficient, factor);
        }
    }

    remainder
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shift-and-add multiplication, reduced by 0x11D: no tables.
    fn long_multiply(a: u8, b: u8) -> u8 {
        let mut shifted = u16::from(a);
        let mut product = 0;
        for bit in 0..8 {
            if b & (1 << bit) != 0 {
                product ^= shifted;
            }
            shifted <<= 1;
            if shifted & 0x100 != 0 {
                shifted ^= 0x11D;
            }
        }
        u8::try_from(product).unwrap()
    }

    #[test]
    fn gf_mul_identity() {
        for a in 0..=u8::MAX {
            assert_eq!(gf_mul(a, 1), a, "a * 1 should equal a for a={a}");
        }
    }

    #[test]
    fn gf_mul_zero() {
        for a in 0..=u8::MAX {
            assert_eq!(gf_mul(a, 0), 0, "a * 0 should equal 0 for a={a}");
        }
    }

    #[test]
    fn gf_mul_matches_long_multiplication_for_every_pair() {
        for a in 0..=u8::MAX {
            for b in 0..=u8::MAX {
                assert_eq!(gf_mul(a, b), long_multiply(a, b), "{a} * {b}");
            }
        }
    }

    #[test]
    fn generator_polynomials_match_the_standard() {
        assert_eq!(generator_poly(1), [1, 1]);
        assert_eq!(generator_poly(2), [1, 3, 2]);
        assert_eq!(generator_poly(7), [1, 127, 122, 154, 164, 11, 68, 117]);
        assert_eq!(
            generator_poly(10),
            [1, 216, 194, 159, 111, 199, 94, 95, 113, 157, 193]
        );
    }

    #[test]
    fn rs_encode_known_vector() {
        // QR V1-M known test vector
        let data = [
            32, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17,
        ];
        let ec = rs_encode(&data, 10);
        assert_eq!(ec, vec![196, 35, 39, 119, 235, 215, 231, 226, 93, 23]);
    }

    #[test]
    fn every_codeword_vanishes_at_the_generator_roots() {
        let data: Vec<u8> = (0..120).collect();
        for count in [1, 7, 18, 30] {
            let mut codeword = data.clone();
            codeword.extend(rs_encode(&data, count));
            assert_eq!(codeword.len(), data.len() + count);
            for &root in &GF_EXP[..count] {
                let value = codeword
                    .iter()
                    .fold(0, |value, &next| long_multiply(value, root) ^ next);
                assert_eq!(value, 0, "{count} codewords, root {root}");
            }
        }
    }
}
