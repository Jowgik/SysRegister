//! Reads the rows of a wall from the store.

use super::blocks::Blocks;
use super::derived::Derived;
use super::grouped::grouped_of;
use super::hangs::Hangs;
use super::holding_check::HoldingCheck;
use super::lost::{Carried, Lost};
use super::reach::Reach;
use super::reached::Reached;
use super::rows::Rows;
// The row types `each_covered!` names, as the seal's list of them does.
use crate::declaration::fact::FactDeclarationRow;
use crate::declaration::fact::FactEndRow;
use crate::declaration::measure::MeasureEndRow;
use crate::declaration::measure::MeasureRow;
use crate::recorded::row::CommandRow;
use crate::refusal::Refusal;
use crate::repeat::RepeatRow;
use crate::store::{Prepared, Selected, Work};
use crate::wall_path::PathColumn as WallPathColumn;
use crate::wall_path::PathRow;
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use record::version;
use std::collections::{BTreeSet, HashMap};
use store::stored::Cells;
use transaction::Header;
use transaction::path::Row;
use trigger::key::KeyEndRow;
use trigger::key::KeyRow;

impl Rows {
    /// The versions of each transaction in the order its commit sealed them (`VersionRow::in_sealed_order`), never the order
    /// the store gave them.
    /// Every transaction of `txs` seeded, a transaction with no version an empty group.
    fn sealed_versions(txs: &[Uuid], versions: Vec<VersionRow<Read>>) -> HashMap<Uuid, Vec<VersionRow<Read>>> {
        let mut by_transaction = grouped_of(txs.iter().copied(), versions, VersionRow::<Read>::tx);
        for rows in by_transaction.values_mut() {
            VersionRow::<Read>::in_sealed_order(rows);
        }
        by_transaction
    }

    /// The rows of `S` the select reads. A row its unit cannot read is no error of the verification: it is kept in `lost`, by the
    /// key it carries, and named by the commit that key belongs to (design.md E5: a finding, never an error).
    pub(super) async fn fetch<S: Hangs>(work: &mut Work, select: Selected, lost: &mut BTreeSet<Lost>) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let key_column = S::REACH.key();
        let (read, unread) = work.select_carrying::<S>(select, key_column.clone()).await?;
        for row in unread {
            let key = match row.carried(key_column.clone()).and_then(|after| after.id(&key_column)) {
                Ok(key) => Carried::Key(key),
                Err(unreadable) => Carried::Unreadable(Refusal::Unit(unreadable)),
            };
            let _new = lost.insert(Lost { reached: S::REACHED, key, table: S::sealed(), refusal: row.into_refusal() });
        }
        Ok(read)
    }

    /// Every row of the wall, each group seeded with every key its readers ask for: the transactions and the triggers the
    /// headers name, each version's transaction and unit, the actions and the begun nodes the rows hold, and the repeats
    /// `blocks` seal.
    ///
    /// # Errors
    /// The database's refusal. A row its unit cannot read is kept as `lost`, not refused.
    pub(super) async fn read(work: &mut Work, blocks: &Blocks) -> Result<Self, Refusal> {
        let wall = work.wall();
        let mut lost: BTreeSet<Lost> = BTreeSet::new();
        let headers: Vec<Header<crate::cause::Cause, Read>> = Self::fetch(work, Prepared::reached::<Header<crate::cause::Cause, Read>>(wall)?, &mut lost).await?;
        let txs: Vec<Uuid> = headers.iter().map(Header::<crate::cause::Cause, Read>::id).collect();
        let named: Vec<Uuid> = headers.iter().map(Header::<crate::cause::Cause, Read>::trigger).collect();
        let triggers = grouped_of(
            named.iter().copied(),
            Self::fetch::<trigger::Row<Read>>(work, Prepared::reached::<trigger::Row<Read>>(wall)?, &mut lost).await?,
            trigger::Row::<Read>::id,
        );
        let paths = grouped_of(txs.iter().copied(), Self::fetch::<Row<'static, Read>>(work, Prepared::reached::<Row<'static, Read>>(wall)?, &mut lost).await?, |row| row.transaction());
        let transaction_facts = grouped_of(
            txs.iter().copied(),
            Self::fetch::<transaction::fact::Row<Read>>(work, Prepared::reached::<transaction::fact::Row<Read>>(wall)?, &mut lost).await?,
            transaction::fact::Row::<Read>::transaction,
        );
        let versions: Vec<VersionRow<Read>> = Self::fetch(work, Prepared::reached::<VersionRow<Read>>(wall)?, &mut lost).await?;
        let versioned: Vec<(Uuid, Uuid)> = versions.iter().map(|row| (row.tx(), row.unit())).collect();
        let by_unit = versions.iter().map(|row| ((row.unit(), row.version()), row.clone())).collect();
        let mut facts = grouped_of(
            versioned.iter().copied(),
            Self::fetch::<FactRow<Read>>(work, Prepared::reached::<FactRow<Read>>(wall)?, &mut lost).await?,
            |fact| (fact.tx(), fact.unit()),
        );
        for rows in facts.values_mut() {
            FactRow::<Read>::in_sealed_order(rows);
        }
        let holdings = grouped_of(
            versioned.iter().copied(),
            Self::fetch::<HoldingRow<Read>>(work, Prepared::reached::<HoldingRow<Read>>(wall)?, &mut lost).await?,
            |holding| (holding.tx(), holding.unit()),
        );
        let starts: Vec<Start<Read>> = Self::fetch(work, Prepared::reached::<Start<Read>>(wall)?, &mut lost).await?;
        let Derived { holdings: derived, refused: derived_refused } = Self::derive_holdings(&headers, &starts, &versions, &paths, &holdings)?;
        let unders: HashMap<Uuid, record::start::Under> = starts.iter().map(|start| (start.unit(), start.under().clone())).collect();
        let starts = grouped_of(txs.iter().copied(), starts, Start::<Read>::tx);
        let node_headers: Vec<node::Header<Read>> = Self::fetch(work, Prepared::reached::<node::Header<Read>>(wall)?, &mut lost).await?;
        let stored_node_versions: Vec<node::VersionRow<Read>> =
            Self::fetch(work, Prepared::reached::<node::VersionRow<Read>>(wall)?, &mut lost).await?;
        let begun = Reach::begun(&stored_node_versions);
        let nodes = grouped_of(begun.iter().copied(), node_headers, node::Header::<Read>::id);
        let node_versions_by_transaction = grouped_of(txs.iter().copied(), stored_node_versions, node::VersionRow::<Read>::tx);
        let node_facts = grouped_of(
            begun.iter().map(|node| (*node, version::FIRST)),
            Self::fetch::<node::FactRow<Read>>(work, Prepared::reached::<node::FactRow<Read>>(wall)?, &mut lost).await?,
            |row| (row.node(), row.version()),
        );
        let trigger_facts = grouped_of(
            named.iter().copied(),
            Self::fetch::<trigger::fact::Row<Read>>(work, Prepared::reached::<trigger::fact::Row<Read>>(wall)?, &mut lost).await?,
            trigger::fact::Row::<Read>::trigger,
        );
        let stored_action_facts: Vec<action::fact::Row<Read>> = Self::fetch(work, Prepared::reached::<action::fact::Row<Read>>(wall)?, &mut lost).await?;
        let stored_actions: Vec<action::Row<Read>> = Self::fetch(work, Prepared::reached::<action::Row<Read>>(wall)?, &mut lost).await?;
        let acted: Vec<Uuid> = stored_actions.iter().map(action::Row::<Read>::id).collect();
        let action_facts = grouped_of(acted.iter().copied(), stored_action_facts, action::fact::Row::<Read>::action);
        let actions = grouped_of(txs.iter().copied(), stored_actions, action::Row::<Read>::transaction);
        let memberships = grouped_of(
            txs.iter().copied(),
            Self::fetch::<node::change::Change<Read>>(work, Prepared::reached::<node::change::Change<Read>>(wall)?, &mut lost).await?,
            node::change::Change::<Read>::transaction,
        );
        let repeats = grouped_of(
            blocks.repeats.keys().copied(),
            Self::fetch::<RepeatRow<Read>>(work, Prepared::reached::<RepeatRow<Read>>(wall)?, &mut lost).await?,
            RepeatRow::<Read>::trigger,
        );
        // The wall root's paths are derived rows: one that cannot be read is left out, so the path it stood for is named as a path
        // that differs from the units' hashes (`paths`), and the row itself by its unit's refusal (`orphans`).
        let (stored_paths, unread_paths): (Vec<PathRow<Read>>, _) = work.select_readable(Prepared::of_wall::<PathRow<Read>>(WallPathColumn::Wall, wall)?).await?;
        let wall_paths_unread = unread_paths.into_iter().map(crate::store::Unread::into_refusal).collect();
        let wall_paths = grouped_of(txs.iter().copied(), stored_paths, PathRow::<Read>::tx);
        // The keys the commits reach a covered table's rows by: the keys `Reach` gives, of every transaction.
        let reached = |reach: Reached| -> Vec<Uuid> {
            match reach {
                Reached::Transaction => txs.clone(),
                Reached::Trigger => named.clone(),
                Reached::Action => acted.clone(),
                Reached::Node => begun.clone(),
                Reached::Repeat => Vec::new(),
            }
        };
        let mut covered = HashMap::new();
        macro_rules! load {
            ($row:ty) => {
                let _first = covered.insert(<$row as Hangs>::sealed(), Self::cover::<$row>(work, wall, &mut lost, reached(<$row as Hangs>::REACHED)).await?);
            };
        }
        each_covered!(load);
        Ok(Self {
            headers,
            covered,
            triggers,
            paths,
            transaction_facts,
            by_transaction: Self::sealed_versions(&txs, versions),
            by_unit,
            facts,
            holdings,
            derived,
            derived_refused,
            trigger_facts,
            nodes,
            node_versions_by_transaction,
            node_facts,
            actions,
            action_facts,
            memberships,
            repeats,
            wall_paths,
            wall_paths_unread,
            starts,
            unders,
            holding_check: HoldingCheck::Stored,
            lost,
        })
    }
}
