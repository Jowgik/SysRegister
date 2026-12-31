//! Reading what the store keeps of the failing acts.

use super::commanded::Commanded;
use super::failing::Failing;
use super::told::Told;
use super::why::Why;
use crate::recorded::row::CommandColumn;
use crate::recorded::row::CommandRow;
use crate::refusal::Refusal;
use crate::sealing::select::among;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Cells as _;
use store::stored::Reads;
use store::trigger::key::EndColumn as KeyEndColumn;
use trigger::key::KeyEndRow;

/// A row its unit cannot read, by the act its key column names.
#[derive(Debug)]
pub struct UnreadOf {
    act: Uuid,
    refused: Refusal,
}

/// The rows of some acts, as they stand (`Told::of`).
#[derive(Debug)]
pub struct OfActs<S> {
    /// The rows their unit read.
    read: Vec<S>,
    /// The rows it refused.
    unread: Vec<UnreadOf>,
}

impl Told {
    /// The rows of `S` whose key column holds one of `acts`, read as they stand, the acts taken as many to a statement as the
    /// protocol's count of values leaves beside the wall's own; and each row its unit cannot read, by the act its key column names,
    /// with the unit's refusal, so what the row would have named is held out by its act and never dropped.
    ///
    /// # Errors
    /// The database's refusal; `StatementTooWide`; the refusal of a key cell that is no id, the key the select chose the row by.
    async fn of<S: Reads>(work: &mut Work, wall: S::Column, key: S::Column, acts: &[Uuid]) -> Result<OfActs<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let at = work.wall();
        let mut found = OfActs { read: Vec::new(), unread: Vec::new() };
        // The wall's own value takes one parameter of the protocol's count; a count with no room left beside it is refused with the
        // store's own code, never widened to one.
        let width = Prepared::PARAMETERS.checked_sub(1).and_then(std::num::NonZeroUsize::new).ok_or(Refusal::StatementTooWide)?;
        for part in acts.chunks(width.get()) {
            let rows = work.select_carrying::<S>(among::<S>(at, wall.clone(), key.clone(), part)?, key.clone()).await?;
            found.read.extend(rows.read);
            for row in rows.unread {
                let act = row.carried(key.clone())?.id(&key)?;
                found.unread.push(UnreadOf { act, refused: row.into_refusal() });
            }
        }
        Ok(found)
    }

    /// What the store keeps of each of `failing`, the acts with why each fails.
    ///
    /// # Errors
    /// The refusals of `Told::of`; `StoredRowUnowned` for a command or end row whose act is not one of `failing`, which the select
    /// chose them by.
    pub(super) async fn read(work: &mut Work, failing: BTreeMap<Uuid, Why>) -> Result<Self, Refusal> {
        let ids: Vec<Uuid> = failing.keys().copied().collect();
        let mut acts: BTreeMap<Uuid, Failing> = failing.into_iter().map(|(tx, why)| (tx, Failing { why, command: Commanded::Unread, ended: BTreeSet::new() })).collect();
        let commands = Self::of::<CommandRow<Read>>(work, CommandColumn::Wall, CommandColumn::Tx, &ids).await?;
        // A command row that does not read is a command that does not read: its act is named with the row's refusal.
        let mut unread: BTreeMap<Uuid, Why> = commands.unread.into_iter().map(|UnreadOf { act, refused }| (act, Why::CommandUnreadable(refused))).collect();
        for row in commands.read {
            // A command whose bytes do not read is named with its refusal; its act's rows still name what they touch.
            match row.command() {
                Ok(command) => acts.get_mut(&row.tx()).ok_or(Refusal::StoredRowUnowned)?.command = Commanded::Read(Box::new(command)),
                Err(refused) => {
                    let _first = unread.insert(row.tx(), Why::CommandUnreadable(refused));
                }
            }
        }
        // A failing act with no command row stored names nothing it touched: it is held out by its own transaction.
        for (tx, act) in &acts {
            if matches!(act.command, Commanded::Unread) {
                let _first = unread.entry(*tx).or_insert(Why::CommandMissing);
            }
        }
        let ends = Self::of::<KeyEndRow<Read>>(work, KeyEndColumn::Wall, KeyEndColumn::Tx, &ids).await?;
        // An end row that does not read leaves the key it ended unknown, and so open: its act is named with the row's refusal.
        for UnreadOf { act, refused } in ends.unread {
            let _first = unread.entry(act).or_insert(Why::KeyEndUnreadable(refused));
        }
        for row in ends.read {
            let _new = acts.get_mut(&row.tx()).ok_or(Refusal::StoredRowUnowned)?.ended.insert(row.key());
        }
        Ok(Self { acts, unread })
    }
}
