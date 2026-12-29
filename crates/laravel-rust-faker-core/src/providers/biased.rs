//! Biased number provider matching `Faker\Provider\Biased`.

use crate::error::{FakerError, Result};
use crate::generator::Generator;
use crate::rng::MT_RAND_MAX;

/// Maximum rejection-sampling draws allowed for [`Generator::biased_number_between`].
const MAX_BIASED_ITERATIONS: usize = 100_000;

/// Built-in distribution functions for [`Generator::biased_number_between`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum BiasedFn {
    /// Square-root bias favoring higher numbers (`'sqrt'`, Faker's default).
    #[default]
    Sqrt,
    /// Constant `1.0` (`Biased::unbiased`).
    Unbiased,
    /// `1.0 - x`, favoring lower numbers (`Biased::linearLow`).
    LinearLow,
    /// `x`, favoring higher numbers (`Biased::linearHigh`).
    LinearHigh,
}

impl BiasedFn {
    /// Evaluates the bias density at `x ∈ [0.0, 1.0]`.
    #[must_use]
    pub fn eval(self, x: f64) -> f64 {
        match self {
            Self::Sqrt => x.sqrt(),
            Self::Unbiased => 1.0,
            Self::LinearLow => 1.0 - x,
            Self::LinearHigh => x,
        }
    }
}

impl Generator {
    /// Returns a biased integer in `min..=max` using a built-in [`BiasedFn`] (`Biased::biasedNumberBetween`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `min > max`.
    pub fn biased_number_between(&mut self, min: i64, max: i64, func: BiasedFn) -> Result<i64> {
        self.biased_number_between_with(min, max, |x| func.eval(x))
    }

    /// Returns a biased integer in `min..=max` using a custom closure `f: FnMut(f64) -> f64`.
    ///
    /// Matches PHP's rejection-sampling loop: `x = mt_rand() / mt_getrandmax()`,
    /// `y = mt_rand() / (mt_getrandmax() + 1)` until `f(x) >= y`, bounded to prevent infinite loops.
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `min > max` or [`FakerError::Overflow`] if the
    /// bias function never accepts within the iteration cap.
    pub fn biased_number_between_with<F>(&mut self, min: i64, max: i64, mut f: F) -> Result<i64>
    where
        F: FnMut(f64) -> f64,
    {
        if min > max {
            return Err(FakerError::invalid_argument(
                "min must be less than or equal to max",
            ));
        }
        let max_f = MT_RAND_MAX as f64;
        let max_plus_one_f = (MT_RAND_MAX + 1) as f64;
        for _ in 0..MAX_BIASED_ITERATIONS {
            let x = (self.rng.mt_rand() as f64) / max_f;
            let y = (self.rng.mt_rand() as f64) / max_plus_one_f;
            if f(x) >= y {
                let span = (i128::from(max) - i128::from(min) + 1) as f64;
                return Ok(((x * span + (min as f64)).floor() as i64).clamp(min, max));
            }
        }
        Err(FakerError::Overflow {
            max_retries: MAX_BIASED_ITERATIONS,
            kind: "biased",
        })
    }
}
