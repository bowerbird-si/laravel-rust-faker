//! Integration tests for the Laravel for Rust 0.3 adapter (`FakerServiceProvider`,
//! `FakerConfig`, `FakerHub`, `fake()`, and `FactoryFaker`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel::Application;
use laravel_rust_faker::{
    FactoryFaker, FakerConfig, FakerError, FakerHub, FakerServiceProvider, Locale, app_faker, fake, fake_for,
    fake_locale, fake_seeded,
};

#[test]
fn fake_helpers_are_deterministic_when_seeded() {
    let mut a = fake_seeded(42);
    let mut b = fake_for(Locale::EnUs, 42);
    assert_eq!(a.name(None), b.name(None));
    assert_eq!(a.city(), b.city());
    assert_eq!(a.company(), b.company());

    let mut nl = fake_locale(Locale::NlNl);
    nl.seed(Some(42));
    let mut nl2 = fake_for(Locale::NlNl, 42);
    assert_eq!(nl.name(None), nl2.name(None));
    assert_eq!(nl.postcode(), nl2.postcode());

    let default_gen = fake();
    assert_eq!(default_gen.locale(), Locale::EnUs);
}

#[test]
fn config_validates_locale_and_timezone() {
    let cfg = FakerConfig::default();
    assert_eq!(cfg.validate().unwrap(), Locale::EnUs);

    let mut bad_locale = FakerConfig::default();
    bad_locale.locale = "zz_ZZ".to_owned();
    assert!(matches!(
        bad_locale.validate(),
        Err(FakerError::UnknownLocale { .. })
    ));

    let mut bad_tz = FakerConfig::default();
    bad_tz.timezone = "Not/A_Real_Zone".to_owned();
    assert!(matches!(
        bad_tz.validate(),
        Err(FakerError::InvalidArgument { .. })
    ));
}

#[test]
fn factory_faker_generates_repeatable_seeder_batches() {
    let mut s1 = FactoryFaker::for_seeder(Locale::NlBe, "users_seeder");
    let mut s2 = FactoryFaker::for_seeder(Locale::NlBe, "users_seeder");

    let batch1 = s1.make_many(5, |i, f| Ok((i, f.name(None), f.city()))).unwrap();
    let batch2 = s2.make_many(5, |i, f| Ok((i, f.name(None), f.city()))).unwrap();
    assert_eq!(batch1, batch2);
    assert_eq!(batch1.len(), 5);
}

#[tokio::test]
async fn service_provider_boots_and_resolves_faker_hub() {
    let app = Application::configure()
        .with_env("APP_ENV", "testing")
        .with_env("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=")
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
    app.boot().await.unwrap();

    let hub = app.resolve::<FakerHub>().await;
    assert_eq!(hub.default_locale(), Locale::NlNl);

    let first_name = hub.with_default(|f| f.name(None));
    let mut fresh = hub.fresh();
    assert_eq!(first_name, fresh.name(None));

    // Locale switching inside the shared hub caches per-locale generators
    let fr_city = hub.with_locale(Locale::FrFr, |f| f.city());
    assert!(!fr_city.is_empty());

    // Resolving through the container helper inside booted() returns the same FakerHub singleton
    let hub2 = app.resolve::<FakerHub>().await;
    assert_eq!(hub2.default_locale(), Locale::NlNl);

    let app_with_booted = Application::configure()
        .with_env("APP_ENV", "testing")
        .with_env("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=")
        .with_providers(|providers| {
            providers.add(FakerServiceProvider::new());
        })
        .booted(|container| async move {
            let resolved = app_faker(&container).await?;
            assert_eq!(resolved.default_locale(), Locale::EnUs);
            Ok(())
        })
        .create();
    app_with_booted.boot().await.unwrap();
}

#[test]
fn documented_cookbook_and_calculator_examples_pass() {
    use laravel_rust_faker::calculators::iban;

    // Checksum calculator validation on intentionally invalid placeholder + dynamically generated synthetic IBAN
    assert!(!iban::is_valid("NL00XXXX0000000000"));
    let mut nl_gen = fake_for(Locale::NlNl, 42);
    let generated_iban = nl_gen.iban(Some("NL"), "", None).unwrap();
    assert!(iban::is_valid(&generated_iban));

    // Cookbook recipe 2: unique with explicit retry limit
    let mut faker = fake_for(Locale::EnGb, 99);
    let mut names = Vec::new();
    for _ in 0..5 {
        names.push(faker.unique_with_retries(false, 500).user_name().unwrap());
    }
    let unique_set: std::collections::HashSet<&String> = names.iter().collect();
    assert_eq!(unique_set.len(), 5);

    // Cookbook recipe 3: frozen clock
    let mut de = fake_for(Locale::DeDe, 42);
    de.set_fixed_now(Some(1_700_000_000));
    let recent = de.date_time_this_year(None, Some("UTC")).unwrap().to_iso8601();
    let expiry = de.credit_card_expiration_date_string(true, None).unwrap();
    assert!(recent.starts_with("2023-"));
    assert_eq!(expiry.len(), 5);
}
