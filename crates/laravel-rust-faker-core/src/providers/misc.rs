//! Miscellaneous, Medical, and Version providers matching `Faker\Provider\Miscellaneous`,
//! `Faker\Provider\Medical`, and `Faker\Core\Version`.

use md5::{Digest as _, Md5};
use sha1::Sha1;
use sha2::Sha256;

use crate::data::core_tables::{
    BLOOD_RH_FACTORS, BLOOD_TYPES, COUNTRY_CODES, COUNTRY_ISO_ALPHA3, CURRENCY_CODES, EMOJI, LANGUAGE_CODES,
    LOCALE_DATA,
};
use crate::error::Result;
use crate::generator::Generator;
use crate::rng::MT_RAND_MAX;

const SEMVER_PRERELEASE: &[&str] = &["alpha", "beta", "rc"];

impl Generator {
    /// Returns a boolean with `chance_of_getting_true` percent probability (`0..=100`) (`Miscellaneous::boolean`).
    pub fn boolean(&mut self, chance_of_getting_true: i64) -> bool {
        self.number_between(1, 100) <= chance_of_getting_true
    }

    /// Returns a lowercase hex MD5 hash of a random integer (`Miscellaneous::md5`).
    pub fn md5(&mut self) -> String {
        let n = self.number_between(0, MT_RAND_MAX).to_string();
        hex_lower(&Md5::digest(n.as_bytes()))
    }

    /// Returns a lowercase hex SHA-1 hash of a random integer (`Miscellaneous::sha1`).
    pub fn sha1(&mut self) -> String {
        let n = self.number_between(0, MT_RAND_MAX).to_string();
        hex_lower(&Sha1::digest(n.as_bytes()))
    }

    /// Returns a lowercase hex SHA-256 hash of a random integer (`Miscellaneous::sha256`).
    pub fn sha256(&mut self) -> String {
        let n = self.number_between(0, MT_RAND_MAX).to_string();
        hex_lower(&Sha256::digest(n.as_bytes()))
    }

    /// Returns a random locale identifier such as `"fr_FR"` (`Miscellaneous::locale`).
    pub fn locale_code(&mut self) -> String {
        self.random_element(LOCALE_DATA)
            .copied()
            .unwrap_or("en_US")
            .to_owned()
    }

    /// Returns a random ISO 3166-1 alpha-2 country code (`Miscellaneous::countryCode`).
    pub fn country_code(&mut self) -> String {
        self.random_element(COUNTRY_CODES)
            .copied()
            .unwrap_or("US")
            .to_owned()
    }

    /// Returns a random ISO 3166-1 alpha-3 country code (`Miscellaneous::countryISOAlpha3`).
    pub fn country_iso_alpha3(&mut self) -> String {
        self.random_element(COUNTRY_ISO_ALPHA3)
            .copied()
            .unwrap_or("USA")
            .to_owned()
    }

    /// Returns a random ISO 639-1 language code (`Miscellaneous::languageCode`).
    pub fn language_code(&mut self) -> String {
        self.random_element(LANGUAGE_CODES)
            .copied()
            .unwrap_or("en")
            .to_owned()
    }

    /// Returns a random ISO 4217 currency code (`Miscellaneous::currencyCode`).
    pub fn currency_code(&mut self) -> String {
        self.random_element(CURRENCY_CODES)
            .copied()
            .unwrap_or("EUR")
            .to_owned()
    }

    /// Returns a random emoji in `U+1F600..=U+1F637` (`Miscellaneous::emoji`).
    pub fn emoji(&mut self) -> String {
        self.random_element(EMOJI)
            .copied()
            .unwrap_or("\u{1F600}")
            .to_owned()
    }

    /// Returns a random blood type (`"A"`, `"AB"`, `"B"`, `"O"`) (`Medical::bloodType`).
    pub fn blood_type(&mut self) -> String {
        self.random_element(BLOOD_TYPES)
            .copied()
            .unwrap_or("O")
            .to_owned()
    }

    /// Returns a random Rh factor (`"+"` or `"-"`) (`Medical::bloodRh`).
    pub fn blood_rh(&mut self) -> String {
        self.random_element(BLOOD_RH_FACTORS)
            .copied()
            .unwrap_or("+")
            .to_owned()
    }

    /// Returns a full blood group such as `"AB+"` (`Medical::bloodGroup`).
    pub fn blood_group(&mut self) -> String {
        let bt = self.blood_type();
        let rh = self.blood_rh();
        format!("{bt}{rh}")
    }

    /// Returns a SemVer 2.0.0 version string (`Core\Version::semver`).
    pub fn semver(&mut self, pre_release: bool, build: bool) -> Result<String> {
        let major = self.number_between(0, 9);
        let minor = self.number_between(0, 99);
        let patch = self.number_between(0, 99);
        let pre = if pre_release && self.number_between(0, 1) == 1 {
            format!("-{}", self.semver_pre_release_identifier())
        } else {
            String::new()
        };
        let bld = if build && self.number_between(0, 1) == 1 {
            format!("+{}", self.semver_build_identifier()?)
        } else {
            String::new()
        };
        Ok(format!("{major}.{minor}.{patch}{pre}{bld}"))
    }

    fn semver_pre_release_identifier(&mut self) -> String {
        let ident = self.random_element(SEMVER_PRERELEASE).copied().unwrap_or("alpha");
        if self.number_between(0, 1) != 1 {
            return ident.to_owned();
        }
        let num = self.number_between(1, 99);
        format!("{ident}.{num}")
    }

    fn semver_build_identifier(&mut self) -> Result<String> {
        if self.number_between(0, 1) == 1 {
            let lex = self.lexify("??????")?;
            let hex = hex_lower(&Sha1::digest(lex.as_bytes()));
            Ok(hex[..7].to_owned())
        } else {
            self.date("YmdHis", None)
        }
    }
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(char::from(HEX[(b >> 4) as usize]));
        out.push(char::from(HEX[(b & 0x0f) as usize]));
    }
    out
}
