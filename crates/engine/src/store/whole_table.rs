//! The select of a wall's every row of one table.

use super::prepared::Prepared;
use super::selected::Selected;
use crate::refusal::Refusal;
use base::id::Uuid;
use sea_query::Query;
use store::stored::Stored;

impl Prepared {
    /// The select of every row of `S` the wall `wall` holds under the table's own wall column `wall_column`: the one select of a
    /// whole table of a wall, for every reader of one (the record's, the seal's, the audit's scan of the tags). The column is of
    /// `S`'s own column type, so no column of another table is named.
    ///
    /// # Errors
    /// As `table_of` and `select`.
    pub(crate) fn of_wall<S: Stored>(wall_column: S::Column, wall: Uuid) -> Result<Selected, Refusal> {
        Self::select(&Query::select().columns(S::columns()).from(Self::table_of::<S>()?).and_where(::store::wall::holds(wall, wall_column)).to_owned())
    }

    /// The select of every row of `S`, a table the seal reaches, that the wall `wall` holds: under the wall column of its reach
    /// (`Reaches::REACH`), through `of_wall`.
    ///
    /// # Errors
    /// As `of_wall`.
    pub(crate) fn reached<S: ::store::stored::Reaches>(wall: Uuid) -> Result<Selected, Refusal> {
        Self::of_wall::<S>(S::REACH.wall(), wall)
    }
}
