//! Framework-free deterministic fake-data generator ported from `fakerphp/faker` v1.24.1.
//!
//! `laravel-rust-faker-core` reproduces PHP 8.3+ `mt_srand`/`mt_rand` (`MT_RAND_MT19937`)
//! for seeded generation. See the README for differences from PHP.
//!
//! Community package, not affiliated with Laravel.

pub mod calculators;
pub mod data;
pub mod error;
pub mod generator;
pub mod modifiers;
pub mod providers;
pub mod rng;

pub use data::Locale;
pub use error::{FakerError, Result};
pub use generator::{Generator, MAX_PARSE_DEPTH};
pub use modifiers::{
    DEFAULT_MAX_RETRIES, MAX_ALLOWED_RETRIES, OptionalGenerator, UniqueGenerator, ValidGenerator,
};
pub use providers::address::Coordinates;
pub use providers::base::{MAX_PATTERN_LEN, MAX_REGEX_OUTPUT_LEN, MAX_REGEX_REPEAT};
pub use providers::biased::BiasedFn;
pub use providers::company::GbVatType;
pub use providers::datetime::{DATE_TIME_AD_MIN, FakeDateTime};
pub use providers::html_lorem::{MAX_HTML_DEPTH, MAX_HTML_WIDTH};
pub use providers::image::{IMAGE_BASE_URL, IMAGE_FORMATS};
pub use providers::payment::CreditCardDetails;
pub use providers::person::Gender;
pub use rng::{MT_RAND_MAX, PhpMt19937};
