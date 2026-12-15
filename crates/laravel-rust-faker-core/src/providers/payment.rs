//! Payment provider matching `Faker\Provider\Payment` and locale overrides.

use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan, ZonedDateTime};

use crate::calculators::{calculate_us_routing_checksum, iban as iban_calc, luhn};
use crate::data::Locale;
use crate::data::core_tables::{CARD_PARAMS, CARD_VENDORS, IBAN_FORMATS};
use crate::error::{FakerError, Result};
use crate::generator::Generator;
use crate::providers::datetime::FakeDateTime;

/// Structured credit card details returned by [`Generator::credit_card_details`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreditCardDetails {
    /// Card vendor name (for example `"Visa"`).
    pub card_type: String,
    /// Luhn-valid synthetic card number.
    pub number: String,
    /// Cardholder name.
    pub name: String,
    /// Expiration date formatted as `"m/y"`.
    pub expiration_date: String,
}

impl Generator {
    /// Returns a credit card vendor name (`Payment::creditCardType`).
    pub fn credit_card_type(&mut self) -> String {
        self.random_element(CARD_VENDORS)
            .copied()
            .unwrap_or("Visa")
            .to_owned()
    }

    /// Returns a Luhn-valid synthetic credit card number (`Payment::creditCardNumber`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `card_type` is not a recognised vendor.
    pub fn credit_card_number(
        &mut self,
        card_type: Option<&str>,
        formatted: bool,
        separator: &str,
    ) -> Result<String> {
        let vendor = match card_type {
            Some(v) => v.to_owned(),
            None => self.credit_card_type(),
        };
        let masks = CARD_PARAMS
            .iter()
            .find_map(|&(name, list)| (name == vendor).then_some(list))
            .ok_or_else(|| FakerError::invalid_argument(format!("unknown credit card type `{vendor}`")))?;
        let mask = self.random_element(masks).copied().unwrap_or("4##############");
        let mut number = self.numerify(mask)?;
        number.push(luhn::compute_check_digit(&number));

        if formatted && number.len() >= 12 {
            let p1 = &number[0..4];
            let p2 = &number[4..8];
            let p3 = &number[8..12];
            let p4 = &number[12..];
            Ok(format!("{p1}{separator}{p2}{separator}{p3}{separator}{p4}"))
        } else {
            Ok(number)
        }
    }

    /// Returns a credit card expiration date (`Payment::creditCardExpirationDate`).
    pub fn credit_card_expiration_date(&mut self, valid: bool) -> Result<FakeDateTime> {
        let now = self.now_timestamp();
        let z = ZonedDateTime::new(
            Timestamp::from_second(now).unwrap_or(Timestamp::UNIX_EPOCH),
            TimeZone::UTC,
        );
        let end = z
            .checked_add(36.months())
            .map_or(now + 3 * 365 * 86_400, |d| d.timestamp().as_second());
        let start = if valid {
            now
        } else {
            z.checked_sub(36.months())
                .map_or(now - 3 * 365 * 86_400, |d| d.timestamp().as_second())
        };
        self.date_time_between(start, end, None)
    }

    /// Returns a formatted credit card expiration date string (`Payment::creditCardExpirationDateString`).
    pub fn credit_card_expiration_date_string(
        &mut self,
        valid: bool,
        format: Option<&str>,
    ) -> Result<String> {
        let dt = self.credit_card_expiration_date(valid)?;
        Ok(dt.format_php(format.unwrap_or("m/y")))
    }

    /// Returns structured synthetic credit card details (`Payment::creditCardDetails`).
    pub fn credit_card_details(&mut self, valid: bool) -> Result<CreditCardDetails> {
        let card_type = self.credit_card_type();
        let number = self.credit_card_number(Some(&card_type), false, "-")?;
        let name = self.name(None);
        let expiration_date = self.credit_card_expiration_date_string(valid, None)?;
        Ok(CreditCardDetails {
            card_type,
            number,
            name,
            expiration_date,
        })
    }

    /// Returns a synthetic ISO 13616 mod-97 valid IBAN (`Payment::iban`).
    pub fn iban(
        &mut self,
        country_code: Option<&str>,
        prefix: &str,
        length: Option<usize>,
    ) -> Result<String> {
        let cc = match country_code {
            Some(c) => c.to_ascii_uppercase(),
            None => self.random_key(IBAN_FORMATS).copied().unwrap_or("NL").to_owned(),
        };
        if cc.len() != 2 || !cc.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(FakerError::invalid_argument(format!(
                "invalid IBAN country code `{cc}`"
            )));
        }

        let fmt_opt = IBAN_FORMATS
            .iter()
            .find_map(|&(code, parts)| (code == cc).then_some(parts));

        let mut expanded = String::new();
        if let Some(parts) = fmt_opt {
            for &(cls, count) in parts {
                for _ in 0..count {
                    expanded.push(char::from(cls));
                }
            }
        } else {
            let len = length.unwrap_or(24).min(30);
            for _ in 0..len {
                expanded.push('n');
            }
        }

        let mut result = prefix.to_owned();
        let remaining = expanded.get(result.len()..).unwrap_or("");

        for ch in remaining.chars() {
            match ch {
                'a' => result.push(self.random_letter().to_ascii_uppercase()),
                'n' => result.push(char::from(b'0' + (self.random_digit() as u8))),
                _ => {
                    if self.boolean(50) {
                        result.push(char::from(b'0' + (self.random_digit() as u8)));
                    } else {
                        result.push(self.random_letter().to_ascii_uppercase());
                    }
                }
            }
        }

        let checksum = iban_calc::checksum(&format!("{cc}00{result}"));
        Ok(format!("{cc}{checksum}{result}"))
    }

    /// Returns a synthetic SWIFT/BIC code (`Payment::swiftBicNumber`).
    pub fn swift_bic_number(&mut self) -> Result<String> {
        self.regexify("^([A-Z]){4}([A-Z]){2}([0-9A-Z]){2}([0-9A-Z]{3})?$")
    }

    /// Returns a locale-specific bank account number (`en_US` numeric or European IBAN).
    pub fn bank_account_number(&mut self, prefix: &str, length: Option<usize>) -> Result<String> {
        match self.locale {
            Locale::EnUs => {
                let len = (self.number_between(0, 3)
                    + self.number_between(0, 3)
                    + self.number_between(0, 3)
                    + self.number_between(0, 3)
                    + 5) as usize;
                self.numerify(&"#".repeat(len))
            }
            Locale::EnGb => self.iban(Some("GB"), prefix, length),
            Locale::NlNl => self.iban(Some("NL"), prefix, length),
            Locale::NlBe | Locale::FrBe => self.iban(Some("BE"), prefix, length),
            Locale::FrFr => self.iban(Some("FR"), prefix, length),
            Locale::DeDe => self.iban(Some("DE"), prefix, length),
        }
    }

    /// Returns a synthetic US ABA bank routing number (`en_US\Payment::bankRoutingNumber`).
    pub fn bank_routing_number(&mut self) -> Result<String> {
        let district = self.number_between(1, 12);
        let ty = self
            .random_element(&[0_i64, 0, 0, 0, 20, 20, 60])
            .copied()
            .unwrap_or(0);
        let clearing_center = self.random_digit_not_null();
        let state = self.random_digit();
        let institution = self.random_number(Some(4), true)?;
        let prefix = format!(
            "{:02}{clearing_center:01}{state:01}{institution:04}",
            district + ty
        );
        let check = calculate_us_routing_checksum(&prefix)?;
        Ok(format!("{prefix}{check}"))
    }

    /// Returns a locale-specific VAT number (`nl_BE\Payment::vat`, `fr_BE\Payment::vat`, `fr_FR\Payment::vat`, `nl_NL\Company::vat`, `en_GB\Company::vat`).
    pub fn payment_vat(&mut self, spaced_national_prefix: bool) -> Result<String> {
        match self.locale {
            Locale::NlBe => {
                let prefix = if spaced_national_prefix { "BE " } else { "BE" };
                let first_seven = self.random_number(Some(7), true)?;
                let checksum = 97 - (first_seven % 97);
                Ok(format!("{prefix}0{first_seven}{checksum:02}"))
            }
            Locale::FrBe => {
                let prefix = if spaced_national_prefix { "BE " } else { "BE" };
                let nine = self.random_number(Some(9), true)?;
                Ok(format!("{prefix}0{nine}"))
            }
            Locale::FrFr => {
                let siren = self.siren(false)?;
                let siren_num = siren.parse::<u64>().unwrap_or(0);
                let key = (12 + 3 * (siren_num % 97)) % 97;
                if spaced_national_prefix {
                    Ok(format!(
                        "FR {key:02} {} {} {}",
                        &siren[0..3],
                        &siren[3..6],
                        &siren[6..9]
                    ))
                } else {
                    Ok(format!("FR{key:02}{siren}"))
                }
            }
            Locale::NlNl => self.nl_vat(),
            Locale::EnGb => self.gb_vat(crate::providers::company::GbVatType::Standard),
            _ => self.nl_vat(),
        }
    }

    /// Returns a German bank name (`de_DE\Payment::bank`).
    pub fn bank(&mut self) -> String {
        let d = self.locale.data();
        let list = if d.banks.is_empty() {
            Locale::DeDe.data().banks
        } else {
            d.banks
        };
        self.random_element(list).copied().unwrap_or_default().to_owned()
    }
}
