//! Static data tables and supported locales extracted from `fakerphp/faker` v1.24.1 (MIT).

use std::fmt;
use std::str::FromStr;

use crate::error::FakerError;

pub(crate) mod core_tables;
pub(crate) mod locales;
pub(crate) mod timezones;

/// Supported Faker locales in this release.
///
/// Additional locales from `fakerphp/faker` are tracked as `planned` in `parity.toml`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Locale {
    /// English (United States) — default locale in `Faker\Factory::DEFAULT_LOCALE`.
    #[default]
    EnUs,
    /// English (United Kingdom).
    EnGb,
    /// Dutch (Netherlands).
    NlNl,
    /// Dutch (Belgium).
    NlBe,
    /// French (Belgium).
    FrBe,
    /// French (France).
    FrFr,
    /// German (Germany).
    DeDe,
}

impl Locale {
    /// All locales supported in this build.
    pub const ALL: &'static [Self] = &[
        Self::EnUs,
        Self::EnGb,
        Self::NlNl,
        Self::NlBe,
        Self::FrBe,
        Self::FrFr,
        Self::DeDe,
    ];

    /// Canonical PHP Faker locale identifier (for example `"en_US"`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        self.data().code
    }

    /// Returns the static data tables for this locale.
    pub(crate) const fn data(self) -> &'static LocaleData {
        match self {
            Self::EnUs => &locales::en_us::LOCALE_EN_US,
            Self::EnGb => &locales::en_gb::LOCALE_EN_GB,
            Self::NlNl => &locales::nl_nl::LOCALE_NL_NL,
            Self::NlBe => &locales::nl_be::LOCALE_NL_BE,
            Self::FrBe => &locales::fr_be::LOCALE_FR_BE,
            Self::FrFr => &locales::fr_fr::LOCALE_FR_FR,
            Self::DeDe => &locales::de_de::LOCALE_DE_DE,
        }
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Locale {
    type Err = FakerError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.trim().replace('-', "_");
        match normalized.as_str() {
            "en_US" | "en_us" => Ok(Self::EnUs),
            "en_GB" | "en_gb" => Ok(Self::EnGb),
            "nl_NL" | "nl_nl" => Ok(Self::NlNl),
            "nl_BE" | "nl_be" => Ok(Self::NlBe),
            "fr_BE" | "fr_be" => Ok(Self::FrBe),
            "fr_FR" | "fr_fr" => Ok(Self::FrFr),
            "de_DE" | "de_de" => Ok(Self::DeDe),
            _ => Err(FakerError::UnknownLocale { locale: s.to_owned() }),
        }
    }
}

/// Static locale tables resolved to match PHP's `Faker\Factory::create($locale)`.
pub(crate) struct LocaleData {
    pub code: &'static str,
    // Person
    pub male_name_formats: &'static [&'static str],
    pub female_name_formats: &'static [&'static str],
    pub first_name_male: &'static [&'static str],
    pub first_name_female: &'static [&'static str],
    pub last_name: &'static [&'static str],
    pub title_male: &'static [&'static str],
    pub title_female: &'static [&'static str],
    pub title_neutral: &'static [&'static str],
    pub person_suffix: &'static [&'static str],
    pub person_prefix: &'static [&'static str],
    pub nl_long_last_names: &'static [&'static str],
    pub nl_common_dutch_last_names: &'static [&'static str],
    pub nl_common_foreign_last_names: &'static [&'static str],
    pub nl_dutch_last_names: &'static [&'static str],
    // Address
    pub city_prefix: &'static [&'static str],
    pub city_suffix: &'static [&'static str],
    pub city_names: &'static [&'static str],
    pub city_formats: &'static [&'static str],
    pub street_prefix: &'static [&'static str],
    pub street_suffix: &'static [&'static str],
    pub street_suffix_short: &'static [&'static str],
    pub street_suffix_long: &'static [&'static str],
    pub street_name_formats: &'static [&'static str],
    pub street_address_formats: &'static [&'static str],
    pub address_formats: &'static [&'static str],
    pub building_number: &'static [&'static str],
    pub secondary_address_formats: &'static [&'static str],
    pub postcode_formats: &'static [&'static str],
    pub postcodes_literal: &'static [&'static str],
    pub state: &'static [&'static str],
    pub state_abbr: &'static [&'static str],
    pub county: &'static [&'static str],
    pub province: &'static [&'static str],
    pub regions: &'static [&'static str],
    pub country: &'static [&'static str],
    // PhoneNumber
    pub phone_formats: &'static [&'static str],
    pub e164_formats: &'static [&'static str],
    pub toll_free_area_codes: &'static [&'static str],
    pub toll_free_formats: &'static [&'static str],
    pub formats_with_extension: &'static [&'static str],
    pub mobile_formats: &'static [&'static str],
    pub service_formats: &'static [&'static str],
    pub mobile_codes: &'static [&'static str],
    // Company
    pub company_formats: &'static [&'static str],
    pub company_suffix: &'static [&'static str],
    pub job_title_format: &'static [&'static str],
    pub nl_company_product: &'static [&'static str],
    pub nl_company_type: &'static [&'static str],
    pub nl_company_store: &'static [&'static str],
    pub fr_catch_phrase_formats: &'static [&'static str],
    pub fr_noun: &'static [&'static str],
    pub fr_verb: &'static [&'static str],
    pub fr_attribute: &'static [&'static str],
    pub fr_siret_nic_formats: &'static [&'static str],
    pub fr_words_not_twice: &'static [&'static str],
    // Internet
    pub free_email_domain: &'static [&'static str],
    pub tld: &'static [&'static str],
    // Color
    pub safe_color_names: &'static [&'static str],
    pub all_color_names: &'static [&'static str],
    // Payment
    pub banks: &'static [&'static str],
    // Special typed tables
    pub area_code_regexes: &'static [(u8, &'static str)],
    pub departments: &'static [(&'static str, &'static str)],
    pub us_catch_phrase_words: &'static [&'static [&'static str]],
    pub us_bs_words: &'static [&'static [&'static str]],
    pub us_ein_prefixes: &'static [u8],
    pub base_text: &'static str,
}
