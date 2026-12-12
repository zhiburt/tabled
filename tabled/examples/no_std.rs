use tabled::{
    grid::{dimension::ConstDimension, util::string::get_line_width},
    settings::style::Style,
    tables::CompactTable,
};

fn main() {
    const HEADER: [&str; 2] = ["City", "Country"];
    let cities = [["台北市", "Taiwan"], ["Bern", "Switzerland"]];
    let rows = core::iter::once(&HEADER).chain(&cities);

    // Measure a copy of the iterator, including one space of padding on each side.
    let mut widths = [0; HEADER.len()];
    for row in rows.clone() {
        for (col, cell) in row.iter().enumerate() {
            widths[col] = widths[col].max(get_line_width(cell) + 2);
        }
    }

    // Render the original iterator. The dimensions don't set the column count.
    let dimension = ConstDimension::new(widths.into(), 1.into());
    let table = CompactTable::with_dimension(rows, dimension)
        .columns(widths.len())
        .with(Style::modern());

    let mut buf = [0; 1024 * 10];
    let mut w = Writer::new(&mut buf);

    table.fmt(&mut w).unwrap();

    assert_eq!(
        w.as_str(),
        concat!(
            "┌────────┬─────────────┐\n",
            "│ City   │ Country     │\n",
            "│────────┼─────────────│\n",
            "│ 台北市 │ Taiwan      │\n",
            "│────────┼─────────────│\n",
            "│ Bern   │ Switzerland │\n",
            "└────────┴─────────────┘"
        )
    );

    #[cfg(feature = "std")]
    println!("{}", w.as_str());
}

struct Writer<'a> {
    buf: &'a mut [u8],
    cursor: usize,
}

impl<'a> Writer<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, cursor: 0 }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[0..self.cursor]).unwrap()
    }
}

impl core::fmt::Write for Writer<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let cap = self.buf.len();

        for (i, &b) in self.buf[self.cursor..cap]
            .iter_mut()
            .zip(s.as_bytes().iter())
        {
            *i = b;
        }

        self.cursor = usize::min(cap, self.cursor + s.len());

        Ok(())
    }
}
