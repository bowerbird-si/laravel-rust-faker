//! Deterministic Mersenne Twister (`MT19937`) reproducing PHP 8.3+ `mt_srand`/`mt_rand`.
//!
//! Implemented from the public Matsumoto & Nishimura (1998, 2002) MT19937 specification
//! and PHP's observable `MT_RAND_MT19937` range-scaling behaviour (`mt_rand()`,
//! `mt_rand($min, $max)` for both 32-bit and 64-bit spans).

/// Maximum value returned by `mt_rand()` with no arguments (`2^31 - 1`).
pub const MT_RAND_MAX: i64 = 2_147_483_647;

const N: usize = 624;
const M: usize = 397;
const MATRIX_A: u32 = 0x9908_b0df;
const UPPER_MASK: u32 = 0x8000_0000;
const LOWER_MASK: u32 = 0x7fff_ffff;
const INIT_MULTIPLIER: u32 = 1_812_433_253;

/// Deterministic PRNG matching PHP's `mt_srand($seed, MT_RAND_MT19937)` and `mt_rand()`.
#[derive(Clone, Debug)]
pub struct PhpMt19937 {
    state: [u32; N],
    index: usize,
}

impl PhpMt19937 {
    /// Creates a generator seeded with `seed` (truncated to the low 32 bits, matching PHP).
    #[must_use]
    pub fn from_seed(seed: i64) -> Self {
        let mut rng = Self {
            state: [0; N],
            index: N,
        };
        rng.seed(seed);
        rng
    }

    /// Creates a generator seeded from OS entropy via `getrandom`.
    #[must_use]
    pub fn from_entropy() -> Self {
        let mut bytes = [0u8; 4];
        if getrandom::fill(&mut bytes).is_err() {
            let fallback = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0x5eed_cafe, |d| d.subsec_nanos());
            return Self::from_seed(i64::from(fallback));
        }
        Self::from_seed(i64::from(u32::from_ne_bytes(bytes)))
    }

    /// Re-seeds the generator using the low 32 bits of `seed` (matches PHP `mt_srand($seed, MT_RAND_MT19937)`).
    pub fn seed(&mut self, seed: i64) {
        self.state[0] = (seed as u64 & 0xffff_ffff) as u32;
        for i in 1..N {
            let prev = self.state[i - 1];
            self.state[i] = INIT_MULTIPLIER
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        self.index = N;
    }

    /// Re-seeds the generator from OS entropy (matches PHP `mt_srand()` with no seed).
    pub fn seed_random(&mut self) {
        *self = Self::from_entropy();
    }

    /// Generates the next tempered 32-bit unsigned word.
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        if self.index >= N {
            self.twist();
        }
        let mut y = self.state[self.index];
        self.index += 1;

        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    /// Generates a 31-bit non-negative integer in `0..=2_147_483_647` (matches PHP `mt_rand()`).
    #[inline]
    pub fn mt_rand(&mut self) -> i64 {
        i64::from(self.next_u32() >> 1)
    }

    /// Generates an unbiased integer in `min..=max` matching PHP 8.3+ `mt_rand($min, $max)`.
    ///
    /// If `min > max`, the bounds are swapped (matching Faker's `numberBetween`).
    #[inline]
    pub fn mt_rand_range(&mut self, min: i64, max: i64) -> i64 {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let umax = hi.abs_diff(lo);

        if umax <= u64::from(u32::MAX) {
            let umax32 = umax as u32;
            if umax32 == u32::MAX {
                return lo.wrapping_add(i64::from(self.next_u32()));
            }
            let buckets = u64::from(umax32) + 1;
            let rem = (u64::from(u32::MAX) - u64::from(umax32)) % buckets;
            let limit = u32::MAX - (rem as u32);
            loop {
                let r = self.next_u32();
                if r <= limit {
                    return lo.wrapping_add((u64::from(r) % buckets) as i64);
                }
            }
        }

        if umax == u64::MAX {
            let low = u64::from(self.next_u32());
            let high = u64::from(self.next_u32());
            let r = low | (high << 32);
            return (lo as i128 + i128::from(r)) as i64;
        }

        let buckets = umax + 1;
        let rem = (u64::MAX - umax) % buckets;
        let limit = u64::MAX - rem;
        loop {
            let low = u64::from(self.next_u32());
            let high = u64::from(self.next_u32());
            let r = low | (high << 32);
            if r <= limit {
                return (lo as i128 + i128::from(r % buckets)) as i64;
            }
        }
    }

    fn twist(&mut self) {
        for i in 0..N {
            let y = (self.state[i] & UPPER_MASK) | (self.state[(i + 1) % N] & LOWER_MASK);
            let mag = if (y & 1) != 0 { MATRIX_A } else { 0 };
            self.state[i] = self.state[(i + M) % N] ^ (y >> 1) ^ mag;
        }
        self.index = 0;
    }
}

impl Default for PhpMt19937 {
    fn default() -> Self {
        Self::from_entropy()
    }
}
