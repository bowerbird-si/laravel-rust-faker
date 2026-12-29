# Providers and locales

Reference for the deterministic PRNG, Generator modifiers, core providers, and supported locales shipped in laravel-rust-faker.

## Deterministic PRNG (`PhpMt19937`)

`Generator::seed(Some(n))` seeds an internal `PhpMt19937` instance reproducing PHP 8.3+ `mt_srand($seed, MT_RAND_MT19937)` and `mt_rand($min, $max)` range scaling for 32-bit and 64-bit spans. Calling `Generator::seed(None)` re-seeds from OS entropy via `getrandom`.

## Modifiers

| Modifier | Method | Behaviour |
| --- | --- | --- |
| Unique | `faker.unique()` / `faker.unique_with_retries(reset, max)` | Tracks previously returned values per formatter key and returns `Err(FakerError::Overflow)` after `max_retries` (default `10_000`, capped at `100_000`). Call `faker.reset_unique()` to clear history. |
| Optional | `faker.optional(weight)` | Calls the producer with probability `weight` (`0.0..=1.0`), returning `None` or a fallback via `next_or(default, ...)`. |
| Valid | `faker.valid(predicate)` / `faker.valid_with_retries(predicate, max)` | Retries until `predicate(&value)` returns `true`, or returns `Err(FakerError::Overflow)`. |

## Core providers

These providers and `Core\Version::semver` are available directly on `Generator`:

- **Base:** `random_digit`, `random_digit_not_null`, `random_digit_not_zero`, `random_digit_not`, `random_number`, `random_float`, `number_between`, `passthrough`, `random_letter`, `random_ascii`, `random_element`, `random_elements`, `random_key`, `shuffle_slice`, `shuffle_string`, `numerify`, `lexify`, `bothify`, `asciify`, `regexify`, `to_lower`, `to_upper`.
- **Lorem:** `word`, `words`, `words_text`, `sentence`, `sentences`, `sentences_text`, `paragraph`, `paragraphs`, `paragraphs_text`, `text`.
- **Person:** `name`, `first_name`, `first_name_male`, `first_name_female`, `last_name`, `title`, `title_male`, `title_female`, plus locale formatters (`person_prefix`, `person_suffix`, `ssn`, `nino`, `id_number`, `rrn`, `nir`).
- **Address:** `city`, `city_name`, `city_prefix`, `city_suffix`, `street_name`, `street_prefix`, `street_suffix`, `street_suffix_short`, `street_suffix_long`, `street_address`, `building_number`, `secondary_address`, `postcode`, `address`, `state`, `state_abbr`, `county`, `province`, `region`, `department_pair`, `department_name`, `department_number`, `country`, `latitude`, `longitude`, `local_coordinates`.
- **PhoneNumber:** `phone_number`, `e164_phone_number`, `imei`, plus locale formatters (`toll_free_area_code`, `toll_free_phone_number`, `phone_number_with_extension`, `area_code`, `exchange_code`, `mobile_code`, `mobile_number`, `service_number`, `phone_number_06*`, `phone_number_07*`, `phone_number_08*`).
- **Company:** `company`, `company_suffix`, `job_title`, `catch_phrase`, `bs`, `ein`, `gb_vat`, `nl_vat`, `siren`, `siret`.
- **Internet:** `email`, `safe_email`, `free_email`, `company_email`, `free_email_domain`, `safe_email_domain`, `user_name`, `password`, `domain_name`, `domain_word`, `tld`, `url`, `slug`, `ipv4`, `ipv6`, `local_ipv4`, `mac_address`.
- **DateTime:** `unix_time`, `date_time`, `date_time_ad`, `iso8601`, `date`, `time`, `date_time_between`, `date_time_in_interval`, `date_time_this_century`, `date_time_this_decade`, `date_time_this_year`, `date_time_this_month`, `am_pm`, `day_of_month`, `day_of_week`, `month`, `month_name`, `year`, `century`, `timezone`, `set_default_timezone`, `set_fixed_now`.
- **Payment:** `credit_card_type`, `credit_card_number`, `credit_card_expiration_date`, `credit_card_expiration_date_string`, `credit_card_details`, `iban`, `swift_bic_number`, `bank_account_number`, `bank_routing_number`, `payment_vat`, `bank`.
- **Color:** `hex_color`, `safe_hex_color`, `rgb_color_as_array`, `rgb_color`, `rgb_css_color`, `rgba_css_color`, `safe_color_name`, `color_name`, `hsl_color`, `hsl_color_as_array`.
- **File, Uuid, Barcode:** `mime_type`, `file_extension`, `file_path`, `file`, `uuid` (deterministic UUID v3), `ean13`, `ean8`, `isbn10`, `isbn13`.
- **Miscellaneous, Medical, Version:** `boolean`, `md5`, `sha1`, `sha256`, `locale_code`, `country_code`, `country_iso_alpha3`, `language_code`, `currency_code`, `emoji`, `blood_type`, `blood_rh`, `blood_group`, `semver`.
- **Text, UserAgent, Biased, HtmlLorem, Image:** `real_text`, `real_text_between`, `user_agent` and browser/platform methods, `biased_number_between`, `random_html`, `image_url` (offline placeholders only).

## Supported locales

| Locale | Enum variant | Notable locale-specific formatters |
| --- | --- | --- |
| `en_US` | `Locale::EnUs` | US names, addresses, states, `ssn`, `ein`, `bank_routing_number`, `catch_phrase`, `bs`, `real_text` |
| `en_GB` | `Locale::EnGb` | UK postcodes, counties, `nino`, `gb_vat` (standard/branch/gov/health), `mobile_number` |
| `nl_NL` | `Locale::NlNl` | Weighted Dutch surnames, Dutch postcodes/cities, `id_number` (BSN 11-test), `nl_vat`, Dutch color names, `real_text` with the Belgian Dutch corpus |
| `nl_BE` | `Locale::NlBe` | Flemish names/cities/postcodes, `rrn` (mod-97 National Register Number), `payment_vat` (mod-97), `real_text` |
| `fr_BE` | `Locale::FrBe` | Belgian French names, provinces, cities, French color names, Belgian `payment_vat` |
| `fr_FR` | `Locale::FrFr` | Regions, departments (`2A`/`2B`), `nir`, `siren`, `siret`, `payment_vat`, `mobile_number`, `service_number`, `real_text` |
| `de_DE` | `Locale::DeDe` | German names, states, street suffixes, `area_code`, `mobile_number`, `bank`, `real_text` |

Remaining upstream locales are tracked as `planned` in [`parity.toml`](../parity.toml).

## Checksum calculators

`laravel_rust_faker::calculators` exposes checksum helpers (`luhn`, `iban`, `ean`, `isbn`, and national/VAT validators). For example, an intentionally invalid placeholder such as `NL00XXXX0000000000` fails the ISO 13616 mod-97 check, while dynamically generated values pass:

```rust
use laravel_rust_faker::{Locale, Result, calculators::iban, fake_for};

fn check_iban() -> Result<()> {
    assert!(!iban::is_valid("NL00XXXX0000000000"));
    let mut faker = fake_for(Locale::NlNl, 42);
    let generated = faker.iban(Some("NL"), "", None)?;
    assert!(iban::is_valid(&generated));
    Ok(())
}
```
