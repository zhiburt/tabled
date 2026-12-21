#![cfg(feature = "std")]

use papergrid::{
    colors::NoColors,
    config::{
        spanned::SpannedConfig, AlignmentHorizontal, AlignmentVertical, Borders, Entity, Indent,
        Sides,
    },
    dimension::{
        iterable::IterGridDimension, peekable::PeekableGridDimension, Dimension, Estimate,
    },
    grid::{peekable::PeekableGrid, writable::WritableGrid},
    records::vec_records::{Text, VecRecords},
};

use testing_table::test_table;

struct Dims {
    width: Vec<usize>,
    height: Vec<usize>,
}

impl Dimension for Dims {
    fn get_width(&self, column: usize) -> usize {
        self.width[column]
    }

    fn get_height(&self, row: usize) -> usize {
        self.height[row]
    }
}

test_table!(
    continues_empty_rows_with_horizontal_lines,
    {
        let mut cfg = SpannedConfig::default();
        cfg.set_borders(Borders {
            top: Some('-'),
            top_left: Some('+'),
            top_right: Some('+'),
            top_intersection: Some('+'),
            bottom: Some('-'),
            bottom_left: Some('+'),
            bottom_right: Some('+'),
            bottom_intersection: Some('+'),
            horizontal: Some('-'),
            left_intersection: Some('+'),
            right_intersection: Some('+'),
            vertical: Some('|'),
            left: Some('|'),
            right: Some('|'),
            intersection: Some('+'),
        });
        cfg.set_alignment_horizontal((1, 0).into(), AlignmentHorizontal::Center);
        cfg.set_alignment_vertical(Entity::Global, AlignmentVertical::Center);
        cfg.set_padding(
            (0, 0).into(),
            Sides::new(
                Indent::spaced(4),
                Indent::spaced(4),
                Indent::spaced(1),
                Indent::spaced(1),
            ),
        );

        let data = [
            ["Papergrid", "is a library", "for print tables", "!"],
            ["", "", "", ""],
            ["", "", "", ""],
            ["", "", "", ""],
            ["?", "?", "?", "?"],
            ["", "", "", ""],
            ["is a library", "is a library", "is a library", "is a library"],
        ];

        let data = data
            .iter()
            .map(|row| row.iter().map(Text::new).collect())
            .collect();

        let records = VecRecords::new(data);

        let dims = Dims {
            width: IterGridDimension::width(&records, &cfg),
            height: vec![3, 0, 0, 0, 1, 0, 1],
        };

        PeekableGrid::new(&records, &cfg, &dims, NoColors).to_string()
    },
    "+-----------------+------------+----------------+------------+"
    "|                 |            |                |            |"
    "|    Papergrid    |is a library|for print tables|!           |"
    "|                 |            |                |            |"
    "+-----------------+------------+----------------+------------+"
    "+-----------------+------------+----------------+------------+"
    "+-----------------+------------+----------------+------------+"
    "+-----------------+------------+----------------+------------+"
    "|?                |?           |?               |?           |"
    "+-----------------+------------+----------------+------------+"
    "+-----------------+------------+----------------+------------+"
    "|is a library     |is a library|is a library    |is a library|"
    "+-----------------+------------+----------------+------------+"
);

test_table!(
    continues_empty_rows_with_horizontal_lines_peekable,
    {
        let mut cfg = SpannedConfig::default();
        cfg.set_borders(Borders {
            top: Some('-'),
            top_left: Some('+'),
            top_right: Some('+'),
            top_intersection: Some('+'),
            bottom: Some('-'),
            bottom_left: Some('+'),
            bottom_right: Some('+'),
            bottom_intersection: Some('+'),
            horizontal: Some('-'),
            left_intersection: Some('+'),
            right_intersection: Some('+'),
            vertical: Some('|'),
            left: Some('|'),
            right: Some('|'),
            intersection: Some('+'),
        });
        cfg.set_alignment_horizontal((1, 0).into(), AlignmentHorizontal::Center);
        cfg.set_alignment_vertical(Entity::Global, AlignmentVertical::Center);
        cfg.set_padding(
            (0, 0).into(),
            Sides::new(
                Indent::spaced(4),
                Indent::spaced(4),
                Indent::spaced(1),
                Indent::spaced(1),
            ),
        );

        let data = [
            ["Papergrid", "is a library", "for print tables", "!"],
            ["", "", "", ""],
            ["", "", "", ""],
            ["", "", "", ""],
            ["?", "?", "?", "?"],
            ["", "", "", ""],
            ["is a library", "is a library", "is a library", "is a library"],
        ];

        let data = data
            .iter()
            .map(|row| row.iter().map(Text::new).collect())
            .collect();

        let records = VecRecords::new(data);

        let dims = Dims {
            width: PeekableGridDimension::width(&records, &cfg),
            height: vec![3, 0, 0, 0, 1, 0, 1],
        };

        PeekableGrid::new(&records, &cfg, &dims, NoColors).to_string()
    },
    "+-----------------+------------+----------------+------------+"
    "|                 |            |                |            |"
    "|    Papergrid    |is a library|for print tables|!           |"
    "|                 |            |                |            |"
    "+-----------------+------------+----------------+------------+"
    "+-----------------+------------+----------------+------------+"
    "+-----------------+------------+----------------+------------+"
    "+-----------------+------------+----------------+------------+"
    "|?                |?           |?               |?           |"
    "+-----------------+------------+----------------+------------+"
    "+-----------------+------------+----------------+------------+"
    "|is a library     |is a library|is a library    |is a library|"
    "+-----------------+------------+----------------+------------+"
);

test_table!(
    continues_empty_rows_with_no_horizontal_lines,
    {
        let mut cfg = SpannedConfig::default();
        cfg.set_borders(Borders {
            top: Some('-'),
            top_left: Some('+'),
            top_right: Some('+'),
            top_intersection: Some('+'),
            bottom: Some('-'),
            bottom_left: Some('+'),
            bottom_right: Some('+'),
            bottom_intersection: Some('+'),
            horizontal: None,
            left_intersection: None,
            right_intersection: None,
            vertical: Some('|'),
            left: Some('|'),
            right: Some('|'),
            intersection: None,
        });
        cfg.set_alignment_horizontal((1, 0).into(), AlignmentHorizontal::Center);
        cfg.set_alignment_vertical(Entity::Global, AlignmentVertical::Center);
        cfg.set_padding(
            (0, 0).into(),
            Sides::new(
                Indent::spaced(4),
                Indent::spaced(4),
                Indent::spaced(1),
                Indent::spaced(1),
            ),
        );

        let data = [
            ["Papergrid", "is a library", "for print tables", "!"],
            ["", "", "", ""],
            ["", "", "", ""],
            ["", "", "", ""],
            ["?", "?", "?", "?"],
            ["", "", "", ""],
            ["is a library", "is a library", "is a library", "is a library"],
        ];

        let data = data
            .iter()
            .map(|row| row.iter().map(Text::new).collect())
            .collect();

        let records = VecRecords::new(data);

        let dims = Dims {
            width: IterGridDimension::width(&records, &cfg),
            height: vec![3, 0, 0, 0, 1, 0, 1],
        };

        PeekableGrid::new(&records, &cfg, &dims, NoColors).to_string()
    },
    "+-----------------+------------+----------------+------------+"
    "|                 |            |                |            |"
    "|    Papergrid    |is a library|for print tables|!           |"
    "|                 |            |                |            |"
    "|?                |?           |?               |?           |"
    "|is a library     |is a library|is a library    |is a library|"
    "+-----------------+------------+----------------+------------+"
);

fn config_without_inner_lines() -> SpannedConfig {
    let mut cfg = SpannedConfig::default();
    cfg.set_borders(Borders {
        top: Some('-'),
        top_left: Some('+'),
        top_right: Some('+'),
        top_intersection: Some('+'),
        bottom: Some('-'),
        bottom_left: Some('+'),
        bottom_right: Some('+'),
        bottom_intersection: Some('+'),
        horizontal: None,
        left_intersection: None,
        right_intersection: None,
        vertical: Some('|'),
        left: Some('|'),
        right: Some('|'),
        intersection: None,
    });

    cfg
}

fn row_span_over_all_columns() -> (
    VecRecords<Text<String>>,
    SpannedConfig,
    PeekableGridDimension,
) {
    let data = [["0-0", "0-1"], ["1-0", "1-1"], ["2-0", "2-1"]]
        .iter()
        .map(|row| row.iter().map(|s| Text::new(s.to_string())).collect())
        .collect();
    let records = VecRecords::new(data);

    let mut cfg = config_without_inner_lines();
    cfg.set_row_span((1, 0).into(), 2);
    cfg.set_row_span((1, 1).into(), 2);

    let mut dims = PeekableGridDimension::default();
    dims.estimate(&records, &cfg);

    (records, cfg, dims)
}

test_table!(
    row_span_over_all_columns_in_last_rows,
    {
        let (records, cfg, dims) = row_span_over_all_columns();
        PeekableGrid::new(&records, &cfg, &dims, NoColors).to_string()
    },
    "+---+---+"
    "|0-0|0-1|"
    "|1-0|1-1|"
    "+---+---+"
);

test_table!(
    row_span_over_all_columns_in_last_rows_writable,
    {
        let (records, cfg, dims) = row_span_over_all_columns();
        let mut buf = String::new();
        WritableGrid::new(&records, &cfg, &dims, NoColors)
            .build(&mut buf)
            .unwrap();
        buf
    },
    "+---+---+"
    "|0-0|0-1|"
    "|1-0|1-1|"
    "+---+---+"
);

test_table!(
    last_row_with_no_height_and_margin,
    {
        let records = VecRecords::new(vec![vec![Text::new("0-0")], vec![Text::new("1-0")]]);

        let mut cfg = config_without_inner_lines();
        cfg.set_margin(Sides::filled(Indent::new(1, '*')));

        let dims = Dims {
            width: vec![3],
            height: vec![1, 0],
        };

        PeekableGrid::new(&records, &cfg, &dims, NoColors).to_string()
    },
    "*******"
    "*+---+*"
    "*|0-0|*"
    "*+---+*"
    "*******"
);
