//! Rust port of `fakerphp/faker` v1.24.1 with Laravel for Rust 0.3 factory and seeder integration.
//!
//! Community package, not affiliated with Laravel.
//!
//! # Quick start
//!
//! ```
//! use laravel_rust_faker::{Locale, fake_for};
//!
//! let mut faker = fake_for(Locale::NlNl, 42);
//! let name = faker.name(None);
//! let city = faker.city();
//! assert!(!name.is_empty());
//! assert!(!city.is_empty());
//! ```

pub mod config;
pub mod helpers;
pub mod hub;
pub mod provider;

pub use config::{DEFAULT_FAKER_LOCALE, DEFAULT_FAKER_TIMEZONE, FakerConfig};
pub use helpers::{FactoryFaker, app_faker, fake, fake_for, fake_locale, fake_seeded};
pub use hub::FakerHub;
pub use provider::FakerServiceProvider;

pub use laravel_rust_faker_core::{
    BiasedFn, Coordinates, CreditCardDetails, DATE_TIME_AD_MIN, DEFAULT_MAX_RETRIES, FakeDateTime,
    FakerError, GbVatType, Gender, Generator, IMAGE_BASE_URL, IMAGE_FORMATS, Locale, MAX_ALLOWED_RETRIES,
    MAX_HTML_DEPTH, MAX_HTML_WIDTH, MAX_PARSE_DEPTH, MAX_PATTERN_LEN, MAX_REGEX_OUTPUT_LEN, MAX_REGEX_REPEAT,
    MT_RAND_MAX, OptionalGenerator, PhpMt19937, Result, UniqueGenerator, ValidGenerator, calculators,
};
