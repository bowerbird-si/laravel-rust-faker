# Getting started

Install laravel-rust-faker, register FakerServiceProvider in a Laravel for Rust application, and generate deterministic fake data from a seed.

## Prerequisites

- Rust 1.99 or newer (edition 2024).
- Laravel for Rust `0.3` when using the `laravel-rust-faker` adapter crate.
- For framework-free projects, depend only on `laravel-rust-faker-core`.

## Install

Add the crate from Git until the first crates.io release is published:

```toml
[dependencies]
laravel-rust-faker = { git = "https://github.com/bowerbird-si/laravel-rust-faker" }
```

For framework-free usage without Laravel:

```toml
[dependencies]
laravel-rust-faker-core = { git = "https://github.com/bowerbird-si/laravel-rust-faker" }
```

## Minimal runnable example

This example matches [`crates/laravel-rust-faker/examples/quickstart.rs`](../crates/laravel-rust-faker/examples/quickstart.rs):

```rust
use laravel_rust_faker::{Locale, Result, fake_for};

fn main() -> Result<()> {
    let mut faker = fake_for(Locale::EnUs, 42);
    println!("{}", faker.name(None));
    println!("{}", faker.city());
    println!("{}", faker.sentence(6, true));
    Ok(())
}
```

## Register the Laravel service provider

Register `FakerServiceProvider` in your application builder to expose `FakerConfig` and the shared `FakerHub` singleton:

```rust
use laravel::Application;
use laravel_rust_faker::{FakerConfig, FakerServiceProvider};

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(FakerServiceProvider::new());
    })
    .with_config(|config, _env| {
        let section = config.section_mut::<FakerConfig>();
        section.locale = "nl_NL".to_owned();
        section.seed = Some(42);
        section.timezone = "Europe/Amsterdam".to_owned();
    })
    .create();
```

Environment variables read automatically by `FakerConfig`:

| Variable | Field | Default |
| --- | --- | --- |
| `APP_FAKER_LOCALE` | `FakerConfig::locale` | `"en_US"` |
| `APP_FAKER_SEED` | `FakerConfig::seed` | `None` |
| `APP_TIMEZONE` | `FakerConfig::timezone` | `"UTC"` |

## Next

- Explore every provider and locale in [Providers and locales](providers-and-locales.md).
- Copy factory and seeder recipes from the [Cookbook](cookbook.md).
- Check PHP equivalents in [Migrating from PHP](migrating-from-php.md).
