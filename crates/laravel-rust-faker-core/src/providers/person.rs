//! Person provider matching `Faker\Provider\Person` and locale overrides.

use crate::data::Locale;
use crate::error::Result;
use crate::generator::Generator;

/// Gender filter for [`Generator::name`], [`Generator::first_name`], [`Generator::title`],
/// [`Generator::rrn`], and [`Generator::nir`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Gender {
    /// Male (`Person::GENDER_MALE`).
    Male,
    /// Female (`Person::GENDER_FEMALE`).
    Female,
}

impl Generator {
    /// Returns a full name for the active locale (`Person::name`).
    pub fn name(&mut self, gender: Option<Gender>) -> String {
        let d = self.locale.data();
        let format = match gender {
            Some(Gender::Male) => self
                .random_element(d.male_name_formats)
                .copied()
                .unwrap_or("{{firstNameMale}} {{lastName}}"),
            Some(Gender::Female) => self
                .random_element(d.female_name_formats)
                .copied()
                .unwrap_or("{{firstNameFemale}} {{lastName}}"),
            None => {
                let mut combined =
                    Vec::with_capacity(d.male_name_formats.len() + d.female_name_formats.len());
                combined.extend_from_slice(d.male_name_formats);
                combined.extend_from_slice(d.female_name_formats);
                self.random_element(&combined)
                    .copied()
                    .unwrap_or("{{firstNameMale}} {{lastName}}")
            }
        };
        self.parse(format).unwrap_or_default()
    }

    /// Returns a first name (`Person::firstName`).
    pub fn first_name(&mut self, gender: Option<Gender>) -> String {
        match gender {
            Some(Gender::Male) => self.first_name_male(),
            Some(Gender::Female) => self.first_name_female(),
            None => {
                let format = self
                    .random_element(&["{{firstNameMale}}", "{{firstNameFemale}}"])
                    .copied()
                    .unwrap_or("{{firstNameMale}}");
                self.parse(format).unwrap_or_default()
            }
        }
    }

    /// Returns a male first name (`Person::firstNameMale`).
    pub fn first_name_male(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.first_name_male)
            .copied()
            .unwrap_or("John")
            .to_owned()
    }

    /// Returns a female first name (`Person::firstNameFemale`).
    pub fn first_name_female(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.first_name_female)
            .copied()
            .unwrap_or("Jane")
            .to_owned()
    }

    /// Returns a last name (`Person::lastName`, including `nl_NL` weighted selection).
    pub fn last_name(&mut self) -> String {
        let d = self.locale.data();
        if self.locale == Locale::NlNl {
            let det = self.number_between(0, 25);
            let list = if det == 0 {
                d.nl_long_last_names
            } else if det <= 10 {
                d.nl_common_dutch_last_names
            } else if det <= 15 {
                d.nl_common_foreign_last_names
            } else {
                d.nl_dutch_last_names
            };
            return self
                .random_element(list)
                .copied()
                .unwrap_or("de Vries")
                .to_owned();
        }
        self.random_element(d.last_name)
            .copied()
            .unwrap_or("Doe")
            .to_owned()
    }

    /// Returns a person title (`Person::title`).
    pub fn title(&mut self, gender: Option<Gender>) -> String {
        let d = self.locale.data();
        if !d.title_neutral.is_empty() {
            return self
                .random_element(d.title_neutral)
                .copied()
                .unwrap_or("dr.")
                .to_owned();
        }
        match gender {
            Some(Gender::Male) => self.title_male(),
            Some(Gender::Female) => self.title_female(),
            None => {
                let format = self
                    .random_element(&["{{titleMale}}", "{{titleFemale}}"])
                    .copied()
                    .unwrap_or("{{titleMale}}");
                self.parse(format).unwrap_or_default()
            }
        }
    }

    /// Returns a male title (`Person::titleMale`).
    pub fn title_male(&mut self) -> String {
        let d = self.locale.data();
        let list = if !d.title_neutral.is_empty() {
            d.title_neutral
        } else {
            d.title_male
        };
        self.random_element(list).copied().unwrap_or("Mr.").to_owned()
    }

    /// Returns a female title (`Person::titleFemale`).
    pub fn title_female(&mut self) -> String {
        let d = self.locale.data();
        let list = if !d.title_neutral.is_empty() {
            d.title_neutral
        } else {
            d.title_female
        };
        self.random_element(list).copied().unwrap_or("Mrs.").to_owned()
    }

    /// Returns a name suffix for locales that define one (`en_US`, `nl_NL`, `de_DE`).
    pub fn person_suffix(&mut self) -> String {
        let d = self.locale.data();
        let list = if d.person_suffix.is_empty() {
            Locale::EnUs.data().person_suffix
        } else {
            d.person_suffix
        };
        self.random_element(list).copied().unwrap_or_default().to_owned()
    }

    /// Returns a Dutch/French surname prefix (`nl_NL\Person::prefix`, `fr_FR\Person::prefix`).
    pub fn person_prefix(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.person_prefix)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a synthetic US Social Security Number (`en_US\Person::ssn`).
    pub fn ssn(&mut self) -> String {
        let area = if self.boolean(50) {
            self.number_between(1, 665)
        } else {
            self.number_between(667, 899)
        };
        let group = self.number_between(1, 99);
        let serial = self.number_between(1, 9999);
        format!("{area:03}-{group:02}-{serial:04}")
    }

    /// Returns a synthetic UK National Insurance Number (`en_GB\Person::nino`).
    pub fn nino(&mut self) -> Result<String> {
        const ALLOW: &[&str] = &[
            "A", "B", "C", "E", "G", "H", "J", "K", "L", "M", "N", "O", "P", "R", "S", "T", "W", "X", "Y",
            "Z",
        ];
        const BAN: &[&str] = &["BG", "GB", "KN", "NK", "NT", "TN", "ZZ"];
        let prefix = loop {
            let pair = self.random_elements(ALLOW, Some(2), true)?;
            let p = format!("{}{}", pair[0], pair[1]);
            if !BAN.contains(&p.as_str()) && !p.ends_with('O') {
                break p;
            }
        };
        let digits = self.numerify("######")?;
        let suffix = self.random_element(&["A", "B", "C", "D"]).copied().unwrap_or("A");
        Ok(format!("{prefix}{digits}{suffix}"))
    }

    /// Returns a synthetic Dutch 9-digit BSN (`nl_NL\Person::idNumber`).
    pub fn id_number(&mut self) -> String {
        let mut nr = [0_i64; 9];
        for slot in nr.iter_mut().take(8).skip(1) {
            *slot = self.random_digit();
        }
        nr[8] = self.number_between(0, 6);

        let bsn =
            9 * nr[8] + 8 * nr[7] + 7 * nr[6] + 6 * nr[5] + 5 * nr[4] + 4 * nr[3] + 3 * nr[2] + 2 * nr[1];
        nr[0] = bsn - (bsn / 11) * 11;

        if nr[0] > 9 {
            if nr[1] > 0 {
                nr[0] = 8;
                nr[1] -= 1;
            } else {
                nr[0] = 1;
                nr[1] += 1;
            }
        }

        let mut out = String::with_capacity(9);
        for d in nr.iter().rev() {
            out.push(char::from(b'0' + (*d as u8)));
        }
        out
    }

    /// Returns a synthetic Belgian 11-digit National Register Number (`nl_BE\Person::rrn`).
    pub fn rrn(&mut self, gender: Option<Gender>) -> String {
        let mut middle = self.number_between(1, 997);
        match gender {
            Some(Gender::Male) if middle % 2 == 0 => {
                middle += 1;
            }
            Some(Gender::Female) if middle % 2 == 1 => {
                middle += 1;
            }
            _ => {}
        }
        let middle_str = format!("{middle:03}");

        let dt = self.date_time_this_century(None, None);
        let year = dt.year();
        let dob = format!("{:02}{:02}{:02}", year.rem_euclid(100), dt.month(), dt.day());
        let base_str = if year >= 2000 {
            format!("2{dob}{middle_str}")
        } else {
            format!("{dob}{middle_str}")
        };
        let check_num = base_str.parse::<u64>().unwrap_or(0);
        let rest = 97 - (check_num % 97);
        format!("{dob}{middle_str}{rest:02}")
    }

    /// Returns a synthetic French NIR / INSEE number (`fr_FR\Person::nir`).
    pub fn nir(&mut self, gender: Option<Gender>, formatted: bool) -> Result<String> {
        let gender_digit = match gender {
            Some(Gender::Male) => 1,
            Some(Gender::Female) => 2,
            None => self.number_between(1, 2),
        };
        let year_str = self.numerify("##")?;
        let month = self.number_between(1, 12);
        let dept_code = self.department_pair().0;

        let town = if dept_code.len() == 2 {
            self.numerify("###")?
        } else {
            self.numerify("##")?
        };
        let order = self.numerify("###")?;

        let body = format!("{gender_digit}{year_str}{month:02}{dept_code}{town}{order}");
        let numeric_body = match dept_code {
            "2A" => body.replace("2A", "19"),
            "2B" => body.replace("2B", "18"),
            _ => body.clone(),
        };
        let nir_int = numeric_body.parse::<u64>().unwrap_or(0);
        let key = 97 - (nir_int % 97);
        let full = format!("{body}{key:02}");

        if formatted {
            Ok(format!(
                "{} {} {} {} {} {} {}",
                &full[0..1],
                &full[1..3],
                &full[3..5],
                &full[5..7],
                &full[7..10],
                &full[10..13],
                &full[13..15],
            ))
        } else {
            Ok(full)
        }
    }
}
