//! Phone number provider matching `Faker\Provider\PhoneNumber` and locale overrides.

use crate::calculators::luhn;
use crate::data::core_tables::CORE_E164_FORMATS;
use crate::error::Result;
use crate::generator::Generator;

impl Generator {
    /// Returns a phone number formatted for the active locale (`PhoneNumber::phoneNumber`).
    pub fn phone_number(&mut self) -> Result<String> {
        let d = self.locale.data();
        let fmt = self
            .random_element(d.phone_formats)
            .copied()
            .unwrap_or("###-###-###");
        let parsed = self.parse(fmt)?;
        self.numerify(&parsed)
    }

    /// Returns an E.164 phone number (`PhoneNumber::e164PhoneNumber`).
    pub fn e164_phone_number(&mut self) -> Result<String> {
        let d = self.locale.data();
        let formats = if d.e164_formats.is_empty() {
            CORE_E164_FORMATS
        } else {
            d.e164_formats
        };
        let fmt = self.random_element(formats).copied().unwrap_or("+1##########");
        let parsed = self.parse(fmt)?;
        self.numerify(&parsed)
    }

    /// Returns a Luhn-valid 15-digit IMEI (`PhoneNumber::imei`).
    pub fn imei(&mut self) -> Result<String> {
        let mut imei = self.numerify("##############")?;
        imei.push(luhn::compute_check_digit(&imei));
        Ok(imei)
    }

    /// Returns a toll-free area code (`en_US\PhoneNumber::tollFreeAreaCode`, `de_DE\PhoneNumber::tollFreeAreaCode`).
    pub fn toll_free_area_code(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.toll_free_area_codes)
            .copied()
            .unwrap_or("800")
            .to_owned()
    }

    /// Returns a toll-free phone number (`en_US`, `de_DE`).
    pub fn toll_free_phone_number(&mut self) -> Result<String> {
        let d = self.locale.data();
        let fmt = self
            .random_element(d.toll_free_formats)
            .copied()
            .unwrap_or("800-###-####");
        let parsed = self.parse(fmt)?;
        self.numerify(&parsed)
    }

    /// Returns a US phone number with extension (`en_US\PhoneNumber::phoneNumberWithExtension`).
    pub fn phone_number_with_extension(&mut self) -> Result<String> {
        let d = self.locale.data();
        let fmt = self
            .random_element(d.formats_with_extension)
            .copied()
            .unwrap_or("###-###-#### x###");
        let parsed = self.parse(fmt)?;
        self.numerify(&parsed)
    }

    /// Returns a locale area code (`en_US\PhoneNumber::areaCode`, `de_DE\PhoneNumber::areaCode`).
    pub fn area_code(&mut self) -> Result<String> {
        let d = self.locale.data();
        let first_digit = self.number_between(2, 9) as u8;
        let regex = d
            .area_code_regexes
            .iter()
            .find_map(|&(digit, pat)| (digit == first_digit).then_some(pat))
            .unwrap_or("[0-9]{2}");
        let suffix = self.regexify(regex)?;
        Ok(format!("{first_digit}{suffix}"))
    }

    /// Returns a US NANPA exchange code (`en_US\PhoneNumber::exchangeCode`).
    pub fn exchange_code(&mut self) -> String {
        let d0 = self.number_between(2, 9);
        let d1 = self.random_digit();
        let d2 = if d1 == 1 {
            self.random_digit_not(1)
        } else {
            self.random_digit()
        };
        format!("{d0}{d1}{d2}")
    }

    /// Returns a German mobile prefix (`de_DE\PhoneNumber::mobileCode`).
    pub fn mobile_code(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.mobile_codes)
            .copied()
            .unwrap_or("151")
            .to_owned()
    }

    /// Returns a mobile phone number (`en_GB`, `fr_FR`, `de_DE`).
    pub fn mobile_number(&mut self) -> Result<String> {
        let d = self.locale.data();
        let fmt = self
            .random_element(d.mobile_formats)
            .copied()
            .unwrap_or("07#########");
        let parsed = self.parse(fmt)?;
        let num = self.numerify(&parsed)?;
        if self.locale == crate::data::Locale::DeDe {
            Ok(num.trim_start().to_owned())
        } else {
            Ok(num)
        }
    }

    /// Returns a French special-rate service number (`fr_FR\PhoneNumber::serviceNumber`).
    pub fn service_number(&mut self) -> Result<String> {
        let d = self.locale.data();
        let fmt = self
            .random_element(d.service_formats)
            .copied()
            .unwrap_or("08 {{phoneNumber08WithSeparator}}");
        let parsed = self.parse(fmt)?;
        self.numerify(&parsed)
    }

    /// Returns a French `06` mobile suffix without spaces (`fr_FR\PhoneNumber::phoneNumber06`).
    pub fn phone_number_06(&mut self) -> Result<String> {
        Ok(self.phone_number_06_with_separator()?.replace(' ', ""))
    }

    /// Returns a French `06` mobile suffix with spaces (`fr_FR\PhoneNumber::phoneNumber06WithSeparator`).
    pub fn phone_number_06_with_separator(&mut self) -> Result<String> {
        self.regexify(r"([0-24-8]\d|3[0-8]|9[589])( \d{2}){3}")
    }

    /// Returns a French `07` mobile suffix without spaces (`fr_FR\PhoneNumber::phoneNumber07`).
    pub fn phone_number_07(&mut self) -> Result<String> {
        Ok(self.phone_number_07_with_separator()?.replace(' ', ""))
    }

    /// Returns a French `07` mobile suffix with spaces (`fr_FR\PhoneNumber::phoneNumber07WithSeparator`).
    pub fn phone_number_07_with_separator(&mut self) -> Result<String> {
        self.regexify(r"([3-8]\d)( \d{2}){3}")
    }

    /// Returns a French `08` service suffix without spaces (`fr_FR\PhoneNumber::phoneNumber08`).
    pub fn phone_number_08(&mut self) -> Result<String> {
        Ok(self.phone_number_08_with_separator()?.replace(' ', ""))
    }

    /// Returns a French `08` service suffix with spaces (`fr_FR\PhoneNumber::phoneNumber08WithSeparator`).
    pub fn phone_number_08_with_separator(&mut self) -> Result<String> {
        self.regexify(r"([012]\d|(9[1-357-9])( \d{2}){3}")
    }
}
