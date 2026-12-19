//! Use [`Span`] to extend a cell across columns or rows.
//!
//! # A tour of cell spans
//!
//! Coordinates are zero-based `(row, column)` pairs. For arrays, [`Table::new`](crate::Table::new)
//! generates a header at row `0`, so the first data cell is `(1, 0)`.
//!
//! ```
//! use tabled::{
//!     assert::assert_table,
//!     settings::{themes::BorderCorrection, Alignment, Span, Style},
//!     Table,
//! };
//!
//! let mut table = Table::new([[1, 2, 3], [4, 5, 6], [7, 8, 9]]);
//! assert_table!(table,
//!     "+---+---+---+"
//!     "| 0 | 1 | 2 |"
//!     "+---+---+---+"
//!     "| 1 | 2 | 3 |"
//!     "+---+---+---+"
//!     "| 4 | 5 | 6 |"
//!     "+---+---+---+"
//!     "| 7 | 8 | 9 |"
//!     "+---+---+---+"
//! );
//!
//! // A width of 2 includes the selected cell. The 2 covers the 3 to its right.
//! table.modify((1, 1), Span::column(2));
//! assert_table!(table,
//!     "+---+---+---+"
//!     "| 0 | 1 | 2 |"
//!     "+---+---+---+"
//!     "| 1 | 2     |"
//!     "+---+---+---+"
//!     "| 4 | 5 | 6 |"
//!     "+---+---+---+"
//!     "| 7 | 8 | 9 |"
//!     "+---+---+---+"
//! );
//!
//! // Extend one column to the left. The 6 replaces the 5 in the merged cell.
//! table.modify((2, 2), Span::column(-1));
//! assert_table!(table,
//!     "+---+---+---+"
//!     "| 0 | 1 | 2 |"
//!     "+---+---+---+"
//!     "| 1 | 2     |"
//!     "+---+---+---+"
//!     "| 4 | 6     |"
//!     "+---+---+---+"
//!     "| 7 | 8 | 9 |"
//!     "+---+---+---+"
//! );
//!
//! // A width of 0 spans the whole row, keeping 7 and clearing 8 and 9.
//! table.modify((3, 0), Span::column(0));
//! assert_table!(table,
//!     "+---+---+---+"
//!     "| 0 | 1 | 2 |"
//!     "+---+---+---+"
//!     "| 1 | 2     |"
//!     "+---+---+---+"
//!     "| 4 | 6     |"
//!     "+---+---+---+"
//!     "| 7         |"
//!     "+---+---+---+"
//! );
//!
//! // Reset the width to 1. The dividers return, but the cleared cells stay empty.
//! table.modify((3, 0), Span::column(1));
//! assert_table!(table,
//!     "+---+---+---+"
//!     "| 0 | 1 | 2 |"
//!     "+---+---+---+"
//!     "| 1 | 2     |"
//!     "+---+---+---+"
//!     "| 4 | 6     |"
//!     "+---+---+---+"
//!     "| 7 |   |   |"
//!     "+---+---+---+"
//! );
//!
//! // Span two rows so that 1 covers the 4 below it.
//! table.modify((1, 0), Span::row(2));
//! assert_table!(table,
//!     "+---+---+---+"
//!     "| 0 | 1 | 2 |"
//!     "+---+---+---+"
//!     "| 1 | 2     |"
//!     "+   +---+---+"
//!     "|   | 6     |"
//!     "+---+---+---+"
//!     "| 7 |   |   |"
//!     "+---+---+---+"
//! );
//!
//! // Round the corners, fix the border junctions around spans, and center the text.
//! table.with(Style::modern_rounded())
//!     .with(BorderCorrection::span())
//!     .with(Alignment::center());
//! assert_table!(table,
//!     "╭───┬───┬───╮"
//!     "│ 0 │ 1 │ 2 │"
//!     "├───┼───┴───┤"
//!     "│ 1 │   2   │"
//!     "│   ├───────┤"
//!     "│   │   6   │"
//!     "├───┼───┬───┤"
//!     "│ 7 │   │   │"
//!     "╰───┴───┴───╯"
//! );
//! ```
//!
//! For more boundary values, see the [column span] and [row span] examples.
//!
//! [column span]: https://github.com/zhiburt/tabled/blob/master/tabled/examples/span_column.rs
//! [row span]: https://github.com/zhiburt/tabled/blob/master/tabled/examples/span_row.rs

mod column;
mod row;

pub use column::ColumnSpan;
pub use row::RowSpan;

/// Span represent a horizontal/column span setting for any cell on a [`Table`].
///
/// ```
/// use tabled::{settings::{Span, Modify}, Table};
/// use tabled::assert::assert_table;
///
/// let data = [[1, 2, 3], [4, 5, 6]];
///
/// let mut table = Table::new(data);
/// table.modify((0, 0), Span::row(2));
/// table.modify((0, 1), Span::column(2));
/// table.modify((2, 0), Span::column(1000));
///
/// assert_table!(
///     table,
///     "+---+---+---+"
///     "| 0 | 1     |"
///     "+   +---+---+"
///     "|   | 2 | 3 |"
///     "+---+---+---+"
///     "| 4         |"
///     "+---+---+---+"
/// );
/// ```
///
/// [`Table`]: crate::Table
#[derive(Debug)]
pub struct Span;

impl Span {
    /// New constructs a horizontal/column [`Span`].
    ///
    /// Value can be:
    ///     * == 0 - which means spread the cell on the whole line
    ///     * == 1 - which is a default span so can be used for removal of spans
    ///     * > 1 - which means to spread a cell by given number of columns right
    ///     * < 0 - which means to spread a cell by given number of columns left
    ///
    /// # Example
    ///
    /// ```
    /// use tabled::{settings::{Span, Modify}, Table};
    ///
    /// let data = [[1, 2, 3], [4, 5, 6]];
    ///
    /// let table = Table::new(data)
    ///     .modify((0, 0), Span::column(100))
    ///     .modify((1, 1), Span::column(2))
    ///     .modify((2, 1), Span::column(-1))
    ///     .to_string();
    ///
    /// assert_eq!(
    ///     table,
    ///     concat!(
    ///         "+---++---+\n",
    ///         "| 0      |\n",
    ///         "+---++---+\n",
    ///         "| 1 | 2  |\n",
    ///         "+---++---+\n",
    ///         "| 5  | 6 |\n",
    ///         "+---++---+",
    ///     )
    /// )
    /// ```
    pub fn column(size: isize) -> ColumnSpan {
        ColumnSpan::new(size)
    }

    /// New constructs a vertical/row [`Span`].
    ///
    /// Value can be:
    ///     * == 0 - which means spread the cell on the whole line
    ///     * == 1 - which is a default span so can be used for removal of spans
    ///     * > 1 - which means to spread a cell by given number of rows bottom
    ///     * < 0 - which means to spread a cell by given number of rows top
    ///
    /// # Example
    ///
    /// ```
    /// use tabled::{settings::{Span, Modify}, Table};
    ///
    /// let data = [[1, 2, 3], [4, 5, 6]];
    ///
    /// let table = Table::new(data)
    ///     .modify((0, 0), Span::row(100))
    ///     .modify((1, 1), Span::row(2))
    ///     .modify((2, 2), Span::row(-1))
    ///     .to_string();
    ///
    /// assert_eq!(
    ///     table,
    ///     concat!(
    ///         "+---+---+---+\n",
    ///         "| 0 | 1 | 2 |\n",
    ///         "+   +---+---+\n",
    ///         "+   + 2 + 6 +\n",
    ///         "+---+---+---+",
    ///     )
    /// )
    /// ```
    pub fn row(size: isize) -> RowSpan {
        RowSpan::new(size)
    }
}
