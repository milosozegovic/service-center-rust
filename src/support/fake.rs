//! Fake data for factories and the demo seeders, in place of PHP Faker's `sr_Latn_RS` provider, which the PHP
//! version's factories used and Laravel Rust's `Faker` doesn't have.

use laravel::model::Faker;

pub const FIRST_NAMES: [&str; 30] = [
    "Aleksandar",
    "Bojan",
    "Branko",
    "Dejan",
    "Dragan",
    "Dušan",
    "Goran",
    "Igor",
    "Jovan",
    "Marko",
    "Milan",
    "Miloš",
    "Mladen",
    "Nenad",
    "Nikola",
    "Saša",
    "Slobodan",
    "Stefan",
    "Vladimir",
    "Zoran",
    "Ana",
    "Dragana",
    "Gordana",
    "Ivana",
    "Jelena",
    "Jovana",
    "Marija",
    "Milica",
    "Snežana",
    "Tijana",
];

pub const LAST_NAMES: [&str; 30] = [
    "Petrović",
    "Jovanović",
    "Nikolić",
    "Marković",
    "Đorđević",
    "Stojanović",
    "Ilić",
    "Stanković",
    "Pavlović",
    "Milošević",
    "Popović",
    "Kovačević",
    "Savić",
    "Tomić",
    "Lukić",
    "Simić",
    "Mitrović",
    "Radić",
    "Babić",
    "Vuković",
    "Kostić",
    "Janković",
    "Todorović",
    "Lazić",
    "Đurić",
    "Abadžić",
    "Aleksić",
    "Adamić",
    "Aksić",
    "Andić",
];

const STREETS: [&str; 5] = [
    "Kralja Milana",
    "Cara Dušana",
    "Nikole Tesle",
    "Mihajla Pupina",
    "Nikole Pašića",
];

/// Each `#` becomes a digit and each `?` a lowercase letter.
pub fn bothify(fake: &mut Faker, pattern: &str) -> String {
    pattern
        .chars()
        .map(|char| match char {
            '#' => char::from(b'0' + fake.number(0..=9u8)),
            '?' => char::from(b'a' + fake.number(0..=25u8)),
            _ => char,
        })
        .collect()
}

pub fn street_address(fake: &mut Faker) -> String {
    let prefix = if fake.boolean(50) { "Bulevar " } else { "" };

    format!("{prefix}{} {}", fake.pick(&STREETS), fake.number(1..=150u32))
}
