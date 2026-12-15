//! Modifiers matching `Faker\UniqueGenerator`, `Faker\ChanceGenerator`, and `Faker\ValidGenerator`.

use std::fmt::Display;

use crate::error::{FakerError, Result};
use crate::generator::Generator;

/// Default maximum retry count for [`Generator::unique`] and [`Generator::valid`] (`10_000`, matching PHP).
pub const DEFAULT_MAX_RETRIES: usize = 10_000;

/// Hard upper bound on retry counts accepted by [`Generator::unique_with_retries`] and
/// [`Generator::valid_with_retries`] to prevent unbounded loops.
pub const MAX_ALLOWED_RETRIES: usize = 100_000;

/// Proxy returning only values not previously produced for a given formatter key (`Faker\UniqueGenerator`).
pub struct UniqueGenerator<'a> {
    generator: &'a mut Generator,
    max_retries: usize,
}

impl<'a> UniqueGenerator<'a> {
    pub(crate) fn new(generator: &'a mut Generator, max_retries: usize) -> Self {
        Self {
            generator,
            max_retries: max_retries.clamp(1, MAX_ALLOWED_RETRIES),
        }
    }

    /// Calls `produce` under the tracking `key` until a value not previously returned is found.
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if no unique value is produced within `max_retries` attempts.
    pub fn next<T, F>(&mut self, key: &str, mut produce: F) -> Result<T>
    where
        T: Display,
        F: FnMut(&mut Generator) -> Result<T>,
    {
        for _ in 0..self.max_retries {
            let candidate = produce(self.generator)?;
            let serialized = candidate.to_string();
            let seen = self.generator.unique_seen.entry(key.to_owned()).or_default();
            if seen.insert(serialized) {
                return Ok(candidate);
            }
        }
        Err(FakerError::Overflow {
            max_retries: self.max_retries,
            kind: "unique",
        })
    }

    /// Calls a dynamic formatter by name and guarantees a unique string result (`UniqueGenerator::__call`).
    ///
    /// # Errors
    /// Returns [`FakerError::UnknownFormat`] or [`FakerError::Overflow`].
    pub fn format(&mut self, name: &str) -> Result<String> {
        self.next(name, |g| g.format(name))
    }

    /// Unique digit in `0..=9` (`unique()->randomDigit()`).
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] once all 10 digits have been returned.
    pub fn random_digit(&mut self) -> Result<i64> {
        self.next("randomDigit", |g| Ok(g.random_digit()))
    }

    /// Unique integer in `min..=max` (`unique()->numberBetween($min, $max)`).
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if the range is exhausted within `max_retries`.
    pub fn number_between(&mut self, min: i64, max: i64) -> Result<i64> {
        self.next("numberBetween", |g| Ok(g.number_between(min, max)))
    }

    /// Unique lorem word (`unique()->word()`).
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if no unseen word is drawn within `max_retries`.
    pub fn word(&mut self) -> Result<String> {
        self.next("word", |g| Ok(g.word()))
    }

    /// Unique full name (`unique()->name()`).
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if no unseen name is drawn within `max_retries`.
    pub fn name(&mut self) -> Result<String> {
        self.next("name", |g| Ok(g.name(None)))
    }

    /// Unique email address (`unique()->email()`).
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if no unseen email is drawn within `max_retries`.
    pub fn email(&mut self) -> Result<String> {
        self.next("email", Generator::email)
    }

    /// Unique safe email address (`unique()->safeEmail()`).
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if no unseen safe email is drawn within `max_retries`.
    pub fn safe_email(&mut self) -> Result<String> {
        self.next("safeEmail", Generator::safe_email)
    }

    /// Unique username (`unique()->userName()`).
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if no unseen username is drawn within `max_retries`.
    pub fn user_name(&mut self) -> Result<String> {
        self.next("userName", Generator::user_name)
    }

    /// Unique UUID v3 (`unique()->uuid()`).
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if no unseen UUID is drawn within `max_retries`.
    pub fn uuid(&mut self) -> Result<String> {
        self.next("uuid", |g| Ok(g.uuid()))
    }
}

/// Proxy returning `Some(value)` with probability `weight` (`0.0..=1.0`) or `None` (`Faker\ChanceGenerator`).
pub struct OptionalGenerator<'a> {
    generator: &'a mut Generator,
    weight: f64,
}

impl<'a> OptionalGenerator<'a> {
    pub(crate) fn new(generator: &'a mut Generator, weight: f64) -> Self {
        let normalized = if weight > 1.0 {
            weight / 100.0
        } else {
            weight.clamp(0.0, 1.0)
        };
        Self {
            generator,
            weight: normalized,
        }
    }

    fn should_generate(&mut self) -> bool {
        let draw = self.generator.number_between(1, 100) as f64;
        draw <= 100.0 * self.weight
    }

    /// Invokes `produce` with probability `weight`, returning `Ok(None)` otherwise.
    ///
    /// # Errors
    /// Propagates any error returned by `produce`.
    pub fn next<T, F>(&mut self, produce: F) -> Result<Option<T>>
    where
        F: FnOnce(&mut Generator) -> Result<T>,
    {
        if self.should_generate() {
            Ok(Some(produce(self.generator)?))
        } else {
            Ok(None)
        }
    }

    /// Invokes `produce` with probability `weight`, returning `default` otherwise (`optional($weight, $default)`).
    ///
    /// # Errors
    /// Propagates any error returned by `produce`.
    pub fn next_or<T, F>(&mut self, default: T, produce: F) -> Result<T>
    where
        F: FnOnce(&mut Generator) -> Result<T>,
    {
        if self.should_generate() {
            produce(self.generator)
        } else {
            Ok(default)
        }
    }

    /// Optional digit in `0..=9` (`optional()->randomDigit()`).
    pub fn random_digit(&mut self) -> Option<i64> {
        if self.should_generate() {
            Some(self.generator.random_digit())
        } else {
            None
        }
    }

    /// Optional dynamic formatter call (`optional()->format($name)`).
    ///
    /// # Errors
    /// Returns [`FakerError::UnknownFormat`] if `name` is unknown and the coin flip succeeds.
    pub fn format(&mut self, name: &str) -> Result<Option<String>> {
        self.next(|g| g.format(name))
    }
}

/// Proxy retrying until `predicate(&value)` returns `true` (`Faker\ValidGenerator`).
pub struct ValidGenerator<'a, P> {
    generator: &'a mut Generator,
    predicate: P,
    max_retries: usize,
}

impl<'a, P> ValidGenerator<'a, P> {
    pub(crate) fn new(generator: &'a mut Generator, predicate: P, max_retries: usize) -> Self {
        Self {
            generator,
            predicate,
            max_retries: max_retries.clamp(1, MAX_ALLOWED_RETRIES),
        }
    }

    /// Invokes `produce` up to `max_retries` times until the validator predicate returns `true`.
    ///
    /// # Errors
    /// Returns [`FakerError::Overflow`] if no value satisfies the predicate within `max_retries` attempts.
    pub fn next<T, F>(&mut self, mut produce: F) -> Result<T>
    where
        P: FnMut(&T) -> bool,
        F: FnMut(&mut Generator) -> Result<T>,
    {
        for _ in 0..self.max_retries {
            let candidate = produce(self.generator)?;
            if (self.predicate)(&candidate) {
                return Ok(candidate);
            }
        }
        Err(FakerError::Overflow {
            max_retries: self.max_retries,
            kind: "valid",
        })
    }
}
