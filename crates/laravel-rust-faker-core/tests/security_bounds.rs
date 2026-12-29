//! Security bounds, error handling, and non-panic tests for `laravel-rust-faker-core`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::str::FromStr;

use laravel_rust_faker_core::{
    FakerError, Generator, Locale, MAX_HTML_DEPTH, MAX_HTML_WIDTH, MAX_PATTERN_LEN,
};

#[test]
fn unique_overflow_is_bounded() {
    let mut faker = Generator::seeded(1);
    for _ in 0..10 {
        let _ = faker.unique().random_digit().unwrap();
    }
    let err = faker.unique().random_digit().unwrap_err();
    assert!(matches!(err, FakerError::Overflow { kind: "unique", .. }));
}

#[test]
fn valid_overflow_is_bounded() {
    let mut faker = Generator::seeded(1);
    let err = faker
        .valid_with_retries(|_: &i64| false, 15)
        .next(|g| Ok(g.random_digit()))
        .unwrap_err();
    assert!(matches!(
        err,
        FakerError::Overflow {
            max_retries: 15,
            kind: "valid"
        }
    ));
}

#[test]
fn image_download_never_uses_network() {
    let faker = Generator::seeded(42);
    let err = faker.image().unwrap_err();
    assert!(matches!(
        err,
        FakerError::NetworkDisabled {
            operation: "Image::image"
        }
    ));
}

#[test]
fn regexify_bothify_asciify_bounds_enforced() {
    let mut faker = Generator::seeded(42);
    let huge = "#".repeat(MAX_PATTERN_LEN + 1);
    assert!(matches!(
        faker.numerify(&huge),
        Err(FakerError::InputLimitExceeded { .. })
    ));
    assert!(matches!(
        faker.lexify(&huge),
        Err(FakerError::InputLimitExceeded { .. })
    ));
    assert!(matches!(
        faker.bothify(&huge),
        Err(FakerError::InputLimitExceeded { .. })
    ));
    assert!(matches!(
        faker.asciify(&huge),
        Err(FakerError::InputLimitExceeded { .. })
    ));
    assert!(matches!(
        faker.regexify(&huge),
        Err(FakerError::InputLimitExceeded { .. })
    ));

    // Huge quantifier repetition is rejected rather than OOMing
    assert!(matches!(
        faker.regexify("A{50000}"),
        Err(FakerError::InputLimitExceeded { .. })
    ));

    assert!(matches!(
        faker.regexify("(abcdefghij){1000}(abcdefghij){1000}"),
        Err(FakerError::InputLimitExceeded { .. })
    ));

    // HTML depth/width bounds enforced
    assert!(matches!(
        faker.random_html(MAX_HTML_DEPTH + 1, 2),
        Err(FakerError::InputLimitExceeded { .. })
    ));
    assert!(matches!(
        faker.random_html(2, MAX_HTML_WIDTH + 1),
        Err(FakerError::InputLimitExceeded { .. })
    ));
}

#[test]
fn bad_locale_and_format_never_panic() {
    assert!(matches!(
        Locale::from_str("xx_INVALID"),
        Err(FakerError::UnknownLocale { .. })
    ));
    assert!(matches!(
        Generator::from_locale_str(""),
        Err(FakerError::UnknownLocale { .. })
    ));

    let mut faker = Generator::seeded(42);
    assert!(matches!(
        faker.format("noSuchFormatter"),
        Err(FakerError::UnknownFormat { .. })
    ));
    assert!(matches!(
        faker.parse("hello {{noSuchFormatter}}"),
        Err(FakerError::UnknownFormat { .. })
    ));

    // Malformed regex inputs must not panic
    for weird in [
        "",
        "[",
        "]",
        "(",
        ")",
        "{999999999999999999999}",
        "\\",
        "[]",
        "()",
        "a{5,2}",
    ] {
        let _ = faker.regexify(weird);
    }

    // Invalid image format, invalid text bounds, invalid date bounds
    assert!(matches!(
        faker.image_url(100, 100, None, false, None, false, "webp"),
        Err(FakerError::InvalidArgument { .. })
    ));
    assert!(matches!(faker.text(4), Err(FakerError::InvalidArgument { .. })));
    assert!(matches!(
        faker.date_time_between(200, 100, Some("UTC")),
        Err(FakerError::InvalidArgument { .. })
    ));
    assert!(matches!(
        faker.random_number(Some(10), false),
        Err(FakerError::InvalidArgument { .. })
    ));
}

#[test]
fn file_copy_works_and_rejects_bad_directories() {
    let src = tempfile::tempdir().unwrap();
    let dst = tempfile::tempdir().unwrap();
    std::fs::write(src.path().join("sample.txt"), b"hello").unwrap();

    let mut faker = Generator::seeded(42);
    let copied = faker.file(src.path(), dst.path(), true).unwrap();
    assert!(copied.is_file());
    let mut again = Generator::seeded(42);
    assert!(again.file(src.path(), dst.path(), true).is_err());
    assert_eq!(copied.extension().and_then(|e| e.to_str()), Some("txt"));
    assert_eq!(std::fs::read(&copied).unwrap(), b"hello");

    assert!(matches!(
        faker.file(src.path(), src.path(), true),
        Err(FakerError::InvalidArgument { .. })
    ));
}

#[test]
fn firefox_and_credit_card_expiration_respect_fixed_clock() {
    let mut a = Generator::seeded(42);
    a.set_fixed_now(Some(1_700_000_000));
    let mut b = Generator::seeded(42);
    b.set_fixed_now(Some(1_700_000_000));

    assert_eq!(a.firefox(), b.firefox());
    assert_eq!(
        a.credit_card_expiration_date_string(true, None).unwrap(),
        b.credit_card_expiration_date_string(true, None).unwrap()
    );
    assert_eq!(
        a.date_time_this_decade(None, None).unwrap(),
        b.date_time_this_decade(None, None).unwrap()
    );
    assert_eq!(
        a.date_time_this_year(None, None).unwrap(),
        b.date_time_this_year(None, None).unwrap()
    );
    assert_eq!(
        a.date_time_this_month(None, None).unwrap(),
        b.date_time_this_month(None, None).unwrap()
    );
}

#[test]
fn provider_boundary_values() {
    use laravel_rust_faker_core::{BiasedFn, calculators};
    let mut f = Generator::seeded(7);
    assert!(f.real_text_between(1, usize::MAX, 2).is_err());
    assert!(f.text(usize::MAX).is_err());
    assert_eq!(f.words(usize::MAX).len(), 10_000);
    assert!(f.random_elements(&[1], Some(usize::MAX), true).is_err());
    assert!(f.parse(&"{".repeat(MAX_PATTERN_LEN + 1)).is_err());
    for n in [1024, 2048, 4096] {
        let template = "{".repeat(n);
        assert_eq!(f.parse(&template).unwrap(), template);
    }
    assert!(
        f.biased_number_between(i64::MIN, i64::MAX, BiasedFn::Sqrt)
            .is_ok()
    );
    assert!(!calculators::isbn::is_valid(&format!("{}é", "0".repeat(8))));
    assert!(!calculators::is_valid_fr_nir(&format!("{}é0", "0".repeat(12))));
}
