use papergrid::{
    ansi::ANSIStr,
    colors::NoColors,
    config::{compact::CompactConfig, Borders},
    dimension::Dimension,
    grid::compact::CompactGrid,
    records::IterRecords,
};

struct Dims;

impl Dimension for Dims {
    fn get_width(&self, _: usize) -> usize {
        3
    }

    fn get_height(&self, _: usize) -> usize {
        1
    }
}

fn render(cfg: CompactConfig) -> String {
    let records = IterRecords::new([["a", "b"], ["", "d"]], 2, None);
    let mut output = String::new();
    CompactGrid::new(records, cfg, Dims, NoColors)
        .build(&mut output)
        .unwrap();
    output
}

#[test]
fn horizontal_junctions() {
    let borders = Borders {
        left: Some('│'),
        right: Some('│'),
        vertical: Some('│'),
        horizontal: Some('─'),
        intersection: Some('┼'),
        left_intersection: Some('├'),
        right_intersection: Some('┤'),
        ..Borders::empty()
    };

    let cfg = CompactConfig::new().set_borders(borders);
    assert_eq!(render(cfg), "│ a │ b │\n├───┼───┤\n│   │ d │");
}

#[test]
fn horizontal_junctions_fall_back_independently() {
    let mut borders = Borders {
        left: Some('|'),
        right: Some('!'),
        horizontal: Some('-'),
        ..Borders::empty()
    };

    let cfg = CompactConfig::new();
    assert_eq!(
        render(cfg.set_borders(borders)),
        "| a  b !\n|------!\n|    d !"
    );

    borders.right_intersection = Some('>');
    assert_eq!(
        render(cfg.set_borders(borders)),
        "| a  b !\n|------>\n|    d !"
    );
}

#[test]
fn horizontal_junction_colors() {
    let borders = Borders {
        left: Some('|'),
        right: Some('|'),
        horizontal: Some('-'),
        left_intersection: Some('+'),
        right_intersection: Some('+'),
        ..Borders::empty()
    };
    let colors = Borders {
        left_intersection: Some(ANSIStr::new("\x1b[31m", "\x1b[39m")),
        right_intersection: Some(ANSIStr::new("\x1b[32m", "\x1b[39m")),
        ..Borders::empty()
    };

    let cfg = CompactConfig::new()
        .set_borders(borders)
        .set_borders_color(colors);
    assert_eq!(
        render(cfg),
        "| a  b |\n\x1b[31m+\x1b[39m------\x1b[32m+\x1b[39m\n|    d |"
    );
}

const ASCII: Borders<char> = Borders {
    top: Some('-'),
    top_left: Some('+'),
    top_right: Some('+'),
    top_intersection: Some('+'),
    bottom: Some('-'),
    bottom_left: Some('+'),
    bottom_right: Some('+'),
    bottom_intersection: Some('+'),
    horizontal: Some('-'),
    vertical: Some('|'),
    intersection: Some('+'),
    left: Some('|'),
    left_intersection: Some('+'),
    right: Some('|'),
    right_intersection: Some('+'),
};

#[test]
fn ascii_keeps_vertical_sides() {
    let cfg = CompactConfig::new().set_borders(ASCII);
    assert_eq!(
        render(cfg),
        "+---+---+\n| a | b |\n|---+---|\n|   | d |\n+---+---+"
    );
}

#[test]
fn customized_ascii_uses_junctions() {
    let borders = Borders {
        top_intersection: Some('^'),
        ..ASCII
    };
    let cfg = CompactConfig::new().set_borders(borders);
    assert_eq!(
        render(cfg),
        "+---^---+\n| a | b |\n+---+---+\n|   | d |\n+---+---+"
    );
}

#[test]
fn ascii_uses_junction_colors() {
    let colors = Borders {
        left_intersection: Some(ANSIStr::new("\x1b[34m", "\x1b[39m")),
        ..Borders::empty()
    };
    let cfg = CompactConfig::new()
        .set_borders(ASCII)
        .set_borders_color(colors);
    assert_eq!(
        render(cfg),
        "+---+---+\n| a | b |\n\x1b[34m|\x1b[39m---+---|\n|   | d |\n+---+---+"
    );
}
