# PHP Parity Conformance Suite

This directory holds the PHP oracle for `laravel-rust-faker` (and its tandem Go twin `laravel-go-faker`), pinned to `fakerphp/faker` `v1.24.1` (`e0ee18eb1e6dc3cda3ce9fd97e5a0689a88a64b5`).

## Fixture Count Rule

`[fixtures].count` in `parity.toml` is the total number of case entries in the `cases` arrays across all JSON fixture files in `conformance/fixtures/` (excluding `manifest.json`).

## Synthetic-Data Policy

Faker generates realistic personal-identifier formats (IBAN, BBAN, SWIFT/BIC, phone numbers, national IDs, VAT/company numbers, credit card numbers, emails, usernames, IP addresses, MAC addresses). Public fixtures must never contain a plaintext value that could belong to a real person.

- Non-personal formatters (RNG sequences, `Base`, `Lorem`, `Person` names/titles, `Address`, `Company` names/phrases, `Color`, `DateTime`, `File`, `Uuid`, `Barcode`, `Miscellaneous`, `Medical`, `Text`, `UserAgent`, `Biased`, `HtmlLorem`, `Image` URLs, `Version`) are stored in plaintext under `"mode": "plain"`.
- Every personal-identifier formatter is stored in `conformance/fixtures/personal-identifiers.json` under `"mode": "sha256"` (only the SHA-256 digest of the UTF-8 output, its length, a format regex, and a checksum rule name) or `"mode": "invariant"` (format regex and checksum rule for clock-dependent formatters such as `nl_BE` RRN). Plaintext values are never written to disk.

## Regenerating Fixtures

Run in the pinned container image via the kit:

```sh
scripts/kit parity regenerate
scripts/kit parity check
```
