//! The check of one transaction's stored membership changes.

use super::changes::Changes;
use super::membership::Change;
use super::numbered::Numbered;
use crate::refusal::Refusal;
use base::id::Uuid;
use record::line;
use std::collections::BTreeSet;

impl<M> Changes<M> {
    /// Stored changes assembled in any order, held to the rules of new ones.
    ///
    /// # Errors
    /// `ChangeOfAnotherTransaction`; `ChangeLineOutOfOrder` unless the lines are 1 to n once each; the record unit's
    /// `LineOverflow`; `ChangeRepeated`;
    /// `ChangeLeafMismatch` when a stored leaf is not the leaf of its fields.
    pub fn assemble(wall: Uuid, transaction: Uuid, mut rows: Vec<Change<M>>) -> Result<Self, Refusal> {
        rows.sort_by_key(Change::line);
        let mut seen = BTreeSet::new();
        let mut expected = line::FIRST;
        for row in &rows {
            // Every field named, with no rest pattern: a field added to the change does not compile until the leaf it is held
            // to names it, as `cells` does.
            let Change { wall: row_wall, transaction: row_transaction, line, node, ref member, ref step, sequence, place, count_after, leaf, mark: _ } = *row;
            if row_wall != wall || row_transaction != transaction {
                return Err(Refusal::ChangeOfAnotherTransaction);
            }
            if line != expected {
                return Err(Refusal::ChangeLineOutOfOrder);
            }
            expected = line::next(expected)?;
            if !seen.insert((node, member.clone())) {
                return Err(Refusal::ChangeRepeated);
            }
            if Change::<M>::leaf_of(row_wall, row_transaction, line, Numbered::of(member.clone(), node, step.clone(), sequence, place, count_after))? != leaf {
                return Err(Refusal::ChangeLeafMismatch);
            }
        }
        Ok(Self { wall, transaction, items: rows })
    }
}
