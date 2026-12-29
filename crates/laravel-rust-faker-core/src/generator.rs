//! Main `Generator` matching `Faker\Generator` and `Faker\Factory`.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use crate::data::Locale;
use crate::error::{FakerError, Result};
use crate::modifiers::{DEFAULT_MAX_RETRIES, OptionalGenerator, UniqueGenerator, ValidGenerator};
use crate::providers::biased::BiasedFn;
use crate::providers::company::GbVatType;
use crate::providers::text::MarkovTable;
use crate::rng::{MT_RAND_MAX, PhpMt19937};

/// Maximum template nesting depth allowed in [`Generator::parse`].
pub const MAX_PARSE_DEPTH: usize = 16;

/// Seeded, deterministic fake-data generator matching PHP `Faker\Generator`.
///
/// Use [`Generator::new`] (defaults to `en_US`) or [`Generator::with_locale`], then call
/// [`Generator::seed`] for repeatable output.
#[derive(Clone, Debug)]
pub struct Generator {
    pub(crate) rng: PhpMt19937,
    pub(crate) locale: Locale,
    pub(crate) unique_seen: HashMap<String, HashSet<String>>,
    pub(crate) default_timezone: String,
    pub(crate) fixed_now: Option<i64>,
    pub(crate) markov_cache: HashMap<usize, std::sync::Arc<MarkovTable>>,
}

impl Default for Generator {
    fn default() -> Self {
        Self::new()
    }
}

impl Generator {
    /// Creates a new generator with the default `en_US` locale (`Factory::create()`).
    #[must_use]
    pub fn new() -> Self {
        Self::with_locale(Locale::EnUs)
    }

    /// Creates a new generator for the given [`Locale`] (`Factory::create($locale)`).
    #[must_use]
    pub fn with_locale(locale: Locale) -> Self {
        Self {
            rng: PhpMt19937::from_entropy(),
            locale,
            unique_seen: HashMap::new(),
            default_timezone: "UTC".to_owned(),
            fixed_now: None,
            markov_cache: HashMap::new(),
        }
    }

    /// Creates a new generator by parsing a locale code string such as `"nl_NL"` or `"fr-BE"`.
    ///
    /// # Errors
    /// Returns [`FakerError::UnknownLocale`] if `locale` is not one of the supported locales.
    pub fn from_locale_str(locale: &str) -> Result<Self> {
        let parsed = Locale::from_str(locale)?;
        Ok(Self::with_locale(parsed))
    }

    /// Creates a new generator with `en_US` locale seeded to `seed`.
    #[must_use]
    pub fn seeded(seed: i64) -> Self {
        let mut faker = Self::new();
        faker.seed(Some(seed));
        faker
    }

    /// Creates a new generator with the given [`Locale`] and `seed`.
    #[must_use]
    pub fn with_locale_and_seed(locale: Locale, seed: i64) -> Self {
        let mut faker = Self::with_locale(locale);
        faker.seed(Some(seed));
        faker
    }

    /// Returns the active [`Locale`].
    #[must_use]
    pub const fn locale(&self) -> Locale {
        self.locale
    }

    /// Seeds the underlying PHP MT19937 PRNG (`Generator::seed`).
    ///
    /// Passing `Some(n)` makes subsequent calls deterministic and byte-for-byte identical to PHP;
    /// passing `None` re-seeds from OS entropy.
    pub fn seed(&mut self, seed: Option<i64>) {
        match seed {
            Some(s) => self.rng.seed(s),
            None => self.rng.seed_random(),
        }
    }

    /// Fixes the clock used by relative date/time methods (for deterministic testing).
    ///
    /// Pass `None` to return to the system clock.
    pub fn set_fixed_now(&mut self, unix_timestamp: Option<i64>) {
        self.fixed_now = unix_timestamp;
    }

    /// Returns a reference to the underlying [`PhpMt19937`] PRNG.
    #[must_use]
    pub const fn rng(&self) -> &PhpMt19937 {
        &self.rng
    }

    /// Returns a mutable reference to the underlying [`PhpMt19937`] PRNG.
    pub fn rng_mut(&mut self) -> &mut PhpMt19937 {
        &mut self.rng
    }

    pub(crate) fn now_timestamp(&self) -> i64 {
        if let Some(ts) = self.fixed_now {
            return ts;
        }
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64)
    }

    /// Returns a [`UniqueGenerator`] proxy with the default retry cap (`10_000`) (`Generator::unique`).
    pub fn unique(&mut self) -> UniqueGenerator<'_> {
        UniqueGenerator::new(self, DEFAULT_MAX_RETRIES)
    }

    /// Returns a [`UniqueGenerator`] proxy with an explicit retry cap, optionally resetting tracked values.
    pub fn unique_with_retries(&mut self, reset: bool, max_retries: usize) -> UniqueGenerator<'_> {
        if reset {
            self.unique_seen.clear();
        }
        UniqueGenerator::new(self, max_retries)
    }

    /// Clears all tracked values for [`Self::unique`] (`Generator::unique(true)`).
    pub fn reset_unique(&mut self) {
        self.unique_seen.clear();
    }

    /// Returns an [`OptionalGenerator`] proxy with probability `weight` (`0.0..=1.0`, or `0..=100`
    /// normalized as `weight / 100.0` matching PHP's deprecation fallback) (`Generator::optional`).
    pub fn optional(&mut self, weight: f64) -> OptionalGenerator<'_> {
        OptionalGenerator::new(self, weight)
    }

    /// Returns a [`ValidGenerator`] proxy using `predicate` and the default retry cap (`10_000`) (`Generator::valid`).
    pub fn valid<P>(&mut self, predicate: P) -> ValidGenerator<'_, P> {
        ValidGenerator::new(self, predicate, DEFAULT_MAX_RETRIES)
    }

    /// Returns a [`ValidGenerator`] proxy with an explicit retry cap (`Generator::valid($fn, $maxRetries)`).
    pub fn valid_with_retries<P>(&mut self, predicate: P, max_retries: usize) -> ValidGenerator<'_, P> {
        ValidGenerator::new(self, predicate, max_retries)
    }

    /// Replaces `{{ tokenName }}` placeholders by invoking [`Self::format`] (`Generator::parse`).
    ///
    /// # Errors
    /// Returns [`FakerError::UnknownFormat`] if a placeholder names an unknown formatter, or
    /// [`FakerError::InputLimitExceeded`] if template expansion exceeds [`MAX_PARSE_DEPTH`].
    pub fn parse(&mut self, template: &str) -> Result<String> {
        crate::providers::base::check_pattern_len(template, "parse")?;
        self.parse_depth(template, 0)
    }

    fn parse_depth(&mut self, template: &str, depth: usize) -> Result<String> {
        if depth > MAX_PARSE_DEPTH {
            return Err(FakerError::InputLimitExceeded {
                limit: MAX_PARSE_DEPTH,
                actual: depth,
                context: "parse recursion depth",
            });
        }
        let mut out = String::with_capacity(template.len());
        let mut rest = template;

        while let Some(start) = rest.find("{{") {
            out.push_str(&rest[..start]);
            let after_open = &rest[start + 2..];
            let Some(end) = after_open.find("}}") else {
                out.push_str(&rest[start..]);
                return Ok(out);
            };
            let raw_token = &after_open[..end];
            let token = raw_token.trim();
            if is_valid_token(token) {
                let rendered = self.format_depth(token, depth + 1)?;
                out.push_str(&rendered);
                rest = &after_open[end + 2..];
                continue;
            }
            out.push_str("{{");
            rest = after_open;
        }
        out.push_str(rest);
        Ok(out)
    }

    /// Invokes a zero-argument formatter by its PHP camelCase name (`Generator::format`).
    ///
    /// # Errors
    /// Returns [`FakerError::UnknownFormat`] if `name` is not recognised.
    pub fn format(&mut self, name: &str) -> Result<String> {
        self.format_depth(name, 0)
    }

    fn format_depth(&mut self, name: &str, depth: usize) -> Result<String> {
        if depth > MAX_PARSE_DEPTH {
            return Err(FakerError::InputLimitExceeded {
                limit: MAX_PARSE_DEPTH,
                actual: depth,
                context: "parse recursion depth",
            });
        }
        match name {
            // Base
            "randomDigit" => Ok(self.random_digit().to_string()),
            "randomDigitNotNull" => Ok(self.random_digit_not_null().to_string()),
            "randomDigitNotZero" => Ok(self.random_digit_not_zero().to_string()),
            "randomNumber" => Ok(self.random_number(None, false)?.to_string()),
            "randomFloat" => Ok(self.random_float(None, 0.0, None).to_string()),
            "numberBetween" => Ok(self.number_between(0, MT_RAND_MAX).to_string()),
            "randomLetter" => Ok(self.random_letter().to_string()),
            "randomAscii" => Ok(self.random_ascii().to_string()),
            // Lorem
            "word" => Ok(self.word()),
            "sentence" => Ok(self.sentence(6, true)),
            "paragraph" => Ok(self.paragraph(3, true)),
            "text" => self.text(200),
            // Person
            "name" => Ok(self.name(None)),
            "firstName" => Ok(self.first_name(None)),
            "firstNameMale" => Ok(self.first_name_male()),
            "firstNameFemale" => Ok(self.first_name_female()),
            "lastName" => Ok(self.last_name()),
            "title" => Ok(self.title(None)),
            "titleMale" => Ok(self.title_male()),
            "titleFemale" => Ok(self.title_female()),
            "suffix" => Ok(self.person_suffix()),
            "prefix" => Ok(self.person_prefix()),
            "ssn" => Ok(self.ssn()),
            "nino" => self.nino(),
            "idNumber" => Ok(self.id_number()),
            "rrn" => Ok(self.rrn(None)),
            "nir" => self.nir(None, false),
            // Address
            "cityPrefix" => Ok(self.city_prefix()),
            "citySuffix" => Ok(self.city_suffix()),
            "cityName" => Ok(self.city_name()),
            "city" => Ok(self.city()),
            "streetPrefix" => Ok(self.street_prefix()),
            "streetSuffix" => Ok(self.street_suffix()),
            "streetSuffixShort" => Ok(self.street_suffix_short()),
            "streetSuffixLong" => Ok(self.street_suffix_long()),
            "streetName" => Ok(self.street_name()),
            "streetAddress" => Ok(self.street_address()),
            "buildingNumber" => Ok(self.building_number()),
            "secondaryAddress" => Ok(self.secondary_address()),
            "postcode" => Ok(self.postcode()),
            "address" => Ok(self.address()),
            "state" => Ok(self.state()),
            "stateAbbr" => Ok(self.state_abbr()),
            "county" => Ok(self.county()),
            "province" => Ok(self.province()),
            "region" => Ok(self.region()),
            "departmentName" => Ok(self.department_name()),
            "departmentNumber" => Ok(self.department_number()),
            "country" => Ok(self.country()),
            "latitude" => Ok(self.latitude(-90.0, 90.0).to_string()),
            "longitude" => Ok(self.longitude(-180.0, 180.0).to_string()),
            // PhoneNumber
            "phoneNumber" => self.phone_number(),
            "e164PhoneNumber" => self.e164_phone_number(),
            "imei" => self.imei(),
            "tollFreeAreaCode" => Ok(self.toll_free_area_code()),
            "tollFreePhoneNumber" => self.toll_free_phone_number(),
            "phoneNumberWithExtension" => self.phone_number_with_extension(),
            "areaCode" => self.area_code(),
            "exchangeCode" => Ok(self.exchange_code()),
            "mobileCode" => Ok(self.mobile_code()),
            "mobileNumber" => self.mobile_number(),
            "serviceNumber" => self.service_number(),
            "phoneNumber06" => self.phone_number_06(),
            "phoneNumber06WithSeparator" => self.phone_number_06_with_separator(),
            "phoneNumber07" => self.phone_number_07(),
            "phoneNumber07WithSeparator" => self.phone_number_07_with_separator(),
            "phoneNumber08" => self.phone_number_08(),
            "phoneNumber08WithSeparator" => self.phone_number_08_with_separator(),
            // Company
            "company" => Ok(self.company()),
            "companySuffix" => Ok(self.company_suffix()),
            "jobTitle" => Ok(self.job_title()),
            "catchPhrase" => self.catch_phrase(),
            "catchPhraseNoun" => Ok(self.catch_phrase_noun()),
            "catchPhraseAttribute" => Ok(self.catch_phrase_attribute()),
            "catchPhraseVerb" => Ok(self.catch_phrase_verb()),
            "bs" => Ok(self.bs()),
            "ein" => Ok(self.ein()),
            "vat" => match self.locale {
                Locale::EnGb => self.gb_vat(GbVatType::Standard),
                Locale::NlNl => self.nl_vat(),
                _ => self.payment_vat(true),
            },
            "btw" => self.nl_vat(),
            "siren" => self.siren(true),
            "siret" => self.siret(true),
            // Internet
            "email" => self.email(),
            "safeEmail" => self.safe_email(),
            "freeEmail" => self.free_email(),
            "companyEmail" => self.company_email(),
            "freeEmailDomain" => Ok(self.free_email_domain()),
            "safeEmailDomain" => Ok(self.safe_email_domain()),
            "userName" => self.user_name(),
            "password" => self.password(6, 20),
            "domainName" => self.domain_name(),
            "domainWord" => self.domain_word(),
            "tld" => Ok(self.tld()),
            "url" => self.url(),
            "slug" => Ok(self.slug(6, true)),
            "ipv4" => Ok(self.ipv4()),
            "ipv6" => Ok(self.ipv6()),
            "localIpv4" => Ok(self.local_ipv4()),
            "macAddress" => Ok(self.mac_address()),
            // DateTime
            "unixTime" => Ok(self.unix_time(None).to_string()),
            "iso8601" => self.iso8601(None),
            "date" => self.date("Y-m-d", None),
            "time" => self.time("H:i:s", None),
            "amPm" => self.am_pm(None),
            "dayOfMonth" => self.day_of_month(None),
            "dayOfWeek" => self.day_of_week(None),
            "month" => self.month(None),
            "monthName" => self.month_name(None),
            "year" => self.year(None),
            "century" => Ok(self.century()),
            "timezone" => self.timezone(None),
            // Payment
            "creditCardType" => Ok(self.credit_card_type()),
            "creditCardNumber" => self.credit_card_number(None, false, "-"),
            "creditCardExpirationDateString" => self.credit_card_expiration_date_string(true, None),
            "iban" => self.iban(None, "", None),
            "swiftBicNumber" => self.swift_bic_number(),
            "bankAccountNumber" => self.bank_account_number("", None),
            "bankRoutingNumber" => self.bank_routing_number(),
            "bank" => Ok(self.bank()),
            // Color
            "hexColor" => Ok(self.hex_color()),
            "safeHexColor" => Ok(self.safe_hex_color()),
            "rgbColor" => Ok(self.rgb_color()),
            "rgbCssColor" => Ok(self.rgb_css_color()),
            "rgbaCssColor" => Ok(self.rgba_css_color()),
            "safeColorName" => Ok(self.safe_color_name()),
            "colorName" => Ok(self.color_name()),
            "hslColor" => Ok(self.hsl_color()),
            // File
            "mimeType" => Ok(self.mime_type()),
            "fileExtension" => Ok(self.file_extension()),
            "filePath" => Ok(self.file_path()),
            // Uuid & Barcode
            "uuid" => Ok(self.uuid()),
            "ean13" => self.ean13(),
            "ean8" => self.ean8(),
            "isbn10" => self.isbn10(),
            "isbn13" => self.isbn13(),
            // Miscellaneous, Medical, Version
            "boolean" => Ok(self.boolean(50).to_string()),
            "md5" => Ok(self.md5()),
            "sha1" => Ok(self.sha1()),
            "sha256" => Ok(self.sha256()),
            "locale" => Ok(self.locale_code()),
            "countryCode" => Ok(self.country_code()),
            "countryISOAlpha3" => Ok(self.country_iso_alpha3()),
            "languageCode" => Ok(self.language_code()),
            "currencyCode" => Ok(self.currency_code()),
            "emoji" => Ok(self.emoji()),
            "bloodType" => Ok(self.blood_type()),
            "bloodRh" => Ok(self.blood_rh()),
            "bloodGroup" => Ok(self.blood_group()),
            "semver" => self.semver(false, false),
            // Text
            "realText" => self.real_text(200, 2),
            "realTextBetween" => self.real_text_between(160, 200, 2),
            // UserAgent
            "macProcessor" => Ok(self.mac_processor()),
            "linuxProcessor" => Ok(self.linux_processor()),
            "userAgent" => Ok(self.user_agent()),
            "chrome" => Ok(self.chrome()),
            "msedge" => Ok(self.msedge()),
            "firefox" => Ok(self.firefox()),
            "safari" => Ok(self.safari()),
            "opera" => Ok(self.opera()),
            "internetExplorer" => Ok(self.internet_explorer()),
            "windowsPlatformToken" => Ok(self.windows_platform_token()),
            "macPlatformToken" => Ok(self.mac_platform_token()),
            "iosMobileToken" => Ok(self.ios_mobile_token()),
            "linuxPlatformToken" => Ok(self.linux_platform_token()),
            // Biased, HtmlLorem, Image
            "biasedNumberBetween" => Ok(self.biased_number_between(0, 100, BiasedFn::Sqrt)?.to_string()),
            "randomHtml" => self.random_html(4, 4),
            "imageUrl" => self.image_url(640, 480, None, true, None, false, "png"),
            _ => Err(FakerError::UnknownFormat {
                format: name.to_owned(),
            }),
        }
    }
}

fn is_valid_token(token: &str) -> bool {
    !token.is_empty() && token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
