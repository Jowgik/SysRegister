//! Destroys the keys of erased values.

use super::applying::Applying;
use crate::keys::{ErasureAct, SensitiveErasure, ValueId};
use crate::recorded::{Entry, Record};
use crate::refusal::Refusal;
use crate::repeat::{RepeatColumn, RepeatRow};
use crate::sealing::held::Hold;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use sea_query::{Expr, ExprTrait, Query};
use std::collections::{BTreeMap, BTreeSet};
use store::stored::{Cell, Stored};
use store::wall;

impl Applying {
    /// The keys of every committed erasure not yet destroyed, destroyed from the record (`destroyed`), before its act is answered: an
    /// erasure the key service refuses is kept and destroyed again at the next turn of the writer's loop, since its act stands in the
    /// record whatever the service answers (ADR 0012, Atomicity). The key service is asked once which keys stand, and an act none of
    /// whose keys do is done, so the erasures a start reads from the record (`undestroyed`) cost one read when all were destroyed.
    /// The refusal is told to no one: the act is answered applied while its keys still stand.
    pub(super) async fn destroy_committed(&mut self) {
        if self.unerased.is_empty() {
            return;
        }
        let standing = match self.keys.standing(self.wall).await {
            Ok(standing) => standing,
            // Non-fatal: a service that does not say which keys stand destroys none now, so every act is kept for the next turn.
            Err(_refused_to_retry) => return,
        };
        let mut kept = Vec::new();
        for act in std::mem::take(&mut self.unerased) {
            if !act.stands(self.wall, &standing) {
                continue;
            }
            match self.destroyed(&act).await {
                Ok(_count) => {}
                // Non-fatal: the act is kept and its keys are destroyed again at the next turn (ADR 0012, Atomicity).
                Err(_refused_to_retry) => kept.push(act),
            }
        }
        self.unerased = kept;
    }

    /// The erasures of every applied act `record` holds, each to be destroyed again unless its keys are gone (`destroy_committed`): the
    /// record is their one source, so an erasure whose keys stood when the writer stopped, or whose batch committed with its answer
    /// lost, is retried from its act (ADR 0012, Atomicity; design.md section 8). An act the audit holds out orders nothing while held
    /// (design.md section 11), and is read again when the hold changes.
    ///
    /// # Errors
    /// `Fault::CommandMissing` or the refusal of a stored command that does not read, for an act the audit does not hold out.
    pub(super) fn undestroyed(&self, record: &Record) -> Result<Vec<ErasureAct>, Refusal> {
        let hold = Hold::of(&self.held, &self.failing);
        let mut acts = Vec::new();
        for act in record.acts() {
            match act.entry() {
                Entry::Act(header, _kept) => {
                    if !hold.holds(header.id(), &[]) {
                        acts.extend(ErasureAct::recorded(header, &act.sent()?)?);
                    }
                }
                // A repeat is a refusal met again: it erased nothing.
                Entry::Repeat(_row, _cause, _history) => {}
            }
        }
        Ok(acts)
    }

    /// Every key that `erasure` owns: values of its unit or node and each named fact, across transactions, refused acts and command
    /// copies included.
    pub(super) async fn owned_by(&self, erasure: &SensitiveErasure) -> Result<Vec<ValueId>, Refusal> {
        let mut owned: BTreeSet<ValueId> = BTreeSet::new();
        for owner in erasure.owners(self.wall) {
            for value in self.keys.owned(self.wall, owner.holder(), owner.attribute()).await? {
                let _new = owned.insert(value);
            }
        }
        Ok(owned.into_iter().collect())
    }

    /// The keys `values` destroyed in the key service, and how many: counted before the first is destroyed, so a count past range
    /// destroys none. The service's destruction of a key it no longer holds is no change.
    ///
    /// # Errors
    /// `ValueOutOfRange` for a count of values that does not fit; the key service's refusal of a value it cannot destroy.
    pub(super) async fn destroy_values(&self, values: Vec<ValueId>) -> Result<u64, Refusal> {
        let count = u64::try_from(values.len()).map_err(|_beyond| Refusal::ValueOutOfRange)?;
        for value in values {
            self.keys.erase(self.wall, value).await?;
        }
        Ok(count)
    }

    /// The keys an erasure act destroys, read from the record (ADR 0012 step 2): the values of each erasure's facts owned by its unit
    /// or node in acts the wall's sequence holds before it, so a value stated after the act, in its batch or later, keeps its key.
    /// Refused acts have keys of their own and no fact rows; the owner scan finds them too. The same read when the destruction
    /// follows the commit and when it is retried, so a retry destroys the same keys. Every erasure of the act is read before the first
    /// key is destroyed, and a value two of them name is destroyed, and counted, once.
    ///
    /// # Errors
    /// `CommandUnsealed` when the act has no block; the database's refusal; `RowTagFailed`; as `destroy_values`. Returns how many
    /// keys were destroyed.
    pub(super) async fn destroyed(&self, act: &crate::keys::ErasureAct) -> Result<u64, Refusal> {
        let mut work = Work::begin(&self.pool, self.wall, &self.keys).await?;
        // A repeat row has no transaction row and its block names its trigger, so each repeat's stored command transaction is mapped
        // by its trigger before a repeat's keys are filtered by the erasure act's place in the sequence.
        let repeats: Vec<RepeatRow<Read>> = work.select(Prepared::of_wall::<RepeatRow<Read>>(RepeatColumn::Wall, self.wall)?).await?;
        let mut repeat_command: BTreeMap<Uuid, Uuid> = BTreeMap::new();
        for row in &repeats {
            let tx = row.sent()?.transaction().ok_or(Refusal::RowNotFound)?;
            let _tx = repeat_command.insert(row.trigger(), tx);
        }
        let mut before: BTreeSet<ValueId> = BTreeSet::new();
        for erasure in act.erasures() {
            let mut values: BTreeSet<ValueId> = self.owned_by(erasure).await?.into_iter().collect();
            let rows = Self::erased_rows(&mut work, self.wall, erasure).await?;
            for row in &rows {
                let _new = values.insert(ValueId::fact(self.wall, row.tx(), erasure.unit(), row.attribute()));
            }
            let values: Vec<ValueId> = values.into_iter().collect();
            let acts: BTreeSet<Uuid> = values.iter().map(ValueId::tx).chain([act.transaction()]).collect();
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
            let triggers: BTreeSet<Uuid> = repeat_command.iter().filter(|(_trigger, tx)| acts.contains(tx)).map(|(trigger, _tx)| *trigger).collect();
            if !triggers.is_empty() {
                let repeat_seals = Query::select()
                    .columns(crate::sealing::BlockRow::<Read>::columns())
                    .from(crate::sealing::BlockColumn::Table)
                    .and_where(wall::holds(self.wall, crate::sealing::BlockColumn::Wall))
                    .and_where(Expr::col(crate::sealing::BlockColumn::Repeat).is_in(triggers.iter().map(|trigger| Expr::val(Cell::Id(*trigger).value()))))
                    .to_owned();
                let repeat_seals: Vec<crate::sealing::BlockRow<Read>> = work.select(Prepared::select(&repeat_seals)?).await?;
                for block in &repeat_seals {
                    match block.sealed() {
                        crate::sealing::Sealed::Repeat(trigger) => {
                            if let Some(tx) = repeat_command.get(&trigger) {
                                let _placed = places.insert(*tx, block.sequence());
                            }
                        }
                        crate::sealing::Sealed::Act(_tx) => {}
                    }
                }
            }
            let at = *places.get(&act.transaction()).ok_or(crate::recorded::fault::Fault::CommandUnsealed)?;
            before.extend(values.into_iter().filter(|value| places.get(&value.tx()).is_some_and(|place| *place < at)));
        }
        self.destroy_values(before.into_iter().collect()).await
    }
}
