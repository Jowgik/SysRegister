//! The origin keys' rows as the record holds them (design.md E1): read whole for one wall, and judged by nothing here.

use crate::key_meta::{KeyMetaColumn, KeyMetaRow};
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use base::mark::Read;
use sea_query::{Expr, ExprTrait, Query};
use std::collections::BTreeMap;
use store::stored::{Cell, Stored};
use store::trigger::key::{EndColumn, KeyColumn};
use store::wall;
use trigger::key::{KeyEndRow, KeyMeta, KeyRow};

/// The origin key rows of a wall, read from its record (design.md E1) once, when its writer loads its memory (`Memory::load`):
/// the public keys its key rows hold and the end rows that name them. Every row is checked against its tag before it is used.
impl Work {
    /// The key rows and the end rows of this transaction's wall.
    ///
    /// # Errors
    /// The database's refusal; `RowTagFailed` when a key row or an end fails its tag.
    pub(crate) async fn origin_rows(&mut self) -> Result<OriginRows, Refusal> {
        let wall = self.wall();
        let keys = Query::select().columns(<KeyRow>::columns()).from(KeyColumn::Table).and_where(wall::holds(wall, KeyColumn::Wall)).to_owned();
        let mut begun: Vec<KeyRow<Read>> = self.select(Prepared::select(&keys)?).await?;
        let keys: Vec<Uuid> = begun.iter().map(|row| row.public().id()).collect();
        let metas = self.key_meta_rows(&keys).await?;
        attach_key_metas(&mut begun, &metas);
        let ends = Query::select().columns(<KeyEndRow>::columns()).from(EndColumn::Table).and_where(wall::holds(wall, EndColumn::Wall)).to_owned();
        let ended: Vec<KeyEndRow<Read>> = self.select(Prepared::select(&ends)?).await?;
        Ok(OriginRows { begun, ended })
    }

    /// The metadata rows of keys `keys` on this work's wall, read with tag verification; the metadata table names its wall column
    /// `wall_id` (`KeyMetaColumn::Wall`) and the query holds to that column itself.
    ///
    /// # Errors
    /// The database's refusal; `RowTagFailed` when a metadata row fails its tag.
    pub(crate) async fn key_meta_rows(&mut self, keys: &[Uuid]) -> Result<Vec<KeyMetaRow<Read>>, Refusal> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let wall = self.wall();
        let select = Query::select()
            .columns(<KeyMetaRow<Read>>::columns())
            .from(KeyMetaColumn::Table)
            .and_where(wall::holds(wall, KeyMetaColumn::Wall))
            .and_where(Expr::col(KeyMetaColumn::Key).is_in(keys.iter().map(|id| Expr::val(Cell::Id(*id).value()))))
            .to_owned();
        self.select(Prepared::select(&select)?).await
    }
}

/// Each key row with the metadata its stored metadata row holds attached in memory: the stored key row keeps its seven columns and
/// old row tag; the tagged metadata table is the one home of a named key's metadata.
pub(crate) fn attach_key_metas(rows: &mut [KeyRow<Read>], metas: &[KeyMetaRow<Read>]) {
    let by_key: BTreeMap<Uuid, &KeyMeta> = metas.iter().map(|row| (row.key(), row.meta())).collect();
    for row in rows {
        if let Some(meta) = by_key.get(&row.public().id()) {
            *row = row.clone().with_meta((*meta).clone());
        }
    }
}

impl Walls {
    /// Each key row with metadata from its stored metadata row attached in memory.
    ///
    /// # Errors
    /// The database's refusal; `RowTagFailed` for a key row or metadata row whose tag fails.
    pub async fn with_key_metas(&self, by: &Writer, rows: &mut [KeyRow<Read>]) -> Result<(), Refusal> {
        if rows.is_empty() {
            return Ok(());
        }
        let mut work = self.begin(by).await?;
        let keys: Vec<Uuid> = rows.iter().map(|row| row.public().id()).collect();
        let metas = work.key_meta_rows(&keys).await?;
        attach_key_metas(rows, &metas);
        Ok(())
    }
}

/// The origin keys' rows of one wall, each checked against its tag (`Work::origin_rows`).
#[derive(Debug)]
pub struct OriginRows {
    /// The keys the wall began.
    pub(crate) begun: Vec<KeyRow<Read>>,
    /// The rows that end one of them.
    pub(crate) ended: Vec<KeyEndRow<Read>>,
}
