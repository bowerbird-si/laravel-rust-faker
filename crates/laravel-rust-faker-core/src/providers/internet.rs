//! Internet provider matching `Faker\Provider\Internet` and locale overrides.

use std::net::Ipv4Addr;

use crate::data::core_tables::{
    CORE_EMAIL_FORMATS, CORE_URL_FORMATS, CORE_USERNAME_FORMATS, TRANSLITERATION_TABLE,
};
use crate::error::{FakerError, Result};
use crate::generator::Generator;

const SAFE_EMAIL_DOMAINS: &[&str] = &["example.com", "example.org", "example.net"];

const LOCAL_IP_BLOCKS: &[(u32, u32)] = &[
    (0x0a00_0000, 0x0aff_ffff), // 10.0.0.0 - 10.255.255.255
    (0xac10_0000, 0xac1f_ffff), // 172.16.0.0 - 172.31.255.255
    (0xc0a8_0000, 0xc0a8_ffff), // 192.168.0.0 - 192.168.255.255
];

impl Generator {
    /// Returns a synthetic email address (`Internet::email`).
    pub fn email(&mut self) -> Result<String> {
        let fmt = self
            .random_element(CORE_EMAIL_FORMATS)
            .copied()
            .unwrap_or("{{userName}}@{{domainName}}");
        self.parse(fmt)
    }

    /// Returns a synthetic email address at `example.com`, `example.org`, or `example.net` (`Internet::safeEmail`).
    pub fn safe_email(&mut self) -> Result<String> {
        let user = self.user_name()?;
        let domain = self.safe_email_domain();
        Ok(strip_whitespace(&format!("{user}@{domain}")))
    }

    /// Returns a synthetic email address at a locale free-mail domain (`Internet::freeEmail`).
    pub fn free_email(&mut self) -> Result<String> {
        let user = self.user_name()?;
        let domain = self.free_email_domain();
        Ok(strip_whitespace(&format!("{user}@{domain}")))
    }

    /// Returns a synthetic company email address (`Internet::companyEmail`).
    pub fn company_email(&mut self) -> Result<String> {
        let user = self.user_name()?;
        let domain = self.domain_name()?;
        Ok(strip_whitespace(&format!("{user}@{domain}")))
    }

    /// Returns a free email domain (`Internet::freeEmailDomain`).
    pub fn free_email_domain(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.free_email_domain)
            .copied()
            .unwrap_or("gmail.com")
            .to_owned()
    }

    /// Returns one of `example.com`, `example.org`, or `example.net` (`Internet::safeEmailDomain`).
    pub fn safe_email_domain(&mut self) -> String {
        self.random_element(SAFE_EMAIL_DOMAINS)
            .copied()
            .unwrap_or("example.com")
            .to_owned()
    }

    /// Returns a synthetic username (`Internet::userName`).
    pub fn user_name(&mut self) -> Result<String> {
        let fmt = self
            .random_element(CORE_USERNAME_FORMATS)
            .copied()
            .unwrap_or("{{firstName}}.{{lastName}}");
        let parsed = self.parse(fmt)?;
        let raw = self.bothify(&parsed)?;
        let username = transliterate_to_ascii(&raw).to_ascii_lowercase();
        if username.trim_matches(['.', '_']).is_empty() {
            return Err(FakerError::invalid_argument(
                "userName failed with the selected locale after ASCII transliteration",
            ));
        }
        let cleaned = username.replace("..", ".");
        Ok(cleaned.trim_end_matches('.').to_owned())
    }

    /// Returns a random printable ASCII password of length `min_length..=max_length` (`Internet::password`).
    ///
    /// # Errors
    /// Returns [`FakerError::InputLimitExceeded`] if the chosen length exceeds `MAX_PATTERN_LEN`.
    pub fn password(&mut self, min_length: usize, max_length: usize) -> Result<String> {
        let len = self.number_between(min_length as i64, max_length as i64) as usize;
        if len > crate::providers::base::MAX_PATTERN_LEN {
            return Err(FakerError::InputLimitExceeded {
                limit: crate::providers::base::MAX_PATTERN_LEN,
                actual: len,
                context: "password",
            });
        }
        let pattern = "*".repeat(len);
        self.asciify(&pattern)
    }

    /// Returns a domain name (`Internet::domainName`).
    pub fn domain_name(&mut self) -> Result<String> {
        let word = self.domain_word()?;
        let tld = self.tld();
        Ok(format!("{word}.{tld}"))
    }

    /// Returns a transliterated domain label derived from `last_name()` (`Internet::domainWord`).
    pub fn domain_word(&mut self) -> Result<String> {
        let last = self.last_name();
        let word = transliterate_to_ascii(&last).to_ascii_lowercase();
        if word.trim_matches(['.', '_']).is_empty() {
            return Err(FakerError::invalid_argument(
                "domainWord failed with the selected locale after ASCII transliteration",
            ));
        }
        Ok(word.trim_end_matches('.').to_owned())
    }

    /// Returns a top-level domain (`Internet::tld`).
    pub fn tld(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.tld).copied().unwrap_or("com").to_owned()
    }

    /// Returns a synthetic HTTP/HTTPS URL (`Internet::url`).
    pub fn url(&mut self) -> Result<String> {
        let fmt = self
            .random_element(CORE_URL_FORMATS)
            .copied()
            .unwrap_or("http://www.{{domainName}}/");
        self.parse(fmt)
    }

    /// Returns a hyphen-separated lorem slug (`Internet::slug`).
    pub fn slug(&mut self, nb_words: usize, variable_nb_words: bool) -> String {
        if nb_words == 0 {
            return String::new();
        }
        let count = if variable_nb_words {
            self.randomize_nb_elements(nb_words)
        } else {
            nb_words
        };
        self.words(count).join("-")
    }

    /// Returns a random IPv4 address (`Internet::ipv4`).
    pub fn ipv4(&mut self) -> String {
        let raw = if self.boolean(50) {
            self.number_between(-2_147_483_648, -2)
        } else {
            self.number_between(16_777_216, 2_147_483_647)
        };
        Ipv4Addr::from((raw as i32) as u32).to_string()
    }

    /// Returns a random IPv6 address (`Internet::ipv6`).
    pub fn ipv6(&mut self) -> String {
        let mut groups = Vec::with_capacity(8);
        for _ in 0..8 {
            let n = self.number_between(0, 65_535) as u16;
            groups.push(format!("{n:x}"));
        }
        groups.join(":")
    }

    /// Returns a random RFC 1918 private IPv4 address (`Internet::localIpv4`).
    pub fn local_ipv4(&mut self) -> String {
        let &(start, end) = self
            .random_element(LOCAL_IP_BLOCKS)
            .unwrap_or(&(0x0a00_0000, 0x0aff_ffff));
        let ip = self.number_between(i64::from(start), i64::from(end)) as u32;
        Ipv4Addr::from(ip).to_string()
    }

    /// Returns a random uppercase colon-separated MAC address (`Internet::macAddress`).
    pub fn mac_address(&mut self) -> String {
        let mut octets = Vec::with_capacity(6);
        for _ in 0..6 {
            let b = self.number_between(0, 0xff) as u8;
            octets.push(format!("{b:02X}"));
        }
        octets.join(":")
    }
}

fn strip_whitespace(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Transliterates Unicode characters matching `Faker\Provider\Internet::toAscii()`
/// (used by PHP when `ext-intl` is not active) and strips non-`[A-Za-z0-9_.]` characters.
pub(crate) fn transliterate_to_ascii(input: &str) -> String {
    if input
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
    {
        return input.to_owned();
    }
    let mut work = input.to_owned();
    for &(from, to) in TRANSLITERATION_TABLE {
        if work.contains(from) {
            work = work.replace(from, to);
        }
    }
    work.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
        .collect()
}
