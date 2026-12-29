//! Ergonomic `fake()` helpers for Laravel factories, seeders, and tests.

use std::sync::Arc;

use laravel::container::Container;
use laravel_rust_faker_core::{Generator, Locale, Result};

use crate::hub::FakerHub;

/// Returns a new [`Generator`] configured for the default `en_US` locale.
///
/// PHP Laravel equivalent: `fake()`.
#[must_use]
pub fn fake() -> Generator {
    Generator::new()
}

/// Returns a new [`Generator`] for the requested [`Locale`].
///
/// PHP Laravel equivalent: `fake($locale)`.
#[must_use]
pub fn fake_locale(locale: Locale) -> Generator {
    Generator::with_locale(locale)
}

/// Returns a deterministically seeded [`Generator`] for the default `en_US` locale.
#[must_use]
pub fn fake_seeded(seed: i64) -> Generator {
    Generator::seeded(seed)
}

/// Returns a deterministically seeded [`Generator`] for `locale`.
#[must_use]
pub fn fake_for(locale: Locale, seed: i64) -> Generator {
    Generator::with_locale_and_seed(locale, seed)
}

/// Resolves the shared [`FakerHub`] singleton from a Laravel [`Container`].
///
/// # Errors
/// Returns a framework error if [`FakerServiceProvider`](crate::FakerServiceProvider) was not registered.
pub async fn app_faker(app: &Container) -> laravel::Result<Arc<FakerHub>> {
    app.resolve::<FakerHub>().await
}

/// Helper for model factories and database seeders that generates deterministic batches of records.
#[derive(Clone, Debug)]
pub struct FactoryFaker {
    generator: Generator,
}

impl FactoryFaker {
    /// Creates a [`FactoryFaker`] for `locale`.
    #[must_use]
    pub fn new(locale: Locale) -> Self {
        Self {
            generator: Generator::with_locale(locale),
        }
    }

    /// Creates a [`FactoryFaker`] seeded deterministically from a seeder or factory `name`
    /// (FNV-1a 32-bit hash).
    #[must_use]
    pub fn for_seeder(locale: Locale, name: &str) -> Self {
        let mut faker = Generator::with_locale(locale);
        faker.seed(Some(i64::from(fnv1a_32(name))));
        Self { generator: faker }
    }

    /// Creates a [`FactoryFaker`] with an explicit integer seed.
    #[must_use]
    pub fn seeded(locale: Locale, seed: i64) -> Self {
        Self {
            generator: Generator::with_locale_and_seed(locale, seed),
        }
    }

    /// Mutable access to the underlying [`Generator`].
    pub fn generator_mut(&mut self) -> &mut Generator {
        &mut self.generator
    }

    /// Shared access to the underlying [`Generator`].
    #[must_use]
    pub const fn generator(&self) -> &Generator {
        &self.generator
    }

    /// Builds `count` records by invoking `definition(index, &mut generator)` in order.
    ///
    /// # Errors
    /// Propagates the first error returned by `definition`.
    pub fn make_many<T, F>(&mut self, count: usize, mut definition: F) -> Result<Vec<T>>
    where
        F: FnMut(usize, &mut Generator) -> Result<T>,
    {
        if count > 1_000_000 {
            return Err(laravel_rust_faker_core::FakerError::InputLimitExceeded {
                limit: 1_000_000,
                actual: count,
                context: "factory batch",
            });
        }
        let mut rows = Vec::with_capacity(count);
        for idx in 0..count {
            rows.push(definition(idx, &mut self.generator)?);
        }
        Ok(rows)
    }
}

fn fnv1a_32(input: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in input.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
