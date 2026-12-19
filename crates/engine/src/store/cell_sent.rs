//! The value the database is sent for a cell.

use crate::bind::{Carrying, Param};
use store::stored::{Cell, Kind};

/// The value the database is sent for a cell, as the kind its column's Postgres type stores: the one home of that kind.
impl From<Cell> for Param {
    fn from(cell: Cell) -> Self {
        match cell {
            Cell::Id(id) => Self::Bytes(id.as_bytes().to_vec()),
            Cell::Time(number) | Cell::Int(number) => Self::Int(number),
            Cell::Flag(flag) => Self::Flag(flag),
            Cell::Text(text) => Self::Text(text),
            Cell::Bytes(bytes) => Self::Bytes(bytes),
            Cell::Leaf(leaf) => Self::Bytes(leaf.to_vec()),
            Cell::Absent(Kind::Id | Kind::Bytes | Kind::Leaf) => Self::Absent(Carrying::Bytes),
            Cell::Absent(Kind::Time | Kind::Int) => Self::Absent(Carrying::Int),
            Cell::Absent(Kind::Flag) => Self::Absent(Carrying::Flag),
            Cell::Absent(Kind::Text) => Self::Absent(Carrying::Text),
        }
    }
}
