# Migrating from PHP

Side-by-side mapping from PHP `fakerphp/faker` v1.24.1 calls and Laravel `fake()` helpers to `laravel-rust-faker`, including deliberate differences.

## Before and after

PHP:

```php
$faker = Faker\Factory::create('nl_NL');
$faker->seed(42);
$name = $faker->name();
$digit = $faker->unique()->randomDigit();
$maybe = $faker->optional(0.5)->randomDigit();
```

Rust:

```rust
use laravel_rust_faker::{Locale, Result, fake_for};

fn run() -> Result<()> {
    let mut faker = fake_for(Locale::NlNl, 42);
    let _name = faker.name(None);
    let _digit = faker.unique().random_digit()?;
    let _maybe = faker.optional(0.5).random_digit();
    Ok(())
}
```

## API mapping

| PHP (`fakerphp/faker` / Laravel) | Rust (`laravel-rust-faker`) |
| --- | --- |
| `Faker\Factory::create()` | `Generator::new()` or `fake()` |
| `Faker\Factory::create('nl_NL')` | `Generator::with_locale(Locale::NlNl)` or `fake_locale(Locale::NlNl)` |
| `$faker->seed(42)` | `faker.seed(Some(42))` or `fake_seeded(42)` |
| `$faker->unique($reset, $max)` | `faker.unique()` / `faker.unique_with_retries(reset, max)` |
| `$faker->optional($weight, $default)` | `faker.optional(weight)` (`next` / `next_or`) |
| `$faker->valid($fn, $max)` | `faker.valid(predicate)` / `faker.valid_with_retries(predicate, max)` |
| `$faker->parse('{{firstName}} {{lastName}}')` | `faker.parse("{{firstName}} {{lastName}}")?` |
| `$faker->format('city')` | `faker.format("city")?` |
| `$faker->numberBetween($a, $b)` | `faker.number_between(a, b)` |
| `$faker->randomFloat($dec, $min, $max)` | `faker.random_float(dec, min, max)` |
| `$faker->numerify($s)` / `lexify` / `bothify` / `asciify` | `faker.numerify(s)?` / `lexify(s)?` / `bothify(s)?` / `asciify(s)?` |
| `$faker->regexify($re)` | `faker.regexify(re)?` |
| `$faker->sentence($nb, $var)` | `faker.sentence(nb, var)` |
| `$faker->realText($max, $idx)` | `faker.real_text(max, idx)?` |
| `$faker->iban($cc, $prefix, $len)` | `faker.iban(cc, prefix, len)?` |
| `$faker->creditCardNumber($ty, $fmt, $sep)` | `faker.credit_card_number(ty, fmt, sep)?` |
| `$faker->imageUrl(...)` | `faker.image_url(...)?` |
| `config('app.faker_locale')` (`APP_FAKER_LOCALE`) | `FakerConfig::locale` (`APP_FAKER_LOCALE`) |

## Deliberate differences

1. **`Image::image()` never touches the network.** PHP downloads a remote file from `via.placeholder.com`. Rust returns `Err(FakerError::NetworkDisabled)` so tests and seeders never trigger outbound HTTP requests. Use `image_url()` instead.
2. **`Internet::transliterate()` is ICU-free.** Rust always uses Faker's built-in ASCII table (matching PHP without `ext-intl`) so seeded `user_name()` and `email()` output stays identical regardless of system ICU versions.
3. **PHP ORM populators are omitted.** Doctrine, Propel, CakePHP, Mandango, and Spot adapters are PHP-only; use `FactoryFaker` and `FakerServiceProvider` in Laravel for Rust.
4. **Input and retry limits return `FakerError`.** Patterns longer than `MAX_PATTERN_LEN` (`4_096`), `regexify` quantifiers above `MAX_REGEX_REPEAT` (`1_000`), and `random_html` depths above `MAX_HTML_DEPTH` (`10`) return `FakerError::InputLimitExceeded`.

## Migration traps

- **Property access:** PHP allowed deprecated `$faker->name` property access. Rust exposes explicit methods (`faker.name(None)`) or string dispatch via `faker.format("name")?`.
- **Mutating RNG state:** `Generator` methods take `&mut self`. When sharing a generator across threads in a web app, use `FakerHub` rather than cloning an unseeded generator.
- **Clock-dependent methods:** PHP's `rrn()`, `firefox()`, and `creditCardExpirationDate()` read the system clock. Call `faker.set_fixed_now(Some(timestamp))` in tests that assert exact values.

## Dutch text

The `nl_NL` text provider uses the Belgian Dutch corpus for Markov text. Expect different text from PHP for that locale. Other providers still use their own locale data.
