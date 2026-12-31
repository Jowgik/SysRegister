//! Reads a decoded row column by column.

use crate::stored::cell::Cell;
use crate::stored::cells::Cells;
use crate::stored::kind::Kind;
use crate::stored::row::Row;
use base::id::Uuid;
use base::leaf;
use base::refusal::Refusal;
use base::time;

impl<C: PartialEq> Cells<C> for Row<'_, C> {
    fn id(&self, column: &C) -> Result<Uuid, Refusal> {
        self.next_of(column)?.present()?.id()
    }

    fn time(&self, column: &C) -> Result<i64, Refusal> {
        time::parse(self.next_of(column)?.present()?.int()?)
    }

    fn int(&self, column: &C) -> Result<i64, Refusal> {
        self.next_of(column)?.present()?.int()
    }

    fn flag(&self, column: &C) -> Result<bool, Refusal> {
        self.next_of(column)?.present()?.flag()
    }

    fn text(&self, column: &C) -> Result<&str, Refusal> {
        self.next_of(column)?.present()?.text()
    }

    fn bytes(&self, column: &C) -> Result<&[u8], Refusal> {
        self.next_of(column)?.present()?.bytes()
    }

    fn leaf(&self, column: &C) -> Result<[u8; 32], Refusal> {
        leaf::parse(self.next_of(column)?.present()?.bytes()?)
    }

    fn id_or_absent(&self, column: &C) -> Result<Option<Uuid>, Refusal> {
        self.next_of(column)?.held(&Kind::Bytes)?.map(Cell::id).transpose()
    }

    fn time_or_absent(&self, column: &C) -> Result<Option<i64>, Refusal> {
        self.next_of(column)?.held(&Kind::Int)?.map(|cell| time::parse(cell.int()?)).transpose()
    }

    fn int_or_absent(&self, column: &C) -> Result<Option<i64>, Refusal> {
        self.next_of(column)?.held(&Kind::Int)?.map(Cell::int).transpose()
    }

    fn flag_or_absent(&self, column: &C) -> Result<Option<bool>, Refusal> {
        self.next_of(column)?.held(&Kind::Flag)?.map(Cell::flag).transpose()
    }

    fn text_or_absent(&self, column: &C) -> Result<Option<&str>, Refusal> {
        self.next_of(column)?.held(&Kind::Text)?.map(Cell::text).transpose()
    }

    fn bytes_or_absent(&self, column: &C) -> Result<Option<&[u8]>, Refusal> {
        self.next_of(column)?.held(&Kind::Bytes)?.map(Cell::bytes).transpose()
    }

    fn leaf_or_absent(&self, column: &C) -> Result<Option<[u8; 32]>, Refusal> {
        self.next_of(column)?.held(&Kind::Bytes)?.map(|cell| leaf::parse(cell.bytes()?)).transpose()
    }
}
