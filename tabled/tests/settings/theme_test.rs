#![cfg(feature = "std")]
#![cfg(feature = "assert")]

use tabled::{
    assert::test_table,
    grid::{
        ansi::{ANSIBuf, ANSIStr},
        config::Borders,
    },
    settings::{themes::Theme, Color, Style},
};

use crate::util::Matrix;

test_table!(
    theme_0,
    Matrix::new(3, 3).with(Theme::from_style(Style::modern())),
    "┌───┬──────────┬──────────┬──────────┐"
    "│ N │ column 0 │ column 1 │ column 2 │"
    "├───┼──────────┼──────────┼──────────┤"
    "│ 0 │   0-0    │   0-1    │   0-2    │"
    "├───┼──────────┼──────────┼──────────┤"
    "│ 1 │   1-0    │   1-1    │   1-2    │"
    "├───┼──────────┼──────────┼──────────┤"
    "│ 2 │   2-0    │   2-1    │   2-2    │"
    "└───┴──────────┴──────────┴──────────┘"
);

test_table!(
    theme_1,
    Matrix::new(3, 3).with(Theme::from_style(Style::markdown())),
    "| N | column 0 | column 1 | column 2 |"
    "|---|----------|----------|----------|"
    "| 0 |   0-0    |   0-1    |   0-2    |"
    "| 1 |   1-0    |   1-1    |   1-2    |"
    "| 2 |   2-0    |   2-1    |   2-2    |"
);

#[test]
fn theme_same_colors_set_default_border_color() {
    let color = ANSIStr::new("\u{1b}[31m", "\u{1b}[39m");

    let mut theme = Theme::from_style(Style::modern());
    theme.set_colors(Borders::filled(color).convert_into());

    let table = Matrix::new(1, 1).with(theme);

    assert_eq!(
        table.to_string(),
        "\u{1b}[31m┌───┬──────────┐\u{1b}[39m\n\u{1b}[31m│\u{1b}[39m N \u{1b}[31m│\u{1b}[39m column 0 \u{1b}[31m│\u{1b}[39m\n\u{1b}[31m├───┼──────────┤\u{1b}[39m\n\u{1b}[31m│\u{1b}[39m 0 \u{1b}[31m│\u{1b}[39m   0-0    \u{1b}[31m│\u{1b}[39m\n\u{1b}[31m└───┴──────────┘\u{1b}[39m"
    );

    let cfg = table.get_config();
    assert_eq!(cfg.get_border_color_default(), Some(&ANSIBuf::from(color)));
    assert!(cfg.get_color_borders().is_empty());
}

#[test]
fn theme_different_colors_keep_border_colors() {
    let color = ANSIStr::new("\u{1b}[31m", "\u{1b}[39m");

    let mut theme = Theme::from_style(Style::modern());
    theme.set_colors(Borders::filled(color).convert_into());
    theme.set_colors_vertical(Color::FG_BLUE);

    let table = Matrix::new(1, 1).with(theme);

    let cfg = table.get_config();
    assert_eq!(cfg.get_border_color_default(), None);
    assert_eq!(
        cfg.get_color_borders().vertical,
        Some(ANSIBuf::from(Color::FG_BLUE))
    );
    assert_eq!(cfg.get_color_borders().top, Some(ANSIBuf::from(color)));
}

#[test]
fn theme_from_config_keeps_same_border_colors() {
    let color = ANSIStr::new("\u{1b}[31m", "\u{1b}[39m");

    let mut theme = Theme::from_style(Style::modern());
    theme.set_colors(Borders::filled(color).convert_into());

    let table = Matrix::new(1, 1).with(theme);

    let theme = Theme::from(table.get_config().clone());
    let colors: Borders<ANSIBuf> = theme.get_borders_colors().clone().convert_into();
    assert_eq!(colors, Borders::filled(color).convert_into());
}
