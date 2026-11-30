use crate::tables::{P_INIT, S_INIT};

pub(crate) struct Blowfish {
    p: [u32; 18],
    s: [[u32; 256]; 4],
}

impl Blowfish {
    pub(crate) fn new() -> Self {
        Self {
            p: P_INIT,
            s: S_INIT,
        }
    }

    /// Feistel F function
    #[inline]
    fn f(&self, x: u32) -> u32 {
        let [b0, b1, b2, b3] = x.to_be_bytes().map(usize::from);
        ((self.s[0][b0].wrapping_add(self.s[1][b1])) ^ self.s[2][b2]).wrapping_add(self.s[3][b3])
    }

    /// Encrypt a 64-bit block (two 32-bit halves), returning (l, r)
    pub(crate) fn encrypt(&self, mut l: u32, mut r: u32) -> (u32, u32) {
        for i in 0..16 {
            l ^= self.p[i];
            r ^= self.f(l);
            core::mem::swap(&mut l, &mut r);
        }
        core::mem::swap(&mut l, &mut r);
        r ^= self.p[16];
        l ^= self.p[17];
        (l, r)
    }

    /// Reads a 32-bit big-endian word from a key, cycling through it
    #[inline]
    fn key_word(key: &[u8], offset: usize) -> u32 {
        u32::from_be_bytes(std::array::from_fn(|i| key[(offset + i) % key.len()]))
    }

    /// `expand_key`: XOR P with cycled key bytes, then encrypt pairs through P and all S-boxes
    /// The initial l, r carry state in from caller (used in eksblowfish)
    fn expand_key_with_state(&mut self, key: &[u8], mut l: u32, mut r: u32) -> (u32, u32) {
        // XOR P-array with cycled key
        for (i, subkey) in self.p.iter_mut().enumerate() {
            *subkey ^= Self::key_word(key, i * 4);
        }
        // Encrypt pairs through P-array
        for i in (0..18).step_by(2) {
            (l, r) = self.encrypt(l, r);
            self.p[i] = l;
            self.p[i + 1] = r;
        }
        // Encrypt pairs through each S-box
        for si in 0..4 {
            for i in (0..256).step_by(2) {
                (l, r) = self.encrypt(l, r);
                self.s[si][i] = l;
                self.s[si][i + 1] = r;
            }
        }
        (l, r)
    }

    /// `expand_key`: standard Blowfish key expansion (l=0, r=0 start)
    pub(crate) fn expand_key(&mut self, key: &[u8]) {
        self.expand_key_with_state(key, 0, 0);
    }

    /// Eksblowfish key schedule (used by bcrypt)
    /// Algorithm from the bcrypt paper by Provos and Mazieres
    pub(crate) fn eks_setup(&mut self, cost: u32, salt: &[u8; 16], key: &[u8]) {
        // Step 1: XOR P with key (no salt, no encrypt yet)
        for (i, subkey) in self.p.iter_mut().enumerate() {
            *subkey ^= Self::key_word(key, i * 4);
        }

        // Step 2: expand_state with salt
        // Each pair uses successive 8-byte halves of the salt (16 bytes cycled)
        let salt_word = |idx: usize| -> u32 {
            let base = (idx * 4) % 16;
            u32::from_be_bytes([salt[base], salt[base + 1], salt[base + 2], salt[base + 3]])
        };

        let mut l = 0u32;
        let mut r = 0u32;
        let mut salt_idx = 0usize;

        // Encrypt P-array pairs using salt XOR
        for i in (0..18).step_by(2) {
            l ^= salt_word(salt_idx);
            salt_idx += 1;
            r ^= salt_word(salt_idx);
            salt_idx += 1;
            (l, r) = self.encrypt(l, r);
            self.p[i] = l;
            self.p[i + 1] = r;
        }

        // Encrypt S-box pairs using salt XOR
        for si in 0..4 {
            for i in (0..256).step_by(2) {
                l ^= salt_word(salt_idx);
                salt_idx += 1;
                r ^= salt_word(salt_idx);
                salt_idx += 1;
                (l, r) = self.encrypt(l, r);
                self.s[si][i] = l;
                self.s[si][i + 1] = r;
            }
        }

        // Step 3: 2^cost rounds of expand_key(key) then expand_key(salt)
        // A hash being checked can name any cost up to 99. Past 63 the shift
        // wraps, as in the release wasm build, where a debug build would panic.
        let rounds = 1u64.wrapping_shl(cost);
        for _ in 0..rounds {
            self.expand_key(key);
            self.expand_key(salt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_produces_nonzero() {
        let bf = Blowfish::new();
        let (l, r) = bf.encrypt(0, 0);
        // Encrypting zeros should not produce zeros with initialized state
        assert!(
            l != 0 || r != 0,
            "encrypt(0,0) should produce non-zero output"
        );
    }

    #[test]
    fn encrypt_is_deterministic() {
        let bf = Blowfish::new();
        let (l1, r1) = bf.encrypt(0x1234_5678, 0xdead_beef);
        let (l2, r2) = bf.encrypt(0x1234_5678, 0xdead_beef);
        assert_eq!(l1, l2);
        assert_eq!(r1, r2);
    }

    #[test]
    fn encrypt_different_inputs_differ() {
        let bf = Blowfish::new();
        let (l1, r1) = bf.encrypt(0, 0);
        let (l2, r2) = bf.encrypt(1, 0);
        assert!(l1 != l2 || r1 != r2);
    }

    /// Known Blowfish test vector from the Blowfish specification:
    /// Key: all-zeros 8 bytes, plaintext: (0, 0)
    /// After key schedule with zero key: ciphertext should be `(0x4EF9_9745, 0x6198_DD78)`
    #[test]
    fn blowfish_standard_test_vector() {
        let mut bf = Blowfish::new();
        // Set up with zero key (standard Blowfish, not bcrypt's eks_setup)
        bf.expand_key(&[0u8; 8]);
        let (l, r) = bf.encrypt(0, 0);
        assert_eq!(l, 0x4EF9_9745, "L should be 0x4EF9_9745, got 0x{l:08X}");
        assert_eq!(r, 0x6198_DD78, "R should be 0x6198_DD78, got 0x{r:08X}");
    }
}
