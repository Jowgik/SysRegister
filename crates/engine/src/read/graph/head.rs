//! One head of a wall for a whole graph read.

use crate::read::table::Read;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use store::stored::Reads;

/// One head of one wall: a database transaction of the wall whose every select reads one snapshot (`Walled::snapshot`), begun once
/// for a graph read and rolled back at its end, so every hop of the tree reads the rows the wall had committed at that one moment.
/// Every row it reads is checked against its tag under the wall's key (design.md E4) and held to the wall's predicate (E6). Made only
/// by `Walls::head`, for the wall of the writer it is asked through.
#[derive(Debug)]
pub struct Head {
    /// The wall read: the writer's own, never an id a caller names.
    pub(super) wall: Uuid,
    pub(super) work: Work,
}

impl Walls {
    /// The head of the wall `by` serves, for one graph read.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the key service holds no key for the wall; the database library's refusal, typed.
    pub async fn head(&self, by: &Writer) -> Result<Head, Refusal> {
        Ok(Head { wall: by.wall(), work: self.begin(by).await? })
    }
}

impl Head {
    /// The rows of `read` at this head, each read back as its unit's type after its tag is checked, held to the head's wall.
    ///
    /// # Errors
    /// The database library's refusal, or the unit's refusal of a row it cannot read; `RowTagFailed` when a row's tag is not its row's.
    pub(super) async fn select<S: Reads>(&mut self, read: &Read<S>) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let selected = Prepared::select(&read.rows())?.of_wall::<S>(self.wall)?;
        self.work.select::<S>(selected).await
    }

    /// The end of the graph read: the transaction is rolled back, as every read's is, since a read writes nothing.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub async fn end(self) -> Result<(), Refusal> {
        self.work.rollback().await
    }
}
