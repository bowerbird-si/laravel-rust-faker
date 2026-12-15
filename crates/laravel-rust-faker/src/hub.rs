//! Thread-safe application faker registry (`FakerHub`) registered in the Laravel container.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use laravel_rust_faker_core::{Generator, Locale, Result};

use crate::config::FakerConfig;

/// Application-scoped, thread-safe Faker hub holding per-locale [`Generator`] instances.
///
/// Mirrors Laravel's container-bound `Faker\Generator` singleton and `fake($locale)` cache.
#[derive(Debug)]
pub struct FakerHub {
    default_locale: Locale,
    default_timezone: String,
    initial_seed: Option<i64>,
    generators: Mutex<HashMap<Locale, Generator>>,
}

impl FakerHub {
    /// Creates a new [`FakerHub`] from a validated [`FakerConfig`].
    ///
    /// # Errors
    /// Returns an error if [`FakerConfig::validate`] fails.
    pub fn new(config: FakerConfig) -> Result<Self> {
        let default_locale = config.validate()?;
        let mut initial = Generator::with_locale(default_locale);
        initial.set_default_timezone(Some(&config.timezone))?;
        if let Some(seed) = config.seed {
            initial.seed(Some(seed));
        }

        let mut map = HashMap::new();
        map.insert(default_locale, initial);

        Ok(Self {
            default_locale,
            default_timezone: config.timezone,
            initial_seed: config.seed,
            generators: Mutex::new(map),
        })
    }

    /// Returns the default [`Locale`] configured for this hub.
    #[must_use]
    pub const fn default_locale(&self) -> Locale {
        self.default_locale
    }

    /// Runs `f` against the shared default-locale [`Generator`].
    pub fn with_default<R>(&self, f: impl FnOnce(&mut Generator) -> R) -> R {
        self.with_locale(self.default_locale, f)
    }

    /// Runs `f` against the shared [`Generator`] for `locale` (creating and caching it on first use).
    pub fn with_locale<R>(&self, locale: Locale, f: impl FnOnce(&mut Generator) -> R) -> R {
        let mut guard = self.generators.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = guard.entry(locale).or_insert_with(|| {
            let mut faker = Generator::with_locale(locale);
            let _ = faker.set_default_timezone(Some(&self.default_timezone));
            if let Some(seed) = self.initial_seed {
                faker.seed(Some(seed));
            }
            faker
        });
        f(entry)
    }

    /// Creates a fresh, independent [`Generator`] using this hub's default locale, timezone, and seed.
    #[must_use]
    pub fn fresh(&self) -> Generator {
        self.fresh_for(self.default_locale)
    }

    /// Creates a fresh, independent [`Generator`] for `locale` using this hub's timezone and seed.
    #[must_use]
    pub fn fresh_for(&self, locale: Locale) -> Generator {
        let mut faker = Generator::with_locale(locale);
        let _ = faker.set_default_timezone(Some(&self.default_timezone));
        if let Some(seed) = self.initial_seed {
            faker.seed(Some(seed));
        }
        faker
    }

    /// Re-seeds every cached generator in the hub.
    pub fn seed_all(&self, seed: Option<i64>) {
        let mut guard = self.generators.lock().unwrap_or_else(PoisonError::into_inner);
        for faker in guard.values_mut() {
            faker.seed(seed);
        }
    }

    /// Clears `unique()` state across every cached generator in the hub.
    pub fn reset_unique(&self) {
        let mut guard = self.generators.lock().unwrap_or_else(PoisonError::into_inner);
        for faker in guard.values_mut() {
            faker.reset_unique();
        }
    }
}
