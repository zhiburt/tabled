#![cfg(all(feature = "std", feature = "assert"))]

use tabled::{
    assert::test_table,
    grid::{
        config::CompactConfig, dimension::CompactGridDimension, dimension::Estimate,
        records::IterRecords,
    },
    settings::Style,
    tables::CompactTable,
};

use crate::util::Matrix;

test_table!(
    compact_new,
    CompactTable::new(Matrix::new(3, 3).to_vec()).to_string(),
    ""
);

test_table!(
    compact_with_dimension,
    {
        let data = Matrix::with_no_frame(3, 3).to_vec();
        let mut dims = CompactGridDimension::default();
        dims.estimate(IterRecords::new(&data, 3, None), &CompactConfig::default());
        CompactTable::with_dimension(data, dims).columns(3).to_string()
    },
    "+-----+-----+-----+"
    "| 0-0 | 0-1 | 0-2 |"
    "|-----+-----+-----|"
    "| 1-0 | 1-1 | 1-2 |"
    "|-----+-----+-----|"
    "| 2-0 | 2-1 | 2-2 |"
    "+-----+-----+-----+"
);

test_table!(
    compact_width,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec().to_vec()).columns(3).width(5).to_string(),
    "+-----+-----+-----+"
    "| 0-0 | 0-1 | 0-2 |"
    "|-----+-----+-----|"
    "| 1-0 | 1-1 | 1-2 |"
    "|-----+-----+-----|"
    "| 2-0 | 2-1 | 2-2 |"
    "+-----+-----+-----+"
);

test_table!(
    compact_width_pad_not_included,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec()).columns(3).width(3).to_string(),
    "+---+---+---+"
    "| 0-0 | 0-1 | 0-2 |"
    "|---+---+---|"
    "| 1-0 | 1-1 | 1-2 |"
    "|---+---+---|"
    "| 2-0 | 2-1 | 2-2 |"
    "+---+---+---+"
);

test_table!(
    compact_width_bigger,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec()).columns(3).width(10).to_string(),
    "+----------+----------+----------+"
    "| 0-0      | 0-1      | 0-2      |"
    "|----------+----------+----------|"
    "| 1-0      | 1-1      | 1-2      |"
    "|----------+----------+----------|"
    "| 2-0      | 2-1      | 2-2      |"
    "+----------+----------+----------+"
);

test_table!(
    compact_columns,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec()).columns(3).to_string(),
    "+--+--+--+"
    "| 0-0 | 0-1 | 0-2 |"
    "|--+--+--|"
    "| 1-0 | 1-1 | 1-2 |"
    "|--+--+--|"
    "| 2-0 | 2-1 | 2-2 |"
    "+--+--+--+"
);

test_table!(
    compact_cols_zero,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec())
        .columns(0)
        .to_string(),
    ""
);

test_table!(
    compact_cols_less,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec())
        .columns(1)
        .to_string(),
    "+--+"
    "| 0-0 |"
    "|--|"
    "| 1-0 |"
    "|--|"
    "| 2-0 |"
    "+--+"
);

test_table!(
    compact_cols_more,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec())
        .columns(5)
        .to_string(),
    "+--+--+--+--+--+"
    "| 0-0 | 0-1 | 0-2 |"
    "|--+--+--+--+--|"
    "| 1-0 | 1-1 | 1-2 |"
    "|--+--+--+--+--|"
    "| 2-0 | 2-1 | 2-2 |"
    "+--+--+--+--+--+"
);

test_table!(
    compact_skip,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec())
        .columns(3)
        .skip(1)
        .to_string(),
    "+--+--+--+"
    "| 1-0 | 1-1 | 1-2 |"
    "|--+--+--|"
    "| 2-0 | 2-1 | 2-2 |"
    "+--+--+--+"
);

test_table!(
    compact_skip_zero,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec())
        .columns(3)
        .skip(0)
        .to_string(),
    "+--+--+--+"
    "| 0-0 | 0-1 | 0-2 |"
    "|--+--+--|"
    "| 1-0 | 1-1 | 1-2 |"
    "|--+--+--|"
    "| 2-0 | 2-1 | 2-2 |"
    "+--+--+--+"
);

test_table!(
    compact_skip_all,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec())
        .columns(3)
        .skip(3)
        .to_string(),
    ""
);

test_table!(
    compact_skip_more_than_rows,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec())
        .columns(3)
        .skip(5)
        .to_string(),
    ""
);

test_table!(
    compact_skip_then_rows_limit,
    CompactTable::new(Matrix::with_no_frame(3, 3).to_vec())
        .columns(3)
        .skip(1)
        .rows(1)
        .to_string(),
    "+--+--+--+"
    "| 1-0 | 1-1 | 1-2 |"
    "+--+--+--+"
);

test_table!(
    compact_ascii_after_modern,
    CompactTable::from([["a", "b"], ["c", "d"]])
        .with(Style::modern())
        .with(Style::ascii())
        .to_string(),
    "+---+---+"
    "| a | b |"
    "|---+---|"
    "| c | d |"
    "+---+---+"
);

test_table!(
    compact_modern_junctions,
    CompactTable::from([["x", "yy"], ["z", ""]])
        .with(Style::modern())
        .to_string(),
    "┌───┬────┐"
    "│ x │ yy │"
    "├───┼────┤"
    "│ z │    │"
    "└───┴────┘"
);
