//! A table the seal reaches by a key its rows carry.

use super::reached::Reached;
use base::id::Uuid;
use sea_query::{Iden, Index, IndexCreateStatement};
use seal::table::Table as SealTable;
use store::stored::{Reaches, Reads};

/// A table of the wall the seal reaches by a key its rows carry: the table of the seal it belongs to, what a commit reaches its
/// rows by and the columns that say so. The one home of the question "whose row is this", for a row the unit can read and for one
/// it cannot.
pub(crate) trait Hangs: Reads + Reaches {
    /// What a commit reaches its rows by.
    const REACHED: Reached;

    /// The key of `REACHED` the row carries: the row's own accessor of the value it stores in its reach's key column, so no column
    /// is searched.
    fn carried(&self) -> Uuid;

    /// The table of the seal the rows belong to, read from the row type's reach (`Reaches::REACH`).
    fn sealed() -> SealTable {
        Self::REACH.table()
    }

    /// The index the seal reads the rows of the table (`table`) by: its wall and its key (`Reaches::REACH`), so sealing a commit
    /// reads that commit's rows and no other, and its cost does not grow with the wall.
    fn lookup(table: Self::Column) -> IndexCreateStatement {
        let (wall, key) = (Self::REACH.wall(), Self::REACH.key());
        Index::create().name(format!("{}_by_{}", Iden::to_string(&table), Iden::to_string(&key))).table(table).col(wall).col(key).to_owned()
    }
}
