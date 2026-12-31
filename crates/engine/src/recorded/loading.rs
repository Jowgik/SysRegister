//! Reads a wall's record from the store.

use crate::recorded::act::Act;
use crate::recorded::entry::{Entry, Kept};
use crate::recorded::fault::Fault;
use crate::recorded::reading::Reading;
use crate::recorded::row::CommandRow;
use crate::command::{Started, Sent};
use crate::recorded::whole::Record;
use crate::refusal::Refusal;
use crate::refusal_history::RefusalHistory;
use crate::refusal_units::{RefusalSealColumn, RefusalSealRow, RefusalUnitColumn, RefusalUnitRow};
use crate::repeat::RepeatRow;
use crate::sealing::BlockRow;
use crate::sealing::{BlockColumn, Sealed};
use crate::store::{Prepared, Selected, Work};
use crate::wall_path::PathColumn;
use crate::wall_path::PathRow;
use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;
use sea_query::{Order, Query};
use std::collections::BTreeMap;
use std::collections::btree_map;
use store::stored::{Reads, Stored};
use store::wall;
use transaction::Header;
use trigger::key::KeyEndRow;
use trigger::key::KeyRow;

impl Record {
    /// The rows are read without their tags checked: what the tags say of a row is the verifier's (`Walls::verify`), and a row
    /// changed outside the engine must reach the comparison as the finding of its act, not stop it.
    async fn unverified<S: Reads>(work: &mut Work, select: Selected) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let rows = work.select_readable::<S>(select).await?;
        if rows.unread.is_empty() {
            Ok(rows.read)
        } else {
            Err(Refusal::RowsUnreadable(rows.unread.into_iter().map(crate::store::Unread::into_refusal).collect()))
        }
    }

    pub(super) async fn read_in(work: &mut Work, wall: Uuid) -> Result<Self, Refusal> {
        Self::read_with(work, wall, Reading::Whole).await
    }

    /// The acts a writer that starts on a wall decides its trigger kinds from: only those the wall's chain of blocks seals, in the
    /// order of the chain. A command no block seals, or a block with no row behind it (a wall whose tail was cut), is left out and
    /// is the audit's to name, never a refusal to start: the writer reads only what the seal vouches for.
    pub(crate) async fn sealed_in(work: &mut Work, wall: Uuid) -> Result<Self, Refusal> {
        Self::read_with(work, wall, Reading::Sealed).await
    }

    async fn read_with(work: &mut Work, wall: Uuid, reading: Reading) -> Result<Self, Refusal> {
        let blocks_select = Prepared::select(
            &Query::select()
                .columns(BlockRow::<Read>::columns())
                .from(BlockColumn::Table)
                .and_where(wall::holds(wall, BlockColumn::Wall))
                .order_by(BlockColumn::Sequence, Order::Asc)
                .to_owned(),
        )?;
        let blocks: Vec<BlockRow<Read>> = Self::unverified(work, blocks_select).await?;
        let headers: Vec<Header<crate::cause::Cause, Read>> = Self::unverified(work, Prepared::reached::<Header<crate::cause::Cause, Read>>(wall)?).await?;
        let commands: Vec<CommandRow<Read>> = Self::unverified(work, Prepared::reached::<CommandRow<Read>>(wall)?).await?;
        let versions: Vec<VersionRow<Read>> = Self::unverified(work, Prepared::reached::<VersionRow<Read>>(wall)?).await?;
        let paths: Vec<PathRow<Read>> = Self::unverified(work, Prepared::of_wall::<PathRow<Read>>(PathColumn::Wall, wall)?).await?;
        let keys: Vec<KeyRow<Read>> = Self::unverified(work, Prepared::reached::<KeyRow<Read>>(wall)?).await?;
        let ends: Vec<KeyEndRow<Read>> = Self::unverified(work, Prepared::reached::<KeyEndRow<Read>>(wall)?).await?;
        let units: Vec<RefusalUnitRow<Read>> = Self::unverified(work, Prepared::of_wall::<RefusalUnitRow<Read>>(RefusalUnitColumn::Wall, wall)?).await?;
        let seals: Vec<RefusalSealRow<Read>> = Self::unverified(work, Prepared::of_wall::<RefusalSealRow<Read>>(RefusalSealColumn::Wall, wall)?).await?;
        let mut seal_of: BTreeMap<Uuid, RefusalSealRow<Read>> = seals.into_iter().map(|row| (row.tx(), row)).collect();
        let repeats: Vec<RepeatRow<Read>> =Self::unverified(work, Prepared::reached::<RepeatRow<Read>>(wall)?).await?;
        let mut repeats: BTreeMap<Uuid, RepeatRow<Read>> = repeats.into_iter().map(|row| (row.trigger(), row)).collect();
        let mut commands: BTreeMap<Uuid, CommandRow<Read>> = commands.into_iter().map(|row| (row.tx(), row)).collect();
        // The versions and the path nodes of each act, keyed by its transaction once, so each sealed act takes its own by key.
        let mut versions_of: BTreeMap<Uuid, Vec<VersionRow<Read>>> = BTreeMap::new();
        for row in versions {
            match versions_of.entry(row.tx()) {
                btree_map::Entry::Occupied(held) => held.into_mut().push(row),
                btree_map::Entry::Vacant(first) => first.insert(Vec::new()).push(row),
            }
        }
        let mut units_of = RefusalUnitRow::by_refusal(units);
        let mut paths_of:BTreeMap<Uuid, Vec<(i64, u128, [u8; 32])>> = BTreeMap::new();
        for row in &paths {
            match paths_of.entry(row.tx()) {
                btree_map::Entry::Occupied(held) => held.into_mut().push(row.node()),
                btree_map::Entry::Vacant(first) => first.insert(Vec::new()).push(row.node()),
            }
        }
        let headers: BTreeMap<Uuid, Header<crate::cause::Cause, Read>> = headers.into_iter().map(|header| (header.id(), header)).collect();
        let mut repeat_histories: BTreeMap<Uuid, (i64, i64)> = BTreeMap::new();
        let mut acts = Vec::with_capacity(blocks.len());
        for block in blocks {
            let (sequence, head, root) = (block.sequence(), block.head(), block.wall_root());
            match block.sealed() {
                Sealed::Act(tx) => {
                    let Some(header) = headers.get(&tx).cloned() else {
                        match reading {
                            Reading::Whole => return Err(Fault::CommandUnsealed.into()),
                            Reading::Sealed => continue,
                        }
                    };
                    let mut made: Vec<VersionRow<Read>> = versions_of.remove(&tx).into_iter().flatten().collect();
                    VersionRow::<Read>::in_sealed_order(&mut made);
                    let mut path: Vec<(i64, u128, [u8; 32])> = paths_of.remove(&tx).into_iter().flatten().collect();
                    path.sort_unstable();
                    let kept = match commands.remove(&tx) {
                        Some(row) => Kept::Row(row),
                        None => Kept::Missing,
                    };
                    let units = units_of.remove(&tx).into_iter().flatten().collect();
                    acts.push(Act { sequence, head, root, entry: Entry::Act(header, kept), versions: made, units, units_seal: seal_of.remove(&tx), path });
                }
                Sealed::Repeat(trigger) => {
                    let Some(row) = repeats.remove(&trigger) else {
                        match reading {
                            Reading::Whole => return Err(Fault::CommandUnsealed.into()),
                            Reading::Sealed => continue,
                        }
                    };
                    let cause = match (headers.get(&row.first()).map(Header::<crate::cause::Cause, Read>::outcome), &reading) {
                        (Some(transaction::outcome::Outcome::<crate::cause::Cause>::Refused(cause)), Reading::Whole | Reading::Sealed) => cause,
                        (Some(transaction::outcome::Outcome::<crate::cause::Cause>::Applied) | None, Reading::Whole) => return Err(Fault::RepeatWithoutFirst.into()),
                        (Some(transaction::outcome::Outcome::<crate::cause::Cause>::Applied) | None, Reading::Sealed) => continue,
                    };
                    let first = headers.get(&row.first()).map(Header::<crate::cause::Cause, Read>::time).ok_or(Refusal::ActWithoutAction)?;
                    let (was, last) = match repeat_histories.get(&row.first()).copied() {
                        Some((count, last)) => (count, last),
                        None => (1, first),
                    };
                    let count = was.checked_add(1).ok_or(Refusal::AttemptsBeyondCount)?;
                    let last = last.max(row.time());
                    let _was = repeat_histories.insert(row.first(), (count, last));
                    let sent = row.sent()?;
                    let actor = match &sent {
                        Sent::Made(command) => match command.started() {
                            Started::ByKind(initiated) => initiated.agent(),
                            Started::ByOrigin => command.signed()?.claim().agent(),
                        },
                        Sent::Written(unparsed) => unparsed.signed()?.claim().agent(),
                    };
                    let history = RefusalHistory::loaded(actor, row.first(), count, first, last)?;
                    acts.push(Act { sequence, head, root, entry: Entry::Repeat(row, cause, history), versions: Vec::new(), units: Vec::new(), units_seal: None, path: Vec::new() });
                }
            }
        }
        match reading {
            Reading::Whole if !commands.is_empty() || !repeats.is_empty() => return Err(Fault::CommandUnsealed.into()),
            Reading::Whole | Reading::Sealed => {}
        }
        Ok(Self { wall, acts, keys, ends })
    }
}
