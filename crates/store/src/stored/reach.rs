//! How the seal reaches a table's rows.

use crate::stored::cover::Cover;
use crate::stored::keep::Keep;

/// How the seal reaches a table's rows, stated once by the row type (`Reaches::REACH`): the sealed table it hangs on, a
/// `crate::table::Table`, the one home of its number, the wall column and the column of the key a commit reaches the rows by, and
/// what the engine's writer does with a row when it puts it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach<C> {
    table: crate::table::Table,
    wall: C,
    key: C,
    cover: Cover,
    keep: Keep,
}

impl<C: Clone> Reach<C> {
    /// The reach of a table: its sealed table, its wall and key columns, and what the writer does with its rows.
    #[must_use]
    pub const fn of(table: crate::table::Table, wall: C, key: C, cover: Cover, keep: Keep) -> Self {
        Self { table, wall, key, cover, keep }
    }

    /// The sealed table the rows hang on.
    #[must_use]
    pub fn table(&self) -> crate::table::Table {
        self.table.clone()
    }

    /// The wall column.
    #[must_use]
    pub fn wall(&self) -> C {
        self.wall.clone()
    }

    /// The column of the key a commit reaches the rows by.
    #[must_use]
    pub fn key(&self) -> C {
        self.key.clone()
    }

    /// Whether the writer makes each row's leaf.
    #[must_use]
    pub fn cover(&self) -> Cover {
        self.cover.clone()
    }

    /// Whether the writer keeps each row's cells.
    #[must_use]
    pub fn keep(&self) -> Keep {
        self.keep.clone()
    }
}
