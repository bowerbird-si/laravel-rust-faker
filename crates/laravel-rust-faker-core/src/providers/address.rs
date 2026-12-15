//! Address provider matching `Faker\Provider\Address` and locale overrides.

use crate::data::Locale;
use crate::generator::Generator;

/// Geographic coordinate pair returned by [`Generator::local_coordinates`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coordinates {
    /// Latitude in decimal degrees (`-90.0..=90.0`).
    pub latitude: f64,
    /// Longitude in decimal degrees (`-180.0..=180.0`).
    pub longitude: f64,
}

impl Generator {
    /// Returns a city prefix (`en_US\Address::cityPrefix`, `en_GB\Address::cityPrefix`).
    pub fn city_prefix(&mut self) -> String {
        let d = self.locale.data();
        let list = if d.city_prefix.is_empty() {
            Locale::EnUs.data().city_prefix
        } else {
            d.city_prefix
        };
        self.random_element(list).copied().unwrap_or_default().to_owned()
    }

    /// Returns a city suffix (`Address::citySuffix`).
    pub fn city_suffix(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.city_suffix)
            .copied()
            .unwrap_or("Ville")
            .to_owned()
    }

    /// Returns a bare city name for locales that carry a city list (`nl_NL`, `nl_BE`, `fr_BE`, `de_DE`).
    pub fn city_name(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.city_names)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a street prefix (`fr_FR\Address::streetPrefix`, `fr_BE\Address::streetPrefix`).
    pub fn street_prefix(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.street_prefix)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a street suffix (`Address::streetSuffix`).
    pub fn street_suffix(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.street_suffix)
            .copied()
            .unwrap_or("Street")
            .to_owned()
    }

    /// Returns a short German street suffix (`de_DE\Address::streetSuffixShort`).
    pub fn street_suffix_short(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.street_suffix_short)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a long German street suffix (`de_DE\Address::streetSuffixLong`).
    pub fn street_suffix_long(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.street_suffix_long)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a building number (`Address::buildingNumber`, including `nl_NL` `bothify` and `de_DE` `regexify`).
    pub fn building_number(&mut self) -> String {
        let d = self.locale.data();
        let format = self.random_element(d.building_number).copied().unwrap_or("%#");
        match self.locale {
            Locale::NlNl => self.bothify(format).unwrap_or_default(),
            Locale::DeDe => {
                let num = self.numerify(format).unwrap_or_default();
                self.regexify(&num).unwrap_or_default()
            }
            _ => self.numerify(format).unwrap_or_default(),
        }
    }

    /// Returns a secondary address line (`en_US`, `en_GB`, `fr_FR`, `fr_BE`).
    pub fn secondary_address(&mut self) -> String {
        let d = self.locale.data();
        let list = if d.secondary_address_formats.is_empty() {
            Locale::EnUs.data().secondary_address_formats
        } else {
            d.secondary_address_formats
        };
        let format = self.random_element(list).copied().unwrap_or("Apt. ###");
        match self.locale {
            Locale::EnGb => self.bothify(format).unwrap_or_default(),
            _ => self.numerify(format).unwrap_or_default(),
        }
    }

    /// Returns a city (`Address::city`).
    pub fn city(&mut self) -> String {
        let d = self.locale.data();
        let format = self
            .random_element(d.city_formats)
            .copied()
            .unwrap_or("{{firstName}}{{citySuffix}}");
        self.parse(format).unwrap_or_default()
    }

    /// Returns a street name (`Address::streetName`).
    pub fn street_name(&mut self) -> String {
        let d = self.locale.data();
        let format = self
            .random_element(d.street_name_formats)
            .copied()
            .unwrap_or("{{lastName}} {{streetSuffix}}");
        self.parse(format).unwrap_or_default()
    }

    /// Returns a street address (`Address::streetAddress`).
    pub fn street_address(&mut self) -> String {
        let d = self.locale.data();
        let format = self
            .random_element(d.street_address_formats)
            .copied()
            .unwrap_or("{{buildingNumber}} {{streetName}}");
        self.parse(format).unwrap_or_default()
    }

    /// Returns a postal code (`Address::postcode`, including literal postcode tables in `en_GB`, `nl_NL`, `nl_BE`).
    pub fn postcode(&mut self) -> String {
        let d = self.locale.data();
        match self.locale {
            Locale::EnGb => self
                .random_element(d.postcode_formats)
                .copied()
                .unwrap_or_default()
                .to_owned(),
            Locale::NlNl | Locale::NlBe => self
                .random_element(d.postcodes_literal)
                .copied()
                .unwrap_or_default()
                .to_owned(),
            _ => {
                let fmt = self
                    .random_element(d.postcode_formats)
                    .copied()
                    .unwrap_or("#####");
                let raw = self.bothify(fmt).unwrap_or_default();
                Self::to_upper(&raw)
            }
        }
    }

    /// Returns a full formatted address (`Address::address`).
    pub fn address(&mut self) -> String {
        let d = self.locale.data();
        let format = self
            .random_element(d.address_formats)
            .copied()
            .unwrap_or("{{streetAddress}} {{postcode}} {{city}}");
        self.parse(format).unwrap_or_default()
    }

    /// Returns a state or province name (`en_US`, `nl_NL`, `nl_BE`, `de_DE`).
    pub fn state(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.state)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a two-letter US state abbreviation (`en_US\Address::stateAbbr`).
    pub fn state_abbr(&mut self) -> String {
        let d = self.locale.data();
        let list = if d.state_abbr.is_empty() {
            Locale::EnUs.data().state_abbr
        } else {
            d.state_abbr
        };
        self.random_element(list).copied().unwrap_or_default().to_owned()
    }

    /// Returns a UK county (`en_GB\Address::county`).
    pub fn county(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.county)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a Belgian French-language province (`fr_BE\Address::province`).
    pub fn province(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.province)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a French region (`fr_FR\Address::region`).
    pub fn region(&mut self) -> String {
        let d = self.locale.data();
        self.random_element(d.regions)
            .copied()
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns a French department `(code, name)` pair (`fr_FR\Address::department`).
    pub fn department_pair(&mut self) -> (&'static str, &'static str) {
        let d = self.locale.data();
        let list = if d.departments.is_empty() {
            Locale::FrFr.data().departments
        } else {
            d.departments
        };
        self.random_element(list).copied().unwrap_or(("75", "Paris"))
    }

    /// Returns a French department name (`fr_FR\Address::departmentName`).
    pub fn department_name(&mut self) -> String {
        self.department_pair().1.to_owned()
    }

    /// Returns a French department number (`fr_FR\Address::departmentNumber`).
    pub fn department_number(&mut self) -> String {
        self.department_pair().0.to_owned()
    }

    /// Returns a country name in the active locale (`Address::country`).
    pub fn country(&mut self) -> String {
        let d = self.locale.data();
        let list = if d.country.is_empty() {
            Locale::EnUs.data().country
        } else {
            d.country
        };
        self.random_element(list).copied().unwrap_or_default().to_owned()
    }

    /// Returns a random latitude in `min..=max` rounded to 6 decimal places (`Address::latitude`).
    pub fn latitude(&mut self, min: f64, max: f64) -> f64 {
        self.random_float_base(Some(6), min, Some(max))
    }

    /// Returns a random longitude in `min..=max` rounded to 6 decimal places (`Address::longitude`).
    pub fn longitude(&mut self, min: f64, max: f64) -> f64 {
        self.random_float_base(Some(6), min, Some(max))
    }

    /// Returns a random `(latitude, longitude)` pair (`Address::localCoordinates`).
    pub fn local_coordinates(&mut self) -> Coordinates {
        let latitude = self.latitude(-90.0, 90.0);
        let longitude = self.longitude(-180.0, 180.0);
        Coordinates { latitude, longitude }
    }
}
