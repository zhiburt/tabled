//! This module contains a list of primitives to help to modify a [`Table`].
//!
//! [`Table`]: crate::Table

mod format_config;
mod format_content;
mod format_positioned;

pub use format_config::FormatConfig;
pub use format_content::FormatContent;
pub use format_positioned::FormatContentPositioned;
use papergrid::config::Position;

/// A formatting function of particular cells on a [`Table`].
///
/// [`Table`]: crate::Table
#[derive(Debug)]
pub struct Format;

impl Format {
    /// This function creates a new [`Format`] instance, so
    /// it can be used as a grid setting.
    ///
    /// # Example
    ///
    /// ```
    /// use tabled::{Table, settings::{Format, object::Rows, Modify}};
    ///
    /// let data = vec![
    ///     (0, "Grodno", true),
    ///     (1, "Minsk", true),
    ///     (2, "Hamburg", false),
    ///     (3, "Brest", true),
    /// ];
    ///
    /// let table = Table::new(&data)
    ///                .with(Modify::new(Rows::new(1..)).with(Format::content(|s| format!(": {} :", s))))
    ///                .to_string();
    ///
    /// assert_eq!(
    ///     table,
    ///     "+-------+-------------+-----------+\n\
    ///      | i32   | &str        | bool      |\n\
    ///      +-------+-------------+-----------+\n\
    ///      | : 0 : | : Grodno :  | : true :  |\n\
    ///      +-------+-------------+-----------+\n\
    ///      | : 1 : | : Minsk :   | : true :  |\n\
    ///      +-------+-------------+-----------+\n\
    ///      | : 2 : | : Hamburg : | : false : |\n\
    ///      +-------+-------------+-----------+\n\
    ///      | : 3 : | : Brest :   | : true :  |\n\
    ///      +-------+-------------+-----------+"
    /// );
    /// ```
    pub fn content<F>(f: F) -> FormatContent<F>
    where
        F: FnMut(&str) -> String,
    {
        FormatContent::new(f)
    }

    /// This function creates a new [`FormatContentPositioned`], so
    /// it can be used as a grid setting.
    ///
    /// It's different from [`Format::content`] as it also provides a row and column index.
    ///
    /// # Example
    ///
    /// ```
    /// use tabled::{Table, settings::{Format, object::Rows, Modify}};
    ///
    /// let data = vec![
    ///     (0, "Grodno", true),
    ///     (1, "Minsk", true),
    ///     (2, "Hamburg", false),
    ///     (3, "Brest", true),
    /// ];
    ///
    /// let table = Table::new(&data)
    ///                .modify(Rows::one(0), Format::positioned(|_, p| p.col.to_string()))
    ///                .to_string();
    ///
    /// assert_eq!(
    ///     table,
    ///     "+---+---------+-------+\n\
    ///      | 0 | 1       | 2     |\n\
    ///      +---+---------+-------+\n\
    ///      | 0 | Grodno  | true  |\n\
    ///      +---+---------+-------+\n\
    ///      | 1 | Minsk   | true  |\n\
    ///      +---+---------+-------+\n\
    ///      | 2 | Hamburg | false |\n\
    ///      +---+---------+-------+\n\
    ///      | 3 | Brest   | true  |\n\
    ///      +---+---------+-------+"
    /// );
    /// ```
    pub fn positioned<F>(f: F) -> FormatContentPositioned<F>
    where
        F: FnMut(&str, Position) -> String,
    {
        FormatContentPositioned::new(f)
    }

    /// This function creates [`FormatConfig`] function to modify a table config.
    ///
    /// # Example
    ///
    /// ```
    /// use tabled::{
    ///     Table,
    ///     settings::{Format, object::Rows, Modify},
    ///     grid::config::ColoredConfig,
    /// };
    ///
    /// let data = vec![
    ///     (0, "Grodno", true),
    ///     (1, "Minsk", true),
    ///     (2, "Hamburg", false),
    ///     (3, "Brest", true),
    /// ];
    ///
    /// let table = Table::new(&data)
    ///                .with(Format::config(|cfg: &mut ColoredConfig| cfg.set_justification((0,1).into(), '.')))
    ///                .to_string();
    ///
    /// assert_eq!(
    ///     table,
    ///     "+-----+---------+-------+\n\
    ///      | i32 | &str... | bool  |\n\
    ///      +-----+---------+-------+\n\
    ///      | 0   | Grodno  | true  |\n\
    ///      +-----+---------+-------+\n\
    ///      | 1   | Minsk   | true  |\n\
    ///      +-----+---------+-------+\n\
    ///      | 2   | Hamburg | false |\n\
    ///      +-----+---------+-------+\n\
    ///      | 3   | Brest   | true  |\n\
    ///      +-----+---------+-------+"
    /// );
    /// ```
    pub fn config<F>(f: F) -> FormatConfig<F> {
        FormatConfig(f)
    }

    /// This function creates a new [`FormatContent`] instance which
    /// converts a cell content to `Upper Title Case`.
    ///
    /// It's a dynamic counterpart of the `#[tabled(rename_all = "Upper Title Case")]`
    /// attribute, so the result is exactly the same for the same input.
    ///
    /// # Example
    ///
    /// ```
    /// use std::iter::FromIterator;
    ///
    /// use tabled::{
    ///     builder::Builder,
    ///     settings::{object::Rows, Format},
    /// };
    ///
    /// let mut table = Builder::from_iter([
    ///     ["name", "capital_city"],
    ///     ["Afghanistan", "Kabul"],
    /// ])
    /// .build();
    ///
    /// table.modify(Rows::first(), Format::upper_title_case());
    ///
    /// assert_eq!(
    ///     table.to_string(),
    ///     "+-------------+--------------+\n\
    ///      | Name        | Capital City |\n\
    ///      +-------------+--------------+\n\
    ///      | Afghanistan | Kabul        |\n\
    ///      +-------------+--------------+"
    /// );
    /// ```
    pub fn upper_title_case() -> FormatContent<fn(&str) -> String> {
        FormatContent::new(to_upper_title_case)
    }

    /// This function creates a new [`FormatContent`] instance which
    /// converts a cell content to `lower title case`.
    ///
    /// It's a dynamic counterpart of the `#[tabled(rename_all = "lower title case")]`
    /// attribute, so the result is exactly the same for the same input.
    ///
    /// # Example
    ///
    /// ```
    /// use std::iter::FromIterator;
    ///
    /// use tabled::{
    ///     builder::Builder,
    ///     settings::{object::Rows, Format},
    /// };
    ///
    /// let mut table = Builder::from_iter([
    ///     ["name", "capital_city"],
    ///     ["Afghanistan", "Kabul"],
    /// ])
    /// .build();
    ///
    /// table.modify(Rows::first(), Format::lower_title_case());
    ///
    /// assert_eq!(
    ///     table.to_string(),
    ///     "+-------------+--------------+\n\
    ///      | name        | capital city |\n\
    ///      +-------------+--------------+\n\
    ///      | Afghanistan | Kabul        |\n\
    ///      +-------------+--------------+"
    /// );
    /// ```
    pub fn lower_title_case() -> FormatContent<fn(&str) -> String> {
        FormatContent::new(to_lower_title_case)
    }
}

fn to_upper_title_case(text: &str) -> String {
    heck::ToTitleCase::to_title_case(text)
}

fn to_lower_title_case(text: &str) -> String {
    heck::ToSnakeCase::to_snake_case(text).replace('_', " ")
}

#[cfg(test)]
mod tests {
    use super::{to_lower_title_case, to_upper_title_case};

    #[test]
    fn upper_title_case_matches_derive() {
        let cases = [
            ("area_km2", "Area Km2"),
            ("capital_city", "Capital City"),
            ("XMLHttpRequest", "Xml Http Request"),
            ("HTTPResponse", "Http Response"),
            ("foo2bar", "Foo2bar"),
            ("my_field_1", "My Field 1"),
            ("someURL", "Some Url"),
            ("ID", "Id"),
            ("userID", "User Id"),
        ];

        for (input, expected) in cases {
            assert_eq!(to_upper_title_case(input), expected, "input: {input}");
        }
    }

    #[test]
    fn lower_title_case_matches_derive() {
        let cases = [
            ("area_km2", "area km2"),
            ("capital_city", "capital city"),
            ("XMLHttpRequest", "xml http request"),
            ("HTTPResponse", "http response"),
            ("foo2bar", "foo2bar"),
            ("my_field_1", "my field 1"),
            ("someURL", "some url"),
            ("ID", "id"),
            ("userID", "user id"),
        ];

        for (input, expected) in cases {
            assert_eq!(to_lower_title_case(input), expected, "input: {input}");
        }
    }
}

// todo: Add a lambda with all arguments
