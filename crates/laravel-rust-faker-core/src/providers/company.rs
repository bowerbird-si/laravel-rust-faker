//! Company provider matching `Faker\Provider\Company` and locale overrides.

use crate::calculators::{calculate_gb_vat_mod97, luhn};
use crate::data::Locale;
use crate::error::{FakerError, Result};
use crate::generator::Generator;

/// UK VAT number format variant for `en_GB\Company::vat`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum GbVatType {
    /// Standard 9-digit VAT (`GB### #### ##`).
    #[default]
    Standard,
    /// Branch trader (`GB### #### ## ###`).
    Branch,
    /// Government department (`GBGD###`).
    Government,
    /// Health authority (`GBHA###`).
    HealthAuthority,
}

impl Generator {
    /// Returns a company name (`Company::company`, including `nl_NL` custom logic).
    pub fn company(&mut self) -> String {
        let d = self.locale.data();
        if self.locale == Locale::NlNl {
            let det = self.number_between(0, 2);
            let name = match det {
                0 => {
                    let prod = self.random_element(d.nl_company_product).copied().unwrap_or("");
                    let ty = self.random_element(d.nl_company_type).copied().unwrap_or("");
                    format!("{prod} {ty}")
                }
                1 => {
                    let prod = self.random_element(d.nl_company_product).copied().unwrap_or("");
                    let ty = self
                        .random_element(d.nl_company_type)
                        .copied()
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    format!("{prod}{ty}")
                }
                _ => {
                    let store = self.random_element(d.nl_company_store).copied().unwrap_or("");
                    let last = self.last_name();
                    format!("{store} {last}")
                }
            };
            if self.boolean(50) {
                let suffix = self.company_suffix();
                return format!("{name} {suffix}");
            }
            return name;
        }

        let fmt = self
            .random_element(d.company_formats)
            .copied()
            .unwrap_or("{{lastName}} {{companySuffix}}");
        self.parse(fmt).unwrap_or_default()
    }

    /// Returns a company legal suffix (`Company::companySuffix`).
    pub fn company_suffix(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.company_suffix)
            .copied()
            .unwrap_or("Ltd")
            .to_owned()
    }

    /// Returns a job title (`Company::jobTitle`).
    pub fn job_title(&mut self) -> String {
        let d = self.locale.data();
        let fmt = self
            .random_element(d.job_title_format)
            .copied()
            .unwrap_or("{{word}}");
        self.parse(fmt).unwrap_or_default()
    }

    /// Returns a business catch phrase (`en_US\Company::catchPhrase` or `fr_FR`/`fr_BE` `Company::catchPhrase`).
    pub fn catch_phrase(&mut self) -> Result<String> {
        let d = self.locale.data();
        if !d.fr_catch_phrase_formats.is_empty() {
            for _ in 0..1_000 {
                let fmt = self
                    .random_element(d.fr_catch_phrase_formats)
                    .copied()
                    .unwrap_or("{{catchPhraseNoun}} {{catchPhraseVerb}} {{catchPhraseAttribute}}");
                let parsed = self.parse(fmt)?;
                let phrase = ucfirst_byte(&parsed);
                if is_fr_catch_phrase_valid(&phrase, d.fr_words_not_twice) {
                    return Ok(phrase);
                }
            }
            return Err(FakerError::Overflow {
                max_retries: 1_000,
                kind: "catch phrase",
            });
        }

        let groups = if d.us_catch_phrase_words.is_empty() {
            Locale::EnUs.data().us_catch_phrase_words
        } else {
            d.us_catch_phrase_words
        };
        let mut parts = Vec::with_capacity(groups.len());
        for group in groups {
            parts.push(self.random_element(group).copied().unwrap_or_default());
        }
        Ok(parts.join(" "))
    }

    /// Returns a French catch-phrase noun (`fr_FR\Company::catchPhraseNoun`).
    pub fn catch_phrase_noun(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.fr_noun)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a French catch-phrase attribute (`fr_FR\Company::catchPhraseAttribute`).
    pub fn catch_phrase_attribute(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.fr_attribute)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a French catch-phrase verb (`fr_FR\Company::catchPhraseVerb`).
    pub fn catch_phrase_verb(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.fr_verb)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a US corporate buzzword phrase (`en_US\Company::bs`).
    pub fn bs(&mut self) -> String {
        let d = self.locale.data();
        let groups = if d.us_bs_words.is_empty() {
            Locale::EnUs.data().us_bs_words
        } else {
            d.us_bs_words
        };
        let mut parts = Vec::with_capacity(groups.len());
        for group in groups {
            parts.push(self.random_element(group).copied().unwrap_or_default());
        }
        parts.join(" ")
    }

    /// Returns a synthetic US Employer Identification Number (`en_US\Company::ein`).
    pub fn ein(&mut self) -> String {
        let d = self.locale.data();
        let prefixes = if d.us_ein_prefixes.is_empty() {
            Locale::EnUs.data().us_ein_prefixes
        } else {
            d.us_ein_prefixes
        };
        let prefix = self.random_element(prefixes).copied().unwrap_or(10);
        let suffix = self.number_between(0, 9_999_999);
        format!("{prefix:02}-{suffix:07}")
    }

    /// Returns a synthetic UK VAT number (`en_GB\Company::vat`).
    pub fn gb_vat(&mut self, vat_type: GbVatType) -> Result<String> {
        match vat_type {
            GbVatType::Standard => self.generate_gb_standard_vat(),
            GbVatType::Branch => {
                let std = self.generate_gb_standard_vat()?;
                let branch = self.random_number(Some(3), true)?;
                Ok(format!("{std} {branch}"))
            }
            GbVatType::Government => {
                let num = self.number_between(0, 499);
                Ok(format!("GBGD{num:03}"))
            }
            GbVatType::HealthAuthority => {
                let num = self.number_between(500, 999);
                Ok(format!("GBHA{num}"))
            }
        }
    }

    fn generate_gb_standard_vat(&mut self) -> Result<String> {
        let first_block = self.number_between(100, 999);
        let second_block = self.random_number(Some(4), true)?;
        let input = format!("{first_block}{second_block}");
        let check = calculate_gb_vat_mod97(&input, true)?;
        // Note: PHP uses sprintf('%s%d %d %d', ...) which prints $check as %d!
        let check_num = check.parse::<i64>().unwrap_or(0);
        Ok(format!("GB{first_block} {second_block} {check_num}"))
    }

    /// Returns a synthetic Dutch VAT/BTW number (`nl_NL\Company::vat` / `nl_NL\Company::btw`).
    pub fn nl_vat(&mut self) -> Result<String> {
        let nine = self.random_number(Some(9), true)?;
        let two = self.random_number(Some(2), true)?;
        Ok(format!("NL{nine}B{two}"))
    }

    /// Returns a synthetic French SIREN company number (`fr_FR\Company::siren`).
    pub fn siren(&mut self, formatted: bool) -> Result<String> {
        let mut siren = self.numerify("%#######")?;
        siren.push(luhn::compute_check_digit(&siren));
        if formatted {
            Ok(format!("{} {} {}", &siren[0..3], &siren[3..6], &siren[6..9]))
        } else {
            Ok(siren)
        }
    }

    /// Returns a synthetic French SIRET establishment number (`fr_FR\Company::siret`).
    pub fn siret(&mut self, formatted: bool) -> Result<String> {
        let mut siret = self.siren(false)?;
        let d = self.locale.data();
        let nic_list = if d.fr_siret_nic_formats.is_empty() {
            Locale::FrFr.data().fr_siret_nic_formats
        } else {
            d.fr_siret_nic_formats
        };
        let nic_fmt = self.random_element(nic_list).copied().unwrap_or("000#");
        siret.push_str(&self.numerify(nic_fmt)?);
        siret.push(luhn::compute_check_digit(&siret));
        if formatted {
            Ok(format!(
                "{} {} {} {}",
                &siret[0..3],
                &siret[3..6],
                &siret[6..9],
                &siret[9..14]
            ))
        } else {
            Ok(siret)
        }
    }
}

fn ucfirst_byte(s: &str) -> String {
    let mut bytes = s.as_bytes().to_vec();
    if let Some(first) = bytes.first_mut()
        && first.is_ascii_lowercase()
    {
        *first = first.to_ascii_uppercase();
    }
    String::from_utf8(bytes).unwrap_or_else(|_| s.to_owned())
}

fn is_fr_catch_phrase_valid(phrase: &str, words: &[&str]) -> bool {
    for &w in words {
        if let (Some(first), Some(last)) = (phrase.find(w), phrase.rfind(w))
            && first != last
        {
            return false;
        }
    }
    true
}
