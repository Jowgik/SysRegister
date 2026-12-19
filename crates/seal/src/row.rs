//! Row (founder-rulings.md#hash-and-seal; founder-rulings.md#no-sql-and-strict-code: "everything must be typed sealed and hased"): the leaf
//! of a stored row that has no leaf of its own. It is the one formula of `base::leaf` over the table's name and then
//! each cell of the row, in the order the row writes them (`Stored::cells`), so a changed, added or removed column of the
//! row is a changed leaf and the row's table has no second list of fields beside the one it stores. The table's name
//! is the first field, so no two tables share a leaf for equal cells.
//!
//! The domain is the tree's leaf domain: the input starts with a text field and a tree leaf starts with a leaf field, so
//! the two cannot be equal. A domain of its own for a row is a change of `base::leaf::Domain`, which this crate does not own.

use crate::refusal::Refusal;
use crate::table::Table;
use base::leaf::{Domain, Field};
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Cell, Stored};

/// The field a cell is in a leaf's input.
fn field(cell: &Cell) -> Field<'_> {
    match cell {
        Cell::Id(id) => Field::Id(*id),
        Cell::Time(time) => Field::Time(*time),
        Cell::Int(number) => Field::Int(*number),
        Cell::Flag(flag) => Field::Flag(*flag),
        Cell::Text(text) => Field::Text(text.into()),
        Cell::Bytes(bytes) => Field::Bytes(bytes.into()),
        Cell::Leaf(leaf) => Field::Leaf(*leaf),
        Cell::Absent(_kind) => Field::Absent,
    }
}

/// A stored row as the seal reads it: every row a unit stores (`Stored`) has its leaf, the one formula over its table's
/// name and its own cells, so the leaf is the row's and no caller hands the cells in apart from the row they came from.
pub trait Row: Stored {
    /// The leaf of this row, written in `table`. Each refusal keeps its own owner: the row's cells refuse as the abstract unit
    /// (`Stored::cells`), the count and the hash as the seal.
    ///
    /// # Errors
    /// The abstract unit's refusal of the row's cells; the seal's `CountBeyondRange` or its refusal from the hash.
    fn leaf_in<E: From<UnitRefusal> + From<Refusal>>(&self, table: Table) -> Result<[u8; 32], E> {
        let cells = self.cells()?;
        let mut fields = Vec::with_capacity(cells.len().checked_add(1).ok_or(Refusal::CountBeyondRange)?);
        fields.push(Field::Text(table.name().into()));
        fields.extend(cells.iter().map(field));
        Ok(Domain::TreeLeaf.leaf(&fields).map_err(Refusal::from)?)
    }
}

impl<S: Stored> Row for S {}
