# Security and safety limits

Trust boundaries, resource caps, offline guarantees, and synthetic-data rules enforced by laravel-rust-faker.

## Not cryptographically secure

`PhpMt19937` reproduces PHP's non-cryptographic Mersenne Twister (`MT19937`) for test and fixture parity. Never use `laravel-rust-faker` to generate production passwords, session tokens, API keys, CSRF tokens, or encryption nonces.

## Safety bounds

Every unbounded loop or expansion present in dynamic Faker inputs is capped:

| Operation | Limit constant | Value | Error on overflow |
| --- | --- | --- | --- |
| `unique()` / `valid()` retries | `DEFAULT_MAX_RETRIES` / `MAX_ALLOWED_RETRIES` | `10_000` default, `100_000` max | `FakerError::Overflow` |
| `numerify` / `lexify` / `bothify` / `asciify` / `regexify` input | `MAX_PATTERN_LEN` | `4_096` bytes | `FakerError::InputLimitExceeded` |
| `regexify` single quantifier repeat | `MAX_REGEX_REPEAT` | `1_000` | `FakerError::InputLimitExceeded` |
| `regexify` output size | `MAX_REGEX_OUTPUT_LEN` | `65_536` bytes | `FakerError::InputLimitExceeded` |
| `parse()` template nesting | `MAX_PARSE_DEPTH` | `16` | `FakerError::InputLimitExceeded` |
| `random_html()` depth / width | `MAX_HTML_DEPTH` / `MAX_HTML_WIDTH` | `10` / `20` | `FakerError::InputLimitExceeded` |

Library code forbids `unsafe` (`#![forbid(unsafe_code)]`) and denies `unwrap()` / `expect()` via workspace Clippy lints. Invalid locales, format names, date bounds, and malformed regex inputs return `Err(FakerError)` without panicking.

## Offline guarantee

`laravel-rust-faker-core` and `laravel-rust-faker` perform zero network I/O and depend on no HTTP client. `Generator::image_url()` builds placeholder URL strings locally; `Generator::image()` always returns `Err(FakerError::NetworkDisabled)`.

## Synthetic-data rule

Faker produces syntactically valid IBANs, credit card numbers, phone numbers, national IDs, and VAT numbers. Never commit generated personal-identifier values into public repositories, fixtures, screenshots, or documentation:

- Parity fixtures for personal-identifier formatters store only the SHA-256 digest of seeded output alongside format regex and checksum assertions.
- A repository-wide scan test (`crates/laravel-rust-faker-core/tests/synthetic_data_scan.rs`) fails CI if any fixture, test, example, or documentation file contains a plaintext IBAN, card number, phone number, national ID, or VAT number (reporting only path and line/column, never the value).

## Reporting vulnerabilities

See [SECURITY.md](../SECURITY.md) for private vulnerability reporting and supported release lines.
