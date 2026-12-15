//! The `faker` configuration section for Laravel for Rust.
//!
//! PHP equivalent: `config('app.faker_locale')` (`APP_FAKER_LOCALE`).

use std::str::FromStr;

use laravel::config::{Env, Section};
use laravel_rust_faker_core::{FakerError, Generator, Locale, Result};

/// Default Faker locale (`"en_US"`, matching Laravel's `config/app.php` `faker_locale`).
pub const DEFAULT_FAKER_LOCALE: &str = "en_US";

/// Default timezone used for date/time providers (`"UTC"`).
pub const DEFAULT_FAKER_TIMEZONE: &str = "UTC";

fn read_seed(env: &Env) -> Option<i64> {
    let raw: String = env.get("APP_FAKER_SEED")?;
    raw.trim().parse::<i64>().ok()
}

/// Configuration for [`FakerServiceProvider`](crate::FakerServiceProvider) and [`FakerHub`](crate::FakerHub).
///
/// Reads `APP_FAKER_LOCALE` (default `"en_US"`), `APP_FAKER_SEED` (optional deterministic seed),
/// and `APP_TIMEZONE` (default `"UTC"`).
#[derive(Debug, Clone, Section)]
#[non_exhaustive]
pub struct FakerConfig {
    /// Default Faker locale identifier (`APP_FAKER_LOCALE`, default `"en_US"`).
    ///
    /// PHP equivalent: `config('app.faker_locale')`.
    #[env("APP_FAKER_LOCALE", default = DEFAULT_FAKER_LOCALE.to_owned())]
    pub locale: String,

    /// Optional deterministic seed applied when creating the application [`FakerHub`](crate::FakerHub)
    /// (`APP_FAKER_SEED`, default `None`).
    #[env(with = read_seed)]
    pub seed: Option<i64>,

    /// Default IANA timezone name for date/time providers (`APP_TIMEZONE`, default `"UTC"`).
    #[env("APP_TIMEZONE", default = DEFAULT_FAKER_TIMEZONE.to_owned())]
    pub timezone: String,
}

impl FakerConfig {
    /// Validates `locale` and `timezone`, returning the parsed [`Locale`].
    ///
    /// # Errors
    /// Returns [`FakerError::UnknownLocale`] if `locale` is unsupported or
    /// [`FakerError::InvalidArgument`] if `timezone` is not a valid IANA timezone.
    pub fn validate(&self) -> Result<Locale> {
        let locale = Locale::from_str(&self.locale)?;
        let mut probe = Generator::with_locale(locale);
        probe.set_default_timezone(Some(&self.timezone))?;
        Ok(locale)
    }

    /// Parses [`Self::locale`] into a [`Locale`].
    ///
    /// # Errors
    /// Returns [`FakerError::UnknownLocale`] if `locale` is unsupported.
    pub fn parsed_locale(&self) -> Result<Locale> {
        Locale::from_str(&self.locale).map_err(|_| FakerError::UnknownLocale {
            locale: self.locale.clone(),
        })
    }
}
