//! UUID v3 provider matching `Faker\Provider\Uuid` and `Faker\Core\Uuid`.

use md5::{Digest, Md5};

use crate::generator::Generator;
use crate::rng::MT_RAND_MAX;

impl Generator {
    /// Generates a deterministic name-based MD5 UUID (version 3) (`Uuid::uuid` / `Core\Uuid::uuid3`).
    pub fn uuid(&mut self) -> String {
        let a = self.number_between(0, MT_RAND_MAX);
        let b = self.number_between(0, MT_RAND_MAX);
        let seed = format!("{a}#{b}");

        let digest = Md5::digest(seed.as_bytes());
        let byte = digest.as_slice();

        let t_lo = u32::from_be_bytes([byte[0], byte[1], byte[2], byte[3]]);
        let t_mi = u16::from_be_bytes([byte[4], byte[5]]);
        let mut t_hi = u16::from_be_bytes([byte[6], byte[7]]);
        let cs_hi = (byte[8] & 0x3f) | (1 << 7);
        let cs_lo = byte[9];

        t_hi &= 0x0fff;
        t_hi |= 3 << 12;

        format!(
            "{t_lo:08x}-{t_mi:04x}-{t_hi:04x}-{cs_hi:02x}{cs_lo:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            byte[10], byte[11], byte[12], byte[13], byte[14], byte[15]
        )
    }
}
