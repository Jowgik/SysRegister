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
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Cells;
use transaction::Header;
use transaction::path::Row;
use trigger::key::KeyEndRow;
use trigger::key::KeyRow;

impl Rows {
    /// The versions of each transaction in the order its commit sealed them (`VersionRow::in_sealed_order`), never the order
    /// the store gave them.
    /// Every transaction of `txs` seeded, a transaction with no version an empty group.
    fn sealed_versions(txs: &[Uuid], versions: Vec<VersionRow<Read>>) -> BTreeMap<Uuid, Vec<VersionRow<Read>>> {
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
        let rows = work.select_carrying::<S>(select, key_column.clone()).await?;
        for row in rows.unread {
            let key = match row.carried(key_column.clone()).and_then(|after| after.id(&key_column)) {
                Ok(key) => Carried::Key(key),
                Err(unreadable) => Carried::Unreadable(Refusal::Unit(unreadable)),
            };
            let _new = lost.insert(Lost { reached: S::REACHED, key, table: S::sealed(), refusal: row.into_refusal() });
        }
        Ok(rows.read)
    }

    /// Every row of `S` the wall holds, read as `fetch` reads.
    ///
    /// # Errors
    /// The database's refusal.
    async fn all_of<S: Hangs>(work: &mut Work, lost: &mut BTreeSet<Lost>) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        let select = Prepared::reached::<S>(work.wall())?;
        Self::fetch(work, select, lost).await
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
        let headers = Self::all_of::<Header<crate::cause::Cause, Read>>(work, &mut lost).await?;
        let txs: Vec<Uuid> = headers.iter().map(Header::<crate::cause::Cause, Read>::id).collect();
        let named: Vec<Uuid> = headers.iter().map(Header::<crate::cause::Cause, Read>::trigger).collect();
        let triggers = grouped_of(named.iter().copied(), Self::all_of::<trigger::Row<'_, Read>>(work, &mut lost).await?, trigger::Row::<Read>::id);
        let paths = grouped_of(txs.iter().copied(), Self::all_of::<Row<'static, Read>>(work, &mut lost).await?, Row::<Read>::transaction);
        let transaction_facts = grouped_of(txs.iter().copied(), Self::all_of::<transaction::fact::Row<'_, Read>>(work, &mut lost).await?, transaction::fact::Row::<Read>::transaction);
        let versions = Self::all_of::<VersionRow<Read>>(work, &mut lost).await?;
        let versioned: Vec<(Uuid, Uuid)> = versions.iter().map(|row| (row.tx(), row.unit())).collect();
        let by_unit = versions.iter().map(|row| ((row.unit(), row.version()), row.clone())).collect();
        let mut facts = grouped_of(versioned.iter().copied(), Self::all_of::<FactRow<Read>>(work, &mut lost).await?, |fact| (fact.tx(), fact.unit()));
        for rows in facts.values_mut() {
            FactRow::<Read>::in_sealed_order(rows);
        }
        let holdings = grouped_of(versioned.iter().copied(), Self::all_of::<HoldingRow<Read>>(work, &mut lost).await?, |holding| (holding.tx(), holding.unit()));
        let starts = Self::all_of::<Start<Read>>(work, &mut lost).await?;
        let Derived { holdings: derived, refused: derived_refused } = Self::derive_holdings(&headers, &starts, &versions, &paths, &holdings)?;
        let unders: BTreeMap<Uuid, record::start::Under> = starts.iter().map(|start| (start.unit(), start.under().clone())).collect();
        let starts = grouped_of(txs.iter().copied(), starts, Start::<Read>::tx);
        let node_headers = Self::all_of::<node::Header<Read>>(work, &mut lost).await?;
        let stored_node_versions = Self::all_of::<node::VersionRow<Read>>(work, &mut lost).await?;
        let begun = Reach::begun(&stored_node_versions);
        let nodes = grouped_of(begun.iter().copied(), node_headers, node::Header::<Read>::id);
        let node_versions_by_transaction = grouped_of(txs.iter().copied(), stored_node_versions, node::VersionRow::<Read>::tx);
        let node_facts = grouped_of(begun.iter().map(|node| (*node, version::FIRST)), Self::all_of::<node::FactRow<Read>>(work, &mut lost).await?, |row| (row.node(), row.version()));
        let trigger_facts = grouped_of(named.iter().copied(), Self::all_of::<trigger::fact::Row<'_, Read>>(work, &mut lost).await?, trigger::fact::Row::<Read>::trigger);
        let stored_action_facts = Self::all_of::<action::fact::Row<'_, Read>>(work, &mut lost).await?;
        let stored_actions = Self::all_of::<action::Row<Read>>(work, &mut lost).await?;
        let acted: Vec<Uuid> = stored_actions.iter().map(action::Row::<Read>::id).collect();
        let action_facts = grouped_of(acted.iter().copied(), stored_action_facts, action::fact::Row::<Read>::action);
        let actions = grouped_of(txs.iter().copied(), stored_actions, action::Row::<Read>::transaction);
        let memberships = grouped_of(txs.iter().copied(), Self::all_of::<node::change::Change<Read>>(work, &mut lost).await?, node::change::Change::<Read>::transaction);
        let repeats = grouped_of(blocks.repeats.keys().copied(), Self::all_of::<RepeatRow<Read>>(work, &mut lost).await?, RepeatRow::<Read>::trigger);
        // The wall root's paths are derived rows: one that cannot be read is left out, so the path it stood for is named as a path
        // that differs from the units' hashes (`paths`), and the row itself by its unit's refusal (`orphans`).
        let stored_paths = work.select_readable::<PathRow<Read>>(Prepared::of_wall::<PathRow<Read>>(WallPathColumn::Wall, wall)?).await?;
        let wall_paths_unread = stored_paths.unread.into_iter().map(crate::store::Unread::into_refusal).collect();
        let wall_paths = grouped_of(txs.iter().copied(), stored_paths.read, PathRow::<Read>::tx);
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
        let mut covered = BTreeMap::new();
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
