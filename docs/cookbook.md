# Cookbook

Task-oriented recipes for seeding factories, enforcing uniqueness, testing with fixed clocks, and resolving FakerHub from a Laravel container.

## 1. Seed a repeatable factory batch

**Goal:** Build a deterministic list of records in a database seeder or integration test so snapshots stay stable across runs.

```rust
use laravel_rust_faker::{FactoryFaker, Locale, Result};

#[derive(Debug, PartialEq)]
struct CompanyRecord {
    name: String,
    city: String,
    postcode: String,
}

fn seed_companies() -> Result<Vec<CompanyRecord>> {
    let mut factory = FactoryFaker::for_seeder(Locale::NlBe, "companies_seeder");
    factory.make_many(4, |_index, faker| {
        Ok(CompanyRecord {
            name: faker.company(),
            city: faker.city(),
            postcode: faker.postcode(),
        })
    })
}
```

**How it works:** `FactoryFaker::for_seeder` hashes the seeder name with FNV-1a 32-bit and seeds the internal `PhpMt19937` generator. Running the seeder twice produces identical rows.

## 2. Generate unique values with explicit overflow handling

**Goal:** Draw unique values for a unique database column while handling exhaustion cleanly instead of looping forever.

```rust
use laravel_rust_faker::{FakerError, Locale, Result, fake_for};

fn unique_usernames(count: usize) -> Result<Vec<String>> {
    let mut faker = fake_for(Locale::EnGb, 99);
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        match faker.unique_with_retries(false, 500).user_name() {
            Ok(name) => names.push(name),
            Err(FakerError::Overflow { max_retries, .. }) => {
                return Err(FakerError::Overflow {
                    max_retries,
                    kind: "unique",
                });
            }
            Err(err) => return Err(err),
        }
    }
    Ok(names)
}
```

**Pitfalls:** Reuse the same `Generator` across rows so its unique-value table persists, and call `faker.reset_unique()` between independent test cases.

## 3. Freeze relative timestamps in tests

**Goal:** Keep `date_time_this_year`, `credit_card_expiration_date_string`, and `firefox` deterministic regardless of the system clock.

```rust
use laravel_rust_faker::{Locale, Result, fake_for};

fn deterministic_dates() -> Result<(String, String)> {
    let mut faker = fake_for(Locale::DeDe, 42);
    faker.set_fixed_now(Some(1_700_000_000));
    let recent = faker.date_time_this_year(None, Some("UTC"))?.to_iso8601();
    let expiry = faker.credit_card_expiration_date_string(true, None)?;
    Ok((recent, expiry))
}
```

**How it works:** `set_fixed_now(Some(unix_ts))` overrides the wall clock used for relative bounds without affecting explicit `date_time_between(start, end, tz)` calls.

## 4. Resolve `FakerHub` inside a Laravel application

**Goal:** Share configured default and per-locale generators across services and seeders registered in `laravel::Application`.

```rust
use laravel::Application;
use laravel_rust_faker::{FakerConfig, FakerHub, FakerServiceProvider, Locale};

async fn boot_with_faker() -> laravel::Result<String> {
    let app = Application::configure()
        .with_env("APP_ENV", "testing")
        .with_env("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=")
        .with_providers(|providers| {
            providers.add(FakerServiceProvider::new());
        })
        .with_config(|config, _env| {
            let section = config.section_mut::<FakerConfig>();
            section.locale = "fr_FR".to_owned();
            section.seed = Some(42);
        })
        .create();
    app.boot().await?;

    let hub = app.resolve::<FakerHub>().await;
    Ok(hub.with_locale(Locale::FrFr, |faker| faker.city()))
}
```

**How it works:** `FakerServiceProvider` validates `FakerConfig` during `boot()` and registers `FakerHub` as a thread-safe singleton. Invalid locales or timezones fail fast at application startup.
