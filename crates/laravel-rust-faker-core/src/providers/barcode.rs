//! Barcode provider matching `Faker\Provider\Barcode` and `Faker\Core\Barcode`.

use crate::calculators::{ean, isbn};
use crate::error::Result;
use crate::generator::Generator;

impl Generator {
    /// Generates a valid 13-digit EAN-13 barcode (`Barcode::ean13`).
    pub fn ean13(&mut self) -> Result<String> {
        let code = self.numerify("############")?;
        let check = ean::checksum(&code);
        Ok(format!("{code}{check}"))
    }

    /// Generates a valid 8-digit EAN-8 barcode (`Barcode::ean8`).
    pub fn ean8(&mut self) -> Result<String> {
        let code = self.numerify("#######")?;
        let check = ean::checksum(&code);
        Ok(format!("{code}{check}"))
    }

    /// Generates a valid 10-character ISBN-10 code (`Barcode::isbn10`).
    pub fn isbn10(&mut self) -> Result<String> {
        let code = self.numerify("#########")?;
        let check = isbn::checksum(&code)?;
        Ok(format!("{code}{check}"))
    }

    /// Generates a valid 13-digit ISBN-13 code (`Barcode::isbn13`).
    pub fn isbn13(&mut self) -> Result<String> {
        let group = self.number_between(8, 9);
        let body = self.numerify("#########")?;
        let prefix = format!("97{group}{body}");
        let check = ean::checksum(&prefix);
        Ok(format!("{prefix}{check}"))
    }
}
