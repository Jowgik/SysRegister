//! A row read back is read by its cells' places, in the order of its row type's columns, and never by a column's name
//! (founder-rulings.md#no-sql-and-strict-code: "matching text is not allowed. we don't do mapper guesser."). No database: the
//! cells are the ones the engine decodes, in the order it selected them.

use base::refusal::Refusal;
use support::failure::Failure;
use support::row::want;
use sea_query::Iden;
use store::stored::{Cell, Cells, Row};

/// Two columns that share one name: only their cases tell them apart, so a reader that found a cell by its column's name
/// would read the first for both.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Twin {
    First,
    Second,
}

impl Iden for Twin {
    fn unquoted(&self) -> &'static str {
        "twin"
    }
}

#[test]
fn correct_a_cell_is_read_by_its_columns_place_and_never_by_its_name() -> Result<(), Failure> {
    let cells = [Cell::Int(1), Cell::Int(2)];
    let row = Row::of(vec![Twin::First, Twin::Second], &cells);
    let first = row.int(&Twin::First)?;
    let second = row.int(&Twin::Second)?;
    if (first, second) == (1, 2) { Ok(()) } else { Err(Failure::unequal("two columns of one name", &(1, 2), &(first, second))) }
}

#[test]
fn correct_a_column_read_out_of_its_place_or_past_the_row_is_refused() -> Result<(), Failure> {
    let cells = [Cell::Int(1), Cell::Int(2)];
    want("the second column read first", Row::of(vec![Twin::First, Twin::Second], &cells).int(&Twin::Second), &Refusal::StoredColumnMissing)?;
    let twice = Row::of(vec![Twin::First, Twin::Second], &cells);
    let _first = twice.int(&Twin::First)?;
    want("the first column read again", twice.int(&Twin::First), &Refusal::StoredColumnMissing)?;
    let one = [Cell::Int(1)];
    let short = Row::of(vec![Twin::First, Twin::Second], &one);
    let _only = short.int(&Twin::First)?;
    want("a column the select did not carry", short.int(&Twin::Second), &Refusal::StoredColumnMissing)
}
