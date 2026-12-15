//! Quick-start example compiled in CI and mirrored in README.md.

use laravel_rust_faker::{FactoryFaker, Locale, Result, fake_for};

#[derive(Debug)]
struct DemoProfile {
    name: String,
    city: String,
    company: String,
    tagline: String,
}

fn main() -> Result<()> {
    // Seeded generator matching PHP fakerphp/faker v1.24.1 output byte-for-byte.
    let mut faker = fake_for(Locale::EnUs, 42);
    let name = faker.name(None);
    let city = faker.city();
    let sentence = faker.sentence(6, true);
    println!("{name} — {city}: {sentence}");

    // Unique modifier guarantees no duplicates within the retry bound.
    let digits: Vec<i64> = (0..5)
        .map(|_| faker.unique().random_digit())
        .collect::<Result<_>>()?;
    println!("unique digits: {digits:?}");

    // Deterministic seeder batch for factories and seeders.
    let mut factory = FactoryFaker::for_seeder(Locale::NlNl, "profiles_seeder");
    let profiles = factory.make_many(3, |_idx, f| {
        Ok(DemoProfile {
            name: f.name(None),
            city: f.city(),
            company: f.company(),
            tagline: f.sentence(5, true),
        })
    })?;
    println!(
        "seeded {} Dutch profiles (first: {} at {}, {} — {})",
        profiles.len(),
        profiles[0].name,
        profiles[0].company,
        profiles[0].city,
        profiles[0].tagline
    );

    Ok(())
}
