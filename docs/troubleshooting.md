# Troubleshooting

Diagnose and resolve common errors from FakerError variants, locale resolution, unique retry caps, and clock-dependent fixtures.

## `FakerError::Overflow` from `unique()` or `valid()`

- **Symptom:** `unique()` or `valid()` returns `Err(FakerError::Overflow { max_retries, kind })`.
- **Cause:** The generator exhausted the value domain (for example requesting 11 unique values from `random_digit()`, which only has 10 digits) or the `valid()` predicate rejected every candidate within `max_retries`.
- **Fix:** Widen the domain, call `faker.reset_unique()` between independent runs, or raise the retry bound with `unique_with_retries(false, limit)` / `valid_with_retries(pred, limit)` (up to `MAX_ALLOWED_RETRIES = 100_000`).

## `FakerError::UnknownLocale` at startup or `from_locale_str()`

- **Symptom:** Application boot fails or `Generator::from_locale_str()` returns `Err(FakerError::UnknownLocale { locale })`.
- **Cause:** `APP_FAKER_LOCALE` is set to a typo or an upstream locale not yet enabled in this build.
- **Fix:** Use one of the supported locales (`en_US`, `en_GB`, `nl_NL`, `nl_BE`, `fr_BE`, `fr_FR`, `de_DE`; hyphenated tags like `nl-NL` are also accepted).

## `FakerError::InputLimitExceeded` on `regexify()` or `random_html()`

- **Symptom:** Pattern helpers or `random_html()` return `Err(FakerError::InputLimitExceeded { limit, actual, context })`.
- **Cause:** The input pattern exceeded `MAX_PATTERN_LEN` (`4_096` bytes), a quantifier exceeded `MAX_REGEX_REPEAT` (`1_000`), expanded output exceeded `MAX_REGEX_OUTPUT_LEN` (`65_536` bytes), or HTML depth/width exceeded `MAX_HTML_DEPTH` / `MAX_HTML_WIDTH`.
- **Fix:** Split large patterns or reduce quantifier upper bounds and HTML tree limits.

## `FakerError::NetworkDisabled` from `image()`

- **Symptom:** Calling `faker.image()` returns `Err(FakerError::NetworkDisabled { operation: "Image::image" })`.
- **Cause:** Remote image downloads are intentionally disabled to prevent outbound network calls in tests and seeders.
- **Fix:** Call `faker.image_url(...)` to generate placeholder URLs without network access, or use local fixture images with `faker.file(src, dst, true)`.

## Output differs between PHP and Rust on a seeded run

- **Symptom:** A seeded run produces different output than a local PHP script.
- **Cause:** Either PHP is older than 8.3 (where Faker used legacy `MT_RAND_PHP`), `ext-intl` is loaded in PHP for a name with `ß`/`œ`/`æ`, or a clock-dependent method (`dateTime`, `firefox`, `rrn`, `creditCardExpirationDate`) used different `now` timestamps.
- **Fix:** Compare against PHP 8.3+ (`MT_RAND_MT19937`) without `ext-intl`, and pass explicit timestamps or call `faker.set_fixed_now(Some(ts))`.
