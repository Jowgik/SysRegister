//! The walls this record founded, as its own table lists them.

use crate::founded::{FoundedColumn, FoundedRow};
use crate::refusal::Refusal;
use crate::sheet::Sheet;
use crate::store::{Walled, database_time, wall_ids};
use crate::walls::door::Walls;
use base::id::Uuid;
use std::collections::BTreeSet;
use store::stored::Sink;

impl Walls {
    /// Every wall this record founded, by its own table, whatever the key service lists: the one read with no wall set, of ids alone.
    ///
    /// # Errors
    /// As `wall_ids`.
    pub(super) async fn founded_here(&self) -> Result<BTreeSet<Uuid>, Refusal> {
        wall_ids(&self.pool, FoundedColumn::Table, FoundedColumn::Wall).await
    }

    /// Write the row of `wall`, whose founding act the record holds and whose row it does not: a wall founded before the table was made,
    /// or a derived row that is gone (design.md section 11: "a derived row that fails is rebuilt from the sealed transactions").
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service holds no key for the wall; `RowTagFailed` for a founding act whose tag fails; the database
    /// library's refusal, typed.
    pub(super) async fn list_founded(&self, wall: Uuid) -> Result<(), Refusal> {
        let foundings = self.select_open::<action::node::Row<crate::cause::Cause, base::mark::Read>>(wall, Self::founding_acts(wall)?).await?;
        let mut transaction = Walled::append(&self.pool, wall).await?;
        let at = database_time(transaction.connection()).await?;
        let mut sheet = Sheet::begin(wall, &self.keys, at).await?;
        for founding in foundings {
            sheet.put(&FoundedRow::of(wall, founding.transaction()))?;
        }
        sheet.send(transaction).await
    }
}
