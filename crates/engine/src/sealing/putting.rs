//! What the writer does for the seal with each row it puts.

use crate::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;
use seal::table::Table as SealTable;
use std::collections::HashMap;
use store::stored::{Cover, Keep, Sealing as StoredSealing, Stored};

/// What the seal does with the rows of one table when the writer puts them (`Sheet::put`), read from the row type's own
/// `Stored::SEALING`, never by a table's name: nothing, for a table outside the sealed record or one whose rows the seal reads back
/// from the store; or what the writer does with each row it reaches (`Hung`).
#[derive(Debug, Clone)]
pub enum Sealing {
    /// The writer does nothing with the rows for the seal.
    Nothing,
    /// The writer reaches each row by its key and makes its leaf, keeps its cells, or both.
    Reached(Hung),
}

/// What the writer does with each row of a table the seal reaches when it puts it: where the key a commit reaches the row by is
/// among its cells, the sealed table it hangs on, whether the writer makes its leaf there and whether it keeps its cells for the
/// commit's reach (`Sheet::reach_of`).
#[derive(Debug, Clone)]
pub struct Hung {
    /// The place of the key column among the table's columns.
    key_at: usize,
    /// The sealed table the rows hang on.
    pub(super) table: SealTable,
    /// Whether the writer makes each row's leaf.
    cover: Cover,
    /// Whether the cells are kept: the rows the commit's reach is made of (the transaction, its actions, the versions of its nodes).
    kept: Keep,
}

impl Sealing {
    /// What the writer does with the rows of `S` when it puts them: nothing for a table outside the sealed record or one whose
    /// rows the seal neither covers by their cells nor reads back from the writer; otherwise the place of the reach's key among
    /// `S`'s columns, keyed by `S`'s own column enum (`Stored::columns`, the order every row's values are in), the sealed table, and
    /// what the writer does.
    ///
    /// # Errors
    /// `StatementMismatch` when the key column is not among the columns.
    pub(crate) fn of<S: Stored>() -> Result<Self, Refusal> {
        let reach = match S::SEALING {
            StoredSealing::Outside => return Ok(Self::Nothing),
            StoredSealing::Reached(reach) => reach,
        };
        match (reach.cover(), reach.keep()) {
            (Cover::Nothing, Keep::Nothing) => Ok(Self::Nothing),
            (Cover::Leaf, Keep::Nothing | Keep::Cells) | (Cover::Nothing, Keep::Cells) => {
                let places: HashMap<S::Column, usize> = S::columns().into_iter().zip(0..).collect();
                let key_at = *places.get(&reach.key()).ok_or(UnitRefusal::StatementMismatch)?;
                Ok(Self::Reached(Hung { key_at, table: reach.table(), cover: reach.cover(), kept: reach.keep() }))
            }
        }
    }
}

impl Hung {
    /// The place of the key column among the table's columns.
    #[must_use]
    pub const fn key_at(&self) -> usize {
        self.key_at
    }

    /// The sealed table the rows hang on.
    #[must_use]
    pub fn table(&self) -> SealTable {
        self.table.clone()
    }

    /// Whether the writer makes each row's leaf.
    #[must_use]
    pub fn cover(&self) -> Cover {
        self.cover.clone()
    }

    /// Whether the cells are kept for the commit's reach.
    #[must_use]
    pub fn kept(&self) -> Keep {
        self.kept.clone()
    }
}
