#![cfg(feature = "std")]
#![cfg(feature = "assert")]

use std::iter::FromIterator;

#[cfg(feature = "derive")]
use tabled::Tabled;
use tabled::{
    assert::test_table,
    builder::Builder,
    settings::{
        object::{Rows, Segment},
        Format, Modify,
    },
    Table,
};

#[cfg(feature = "derive")]
#[derive(Tabled, Clone)]
struct Country {
    name: String,
    capital_city: String,
    area_km2: u32,
}

#[cfg(feature = "derive")]
#[derive(Tabled)]
#[tabled(rename_all = "Upper Title Case")]
struct UpperTitleCountry {
    name: String,
    capital_city: String,
    area_km2: u32,
}

#[cfg(feature = "derive")]
#[derive(Tabled)]
#[tabled(rename_all = "lower title case")]
struct LowerTitleCountry {
    name: String,
    capital_city: String,
    area_km2: u32,
}

const COUNTRIES: [(&str, &str, u32); 2] = [
    ("Afghanistan", "Kabul", 652_867),
    ("Angola", "Luanda", 1_246_700),
];

#[cfg(feature = "derive")]
fn upper_title_countries() -> Vec<UpperTitleCountry> {
    COUNTRIES
        .iter()
        .map(|(name, capital_city, area_km2)| UpperTitleCountry {
            name: name.to_string(),
            capital_city: capital_city.to_string(),
            area_km2: *area_km2,
        })
        .collect()
}

#[cfg(feature = "derive")]
fn lower_title_countries() -> Vec<LowerTitleCountry> {
    COUNTRIES
        .iter()
        .map(|(name, capital_city, area_km2)| LowerTitleCountry {
            name: name.to_string(),
            capital_city: capital_city.to_string(),
            area_km2: *area_km2,
        })
        .collect()
}

#[cfg(feature = "derive")]
fn countries() -> Vec<Country> {
    COUNTRIES
        .iter()
        .map(|(name, capital_city, area_km2)| Country {
            name: name.to_string(),
            capital_city: capital_city.to_string(),
            area_km2: *area_km2,
        })
        .collect()
}

// These snapshots only need `std` + `assert`: the table is built with `Builder`,
// so they also run when `derive` is off.
fn countries_table() -> Table {
    let mut rows: Vec<Vec<String>> = Vec::with_capacity(COUNTRIES.len() + 1);
    rows.push(vec![
        "name".to_string(),
        "capital_city".to_string(),
        "area_km2".to_string(),
    ]);

    for &(name, capital_city, area_km2) in COUNTRIES.iter() {
        rows.push(vec![
            name.to_string(),
            capital_city.to_string(),
            area_km2.to_string(),
        ]);
    }

    Builder::from_iter(rows).build()
}

// The dynamic and the derive (`#[tabled(rename_all = "...")]`) variants
// must produce identical tables.
#[cfg(feature = "derive")]
#[test]
fn format_upper_title_case_matches_derive() {
    let mut table = Table::new(countries());
    table.modify(Rows::first(), Format::upper_title_case());

    let derived = Table::new(upper_title_countries());

    assert_eq!(table.to_string(), derived.to_string());
}

#[cfg(feature = "derive")]
#[test]
fn format_lower_title_case_matches_derive() {
    let mut table = Table::new(countries());
    table.modify(Rows::first(), Format::lower_title_case());

    let derived = Table::new(lower_title_countries());

    assert_eq!(table.to_string(), derived.to_string());
}

test_table!(
    format_upper_title_case_test,
    {
        let mut table = countries_table();
        table.with(Modify::new(Rows::first()).with(Format::upper_title_case()));
        table
    },
    "+-------------+--------------+----------+"
    "| Name        | Capital City | Area Km2 |"
    "+-------------+--------------+----------+"
    "| Afghanistan | Kabul        | 652867   |"
    "+-------------+--------------+----------+"
    "| Angola      | Luanda       | 1246700  |"
    "+-------------+--------------+----------+"
);

test_table!(
    format_lower_title_case_test,
    {
        let mut table = countries_table();
        table.with(Modify::new(Segment::all()).with(Format::lower_title_case()));
        table
    },
    "+-------------+--------------+----------+"
    "| name        | capital city | area km2 |"
    "+-------------+--------------+----------+"
    "| afghanistan | kabul        | 652867   |"
    "+-------------+--------------+----------+"
    "| angola      | luanda       | 1246700  |"
    "+-------------+--------------+----------+"
);
