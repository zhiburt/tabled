#![cfg(feature = "std")]

use tabled::{
    settings::{object::Rows, Alignment, DynCellOption, DynTableOption, Modify, Padding, Style},
    Table,
};

#[test]
fn boxed_table_options() {
    let options: Vec<Box<dyn DynTableOption<_, _, _>>> =
        vec![Box::new(Style::psql()), Box::new(Alignment::right())];

    let mut table = Table::new([["a"], ["long"]]);
    let mut expected = table.clone();
    assert_eq!(options[1].hint_change(), None);
    table.with(options);
    expected.with(Style::psql()).with(Alignment::right());
    assert_eq!(table.to_string(), expected.to_string());
}

#[test]
fn boxed_cell_options() {
    let options: Vec<Box<dyn DynCellOption<_, _>>> =
        vec![Box::new(Padding::zero()), Box::new(Alignment::right())];

    let mut table = Table::new([["a"], ["long"]]);
    let mut expected = table.clone();
    for option in options {
        table.with(Modify::new(Rows::new(1..)).with(option));
    }
    expected
        .modify(Rows::new(1..), Padding::zero())
        .modify(Rows::new(1..), Alignment::right());
    assert_eq!(table.to_string(), expected.to_string());
}
