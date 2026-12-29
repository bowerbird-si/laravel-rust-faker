//! Checksum calculators matching `Faker\Calculator\*` and locale-specific validators.
//!
//! Provenance: logic translated from `fakerphp/faker` v1.24.1 (MIT, see `NOTICE`).

use crate::error::{FakerError, Result};

/// Luhn checksum helper (`Faker\Calculator\Luhn`).
pub mod luhn {
    use super::{FakerError, Result};

    fn checksum(digits: &str) -> u32 {
        let bytes = digits.as_bytes();
        let len = bytes.len();
        let mut sum: u32 = 0;

        let mut i = len;
        while i >= 1 {
            i -= 1;
            sum += u32::from(bytes[i].saturating_sub(b'0'));
            if i == 0 {
                break;
            }
            i -= 1;
            let doubled = u32::from(bytes[i].saturating_sub(b'0')) * 2;
            sum += (doubled / 10) + (doubled % 10);
        }

        sum % 10
    }

    /// Computes the Luhn check digit for `partial_number` (`Luhn::computeCheckDigit`).
    #[must_use]
    pub fn compute_check_digit(partial_number: &str) -> char {
        let mut with_zero = String::with_capacity(partial_number.len() + 1);
        with_zero.push_str(partial_number);
        with_zero.push('0');
        let rem = checksum(&with_zero);
        if rem == 0 {
            '0'
        } else {
            char::from(b'0' + (10 - rem) as u8)
        }
    }

    /// Validates whether `number` (ASCII digits only) passes the Luhn checksum (`Luhn::isValid`).
    #[must_use]
    pub fn is_valid(number: &str) -> bool {
        !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) && checksum(number) == 0
    }

    /// Appends the Luhn check digit to `partial_value` (`Luhn::generateLuhnNumber`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `partial_value` is empty or contains non-digits.
    pub fn generate_luhn_number(partial_value: &str) -> Result<String> {
        if partial_value.is_empty() || !partial_value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(FakerError::invalid_argument("Argument should be an integer."));
        }
        let mut out = String::with_capacity(partial_value.len() + 1);
        out.push_str(partial_value);
        out.push(compute_check_digit(partial_value));
        Ok(out)
    }
}

/// IBAN ISO 13616 mod-97 helper (`Faker\Calculator\Iban`).
pub mod iban {
    /// Computes the two-digit IBAN checksum (`Iban::checksum`).
    #[must_use]
    pub fn checksum(iban: &str) -> String {
        if iban.len() < 4 {
            return "00".to_owned();
        }
        let mut numeric = String::with_capacity(iban.len() * 2);
        for b in iban.as_bytes()[4..]
            .iter()
            .chain(&iban.as_bytes()[..2])
            .chain(b"00")
        {
            if b.is_ascii_uppercase() {
                let n = u32::from(*b - b'A') + 10;
                numeric.push(char::from(b'0' + (n / 10) as u8));
                numeric.push(char::from(b'0' + (n % 10) as u8));
            } else if b.is_ascii_digit() {
                numeric.push(char::from(*b));
            }
        }
        let check = 98u32.saturating_sub(mod97(&numeric));
        format!("{check:02}")
    }

    /// Computes `number mod 97` over an arbitrarily long ASCII digit string (`Iban::mod97`).
    #[must_use]
    pub fn mod97(number: &str) -> u32 {
        let mut acc: u32 = 0;
        for b in number.bytes() {
            if b.is_ascii_digit() {
                acc = (acc * 10 + u32::from(b - b'0')) % 97;
            }
        }
        acc
    }

    /// Validates whether `iban` has a valid ISO 13616 mod-97 checksum (`Iban::isValid`).
    #[must_use]
    pub fn is_valid(iban: &str) -> bool {
        if iban.len() < 5 || !iban.is_ascii() {
            return false;
        }
        checksum(iban) == iban[2..4]
    }
}

/// EAN-8 and EAN-13 checksum helper (`Faker\Calculator\Ean`).
pub mod ean {
    /// Computes the EAN check digit for a 7-digit or 12-digit prefix (`Ean::checksum`).
    #[must_use]
    pub fn checksum(digits: &str) -> u8 {
        let sequence: [u32; 2] = if digits.len() + 1 == 8 { [3, 1] } else { [1, 3] };
        let mut sum: u32 = 0;
        for (idx, b) in digits.bytes().enumerate() {
            sum += u32::from(b.saturating_sub(b'0')) * sequence[idx % 2];
        }
        ((10 - (sum % 10)) % 10) as u8
    }

    /// Validates an 8-digit or 13-digit EAN barcode (`Ean::isValid`).
    #[must_use]
    pub fn is_valid(ean: &str) -> bool {
        if (ean.len() != 8 && ean.len() != 13) || !ean.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        let expected = checksum(&ean[..ean.len() - 1]);
        let actual = ean.as_bytes()[ean.len() - 1] - b'0';
        expected == actual
    }
}

/// ISBN-10 checksum helper (`Faker\Calculator\Isbn`).
pub mod isbn {
    use super::{FakerError, Result};

    /// Computes the ISBN-10 check character (`'0'..='9'` or `'X'`) for a 9-digit prefix (`Isbn::checksum`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `input` is not 9 ASCII digits.
    pub fn checksum(input: &str) -> Result<char> {
        if input.len() != 9 || !input.bytes().all(|b| b.is_ascii_digit()) {
            return Err(FakerError::invalid_argument("Input length should be equal to 9"));
        }
        let mut sum: u32 = 0;
        for (pos, b) in input.bytes().enumerate() {
            sum += (10 - pos as u32) * u32::from(b - b'0');
        }
        let rem = (11 - (sum % 11)) % 11;
        Ok(if rem < 10 {
            char::from(b'0' + rem as u8)
        } else {
            'X'
        })
    }

    /// Validates an ISBN-10 string (`Isbn::isValid`).
    #[must_use]
    pub fn is_valid(isbn: &str) -> bool {
        if isbn.len() != 10 || !isbn.is_ascii() {
            return false;
        }
        let Ok(expected) = checksum(&isbn[..9]) else {
            return false;
        };
        isbn.as_bytes()[9] == expected as u8
    }
}

/// Computes the US ABA routing-number check digit (`en_US\Payment::calculateRoutingNumberChecksum`).
///
/// # Errors
/// Returns [`FakerError::InvalidArgument`] if `routing` is not 8 ASCII digits.
pub fn calculate_us_routing_checksum(routing: &str) -> Result<u8> {
    let b = routing.as_bytes();
    if b.len() != 8 || !b.iter().all(u8::is_ascii_digit) {
        return Err(FakerError::invalid_argument(
            "Routing prefix must be 8 ASCII digits",
        ));
    }
    let d = |i: usize| u32::from(b[i] - b'0');
    let sum = 7 * (d(0) + d(3) + d(6)) + 3 * (d(1) + d(4) + d(7)) + 9 * (d(2) + d(5));
    Ok((sum % 10) as u8)
}

/// Validates a 9-digit US ABA bank routing number.
#[must_use]
pub fn is_valid_us_routing(routing: &str) -> bool {
    if routing.len() != 9 || !routing.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    calculate_us_routing_checksum(&routing[..8]).is_ok_and(|c| c == routing.as_bytes()[8] - b'0')
}

/// Computes the UK VAT modulus-97 check digits (`en_GB\Company::calculateModulus97`).
///
/// # Errors
/// Returns [`FakerError::InvalidArgument`] if `input` is not 7 ASCII digits.
pub fn calculate_gb_vat_mod97(input: &str, use_9755: bool) -> Result<String> {
    let b = input.as_bytes();
    if b.len() != 7 || !b.iter().all(u8::is_ascii_digit) {
        return Err(FakerError::invalid_argument("UK VAT base must be 7 ASCII digits"));
    }
    let mut sum: i32 = 0;
    for (idx, byte) in b.iter().enumerate() {
        let mult = 8 - idx as i32;
        sum += i32::from(byte - b'0') * mult;
    }
    if use_9755 {
        sum += 55;
    }
    while sum > 0 {
        sum -= 97;
    }
    Ok(format!("{:02}", -sum))
}

/// Validates a Dutch 9-digit BSN (`nl_NL\Person::idNumber`) using the 11-test.
#[must_use]
pub fn is_valid_bsn(bsn: &str) -> bool {
    let b = bsn.as_bytes();
    if b.len() != 9 || !b.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let mut sum: i32 = 0;
    for (i, byte) in b.iter().enumerate().take(8) {
        sum += (9 - i as i32) * i32::from(byte - b'0');
    }
    sum -= i32::from(b[8] - b'0');
    sum % 11 == 0
}

/// Validates a Belgian 11-digit National Register Number (`nl_BE\Person::rrn`).
#[must_use]
pub fn is_valid_be_rrn(rrn: &str) -> bool {
    if rrn.len() != 11 || !rrn.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(base) = rrn[..9].parse::<u64>() else {
        return false;
    };
    let Ok(check) = rrn[9..11].parse::<u64>() else {
        return false;
    };
    (97 - (base % 97)) == check || (97 - ((2_000_000_000 + base) % 97)) == check
}

/// Validates a Belgian VAT number with mod-97 check (`nl_BE\Payment::vat`).
#[must_use]
pub fn is_valid_be_vat(vat: &str) -> bool {
    let digits: String = vat.chars().filter(char::is_ascii_digit).collect();
    if digits.len() != 10 || !digits.starts_with('0') {
        return false;
    }
    let Ok(first_seven) = digits[1..8].parse::<u64>() else {
        return false;
    };
    let Ok(check) = digits[8..10].parse::<u64>() else {
        return false;
    };
    (97 - (first_seven % 97)) == check
}

/// Validates a French NIR (`fr_FR\Person::nir`), formatted or unformatted.
#[must_use]
pub fn is_valid_fr_nir(nir: &str) -> bool {
    let clean: String = nir.chars().filter(|&c| c != ' ').collect();
    if clean.len() != 15 || !clean.is_ascii() {
        return false;
    }
    let body = clean[..13].replace("2A", "19").replace("2B", "18");
    let Ok(num) = body.parse::<u64>() else {
        return false;
    };
    let Ok(key) = clean[13..15].parse::<u64>() else {
        return false;
    };
    (97 - (num % 97)) == key
}

/// Validates a French VAT number (`fr_FR\Payment::vat`).
#[must_use]
pub fn is_valid_fr_vat(vat: &str) -> bool {
    let clean: String = vat.chars().filter(|&c| c != ' ').collect();
    let Some(rest) = clean.strip_prefix("FR") else {
        return false;
    };
    if rest.len() != 11 || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(key) = rest[..2].parse::<u64>() else {
        return false;
    };
    let siren = &rest[2..];
    let Ok(siren_num) = siren.parse::<u64>() else {
        return false;
    };
    luhn::is_valid(siren) && ((12 + 3 * (siren_num % 97)) % 97) == key
}

/// Validates a UK VAT number (`en_GB\Company::vat`).
#[must_use]
pub fn is_valid_gb_vat(vat: &str) -> bool {
    let Some(rest) = vat.strip_prefix("GB") else {
        return false;
    };
    if let Some(code) = rest.strip_prefix("GD").or_else(|| rest.strip_prefix("HA")) {
        return code.len() == 3
            && code.bytes().all(|b| b.is_ascii_digit())
            && (rest.starts_with("GD") == (code.as_bytes()[0] < b'5'));
    }
    if rest.len() > 15 {
        return false;
    }
    let parts: Vec<&str> = rest.split(' ').collect();
    if (parts.len() == 3 || parts.len() == 4)
        && parts[0].len() == 3
        && parts[1].len() == 4
        && (1..=2).contains(&parts[2].len())
        && parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit()))
    {
        if parts.len() == 4 && parts[3].len() != 3 {
            return false;
        }
        let base = format!("{}{}", parts[0], parts[1]);
        return calculate_gb_vat_mod97(&base, true).is_ok_and(|exp| exp == format!("{:0>2}", parts[2]));
    }
    false
}
