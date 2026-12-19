//! Destroys the keys of erased values.

use super::applying::Applying;
use crate::keys::ValueId;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use sea_query::{Expr, ExprTrait, Query};
use std::collections::{BTreeMap, BTreeSet};
use store::stored::{Cell, Stored};
use store::wall;

impl Applying {
    /// The keys of every committed erasure not yet destroyed, destroyed from the record (`destroyed`), before its act is answered: an
    /// erasure the key service refuses is kept and destroyed again after the next batch, since its act stands in the record whatever the
    /// service answers (ADR 0012, Atomicity).
    pub(super) async fn destroy_committed(&mut self) {
        let mut kept = Vec::new();
        for act in std::mem::take(&mut self.unerased) {
            match self.destroyed(&act).await {
                Ok(_count) => {}
                Err(_refused_to_retry) => kept.push(act),
            }
        }
        self.unerased = kept;
    }

    /// The key of the value of each row of `rows` destroyed in the key service: the one place an erasure's keys are destroyed. The
    /// service's destruction of a key it no longer holds is no change, so a destruction repeated is the same destruction.
    ///
    /// # Errors
    /// The key service's refusal of a value it cannot destroy. Returns how many rows' keys were destroyed.
    pub(super) async fn destroy(&self, erasure: &crate::keys::SensitiveErasure, rows: Vec<FactRow<Read>>) -> Result<u64, Refusal> {
        let mut erased = 0_u64;
        for row in rows {
            self.keys.erase(self.wall, ValueId::fact(self.wall, row.tx(), erasure.unit(), row.attribute())).await?;
            erased = erased.saturating_add(1);
        }
        Ok(erased)
    }

    /// The keys an erasure act destroys, read from the record (ADR 0012 step 2): the values of each erasure's facts stated by the acts
    /// the wall's sequence holds before it, so a value stated after the act, in its batch or later, keeps its key. The act's block and
    /// the blocks of the rows' acts give their places in the sequence. The same read when the destruction follows the commit and when
    /// it is retried, so a retry destroys the same keys.
    ///
    /// # Errors
    /// `CommandUnsealed` when the act has no block; the database's refusal; `RowTagFailed`; the key service's refusal. Returns how
    /// many rows' keys were destroyed.
    pub(super) async fn destroyed(&self, act: &crate::keys::ErasureAct) -> Result<u64, Refusal> {
        let mut work = Work::begin(&self.pool, self.wall, &self.keys).await?;
        let mut erased = 0_u64;
        for erasure in act.erasures() {
            let rows = Self::erased_rows(&mut work, self.wall, erasure).await?;
            let acts: BTreeSet<Uuid> = rows.iter().map(FactRow::tx).chain([act.transaction()]).collect();
            let blocks = Query::select()
                .columns(crate::sealing::BlockRow::<Read>::columns())
                .from(crate::sealing::BlockColumn::Table)
                .and_where(wall::holds(self.wall, crate::sealing::BlockColumn::Wall))
                .and_where(Expr::col(crate::sealing::BlockColumn::Tx).is_in(acts.iter().map(|tx| Expr::val(Cell::Id(*tx).value()))))
                .to_owned();
            let blocks: Vec<crate::sealing::BlockRow<Read>> = work.select(Prepared::select(&blocks)?).await?;
            let mut places: BTreeMap<Uuid, i64> = BTreeMap::new();
            for block in &blocks {
                match block.sealed() {
                    crate::sealing::Sealed::Act(tx) => {
                        let _placed = places.insert(tx, block.sequence());
                    }
                    crate::sealing::Sealed::Repeat(_trigger) => {}
                }
            }
            let at = *places.get(&act.transaction()).ok_or(crate::recorded::fault::Fault::CommandUnsealed)?;
            let before: Vec<FactRow<Read>> = rows.into_iter().filter(|row| places.get(&row.tx()).is_some_and(|place| *place < at)).collect();
            erased = erased.saturating_add(self.destroy(erasure, before).await?);
        }
        Ok(erased)
    }
}
