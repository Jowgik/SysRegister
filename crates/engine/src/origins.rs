//! The origin keys' rows as the record holds them (design.md E1): read whole for one wall, and judged by nothing here.

use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::mark::Read;
use sea_query::Query;
use store::stored::Stored;
use store::trigger::key::{EndColumn, KeyColumn};
use store::wall;
use trigger::key::{KeyEndRow, KeyRow};

/// The origin key rows of a wall, read from its record (design.md E1) once, when its writer loads its memory (`Memory::load`):
/// the public keys its key rows hold and the end rows that name them. Every row is checked against its tag before it is used.
impl Work {
    /// The key rows and the end rows of this transaction's wall.
    ///
    /// # Errors
    /// The database's refusal; `RowTagFailed` when a key row or an end fails its tag.
    pub(crate) async fn origin_rows(&mut self) -> Result<(Vec<KeyRow<Read>>, Vec<KeyEndRow<Read>>), Refusal> {
        let wall = self.wall();
        let keys = Query::select().columns(<KeyRow>::columns()).from(KeyColumn::Table).and_where(wall::holds(wall, KeyColumn::Wall)).to_owned();
        let rows: Vec<KeyRow<Read>> = self.select(Prepared::select(&keys)?).await?;
        let ended = Query::select().columns(<KeyEndRow>::columns()).from(EndColumn::Table).and_where(wall::holds(wall, EndColumn::Wall)).to_owned();
        let ends: Vec<KeyEndRow<Read>> = self.select(Prepared::select(&ended)?).await?;
        Ok((rows, ends))
    }
}
