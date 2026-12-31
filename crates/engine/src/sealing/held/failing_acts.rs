//! The acts that have a row failing its tag, over every table the schema makes.

use super::found::{Found, Touched};
use super::tags::Tags;
use crate::declaration::end::Declared;
use crate::declaration::fact::FactDeclarationRow;
use crate::declaration::fact::FactEndRow;
use crate::declaration::measure::MeasureEndRow;
use crate::declaration::measure::MeasureRow;
use crate::recorded::row::CommandColumn;
use crate::recorded::row::CommandRow;
use crate::refusal::Refusal;
use crate::refusal_units::{RefusalSealColumn, RefusalSealRow, RefusalUnitColumn, RefusalUnitRow};
use crate::repeat::RepeatColumn;
use crate::repeat::RepeatRow;
use crate::schema::Step;
use crate::sealing::BlockColumn;
use crate::sealing::BlockRow;
use crate::sealing::Rows;
use crate::store::Work;
use crate::wall_path::PathColumn as WallPathColumn;
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use record::version;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use store::action::Column as ActionColumn;
use store::action::fact::Column as ActionFactColumn;
use store::action::node::Column as ActNodeColumn;
use store::declaration::end::EndColumn;
use store::declaration::fact::FactDeclarationColumn;
use store::declaration::measure::MeasureColumn;
use store::grant::Column as GrantColumn;
use store::node::CurrentColumn as NodeCurrentColumn;
use store::node::change::Column as MembershipColumn;
use store::node::{Column as NodeColumn, FactColumn as NodeFactColumn, VersionColumn as NodeVersionColumn};
use store::record::fact::FactColumn;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use store::transaction::Column as TransactionColumn;
use store::transaction::fact::Column as TransactionFactColumn;
use store::transaction::path::Column as PathColumn;
use store::trigger::Column as TriggerColumn;
use store::trigger::fact::Column as TriggerFactColumn;
use store::trigger::key::{EndColumn as KeyEndColumn, KeyColumn};
use transaction::Header;
use trigger::key::KeyEndRow;
use trigger::key::KeyRow;

// The audit reads and writes no row: every row type of a table is named here by its read mark once (`base::mark::Read`).

impl Rows {
    /// The acts that have a row failing its tag, in every table the schema makes: each step of the schema is named, with no
    /// catch-all arm, so a table added to the schema does not compile until the audit reads its tags. A derived row (a holding,
    /// a node's current row, a path of the wall's root) and a repeat, which changes no unit, belong to no act.
    pub(super) async fn failing_acts(&self, work: &mut Work) -> Result<Found, Refusal> {
        let trigger_act: HashMap<Uuid, Uuid> = self.headers.iter().map(|header| (header.trigger(), header.id())).collect();
        let action_act: HashMap<Uuid, Uuid> = self.actions.iter().flat_map(|(tx, rows)| rows.iter().map(|row| (row.id(), *tx))).collect();
        let node_act: HashMap<Uuid, Uuid> = self
            .node_versions_by_transaction
            .iter()
            .flat_map(|(tx, rows)| rows.iter().filter(|row| row.version() == version::FIRST).map(|row| (row.node(), *tx)))
            .collect();
        // The units a path of the wall's root stands for: the leaves (level 0) stored under each transaction, the units its batch
        // changed. Every transaction of the wall is a key, with no unit when no leaf of its batch reads.
        let mut path_units: HashMap<Uuid, BTreeSet<Uuid>> = self.headers.iter().map(|header| (header.id(), BTreeSet::new())).collect();
        for (tx, nodes) in &self.wall_paths {
            let units: BTreeSet<Uuid> = nodes.iter().map(crate::wall_path::PathRow::<Read>::node).filter(|(level, _place, _hash)| *level == 0).map(|(_level, place, _hash)| Uuid::from_u128(place)).collect();
            let _first = path_units.insert(*tx, units);
        }
        let mut acts = Found { acts: BTreeSet::new(), touched: BTreeMap::new(), tags: Tags::Hold };
        for step in Step::each() {
            match step {
                Step::Units => acts.scan::<Start<Read>>(work, StartColumn::Wall, |row| Some(row.tx())).await?,
                Step::Versions => acts.scan::<VersionRow<Read>>(work, VersionColumn::Wall, |row| Some(row.tx())).await?,
                Step::Facts => acts.scan::<FactRow<Read>>(work, FactColumn::Wall, |row| Some(row.tx())).await?,
                Step::Holdings => acts.scan_touching::<HoldingRow<Read>>(work, HoldingColumn::Wall, |row| Touched::untagged(row.tx(), BTreeSet::from([row.unit()]))).await?,
                Step::Triggers => acts.scan::<trigger::Row<'_, Read>>(work, TriggerColumn::Wall, |row| trigger_act.get(&row.id()).copied()).await?,
                Step::Transactions => acts.scan::<Header<crate::cause::Cause, Read>>(work, TransactionColumn::Wall, |row| Some(row.id())).await?,
                Step::Paths => acts.scan::<transaction::path::Row<'_, Read>>(work, PathColumn::Wall, |row| Some(row.transaction())).await?,
                Step::Blocks => acts.scan::<BlockRow<Read>>(work, BlockColumn::Wall, BlockRow::<Read>::act).await?,
                Step::FactDeclarations => acts.scan::<FactDeclarationRow<Read>>(work, FactDeclarationColumn::Wall, |row| Some(Declared::tx(row))).await?,
                Step::FactDeclarationEnds => acts.scan::<FactEndRow<Read>>(work, EndColumn::Wall, |row| Some(row.tx())).await?,
                Step::Measures => acts.scan::<MeasureRow<Read>>(work, MeasureColumn::Wall, |row| Some(Declared::tx(row))).await?,
                Step::MeasureEnds => acts.scan::<MeasureEndRow<Read>>(work, EndColumn::Wall, |row| Some(row.tx())).await?,
                Step::Nodes => acts.scan::<node::Header<Read>>(work, NodeColumn::Wall, |row| node_act.get(&row.id()).copied()).await?,
                Step::Actions => acts.scan::<action::Row<Read>>(work, ActionColumn::Wall, |row| Some(row.transaction())).await?,
                Step::Memberships => acts.scan::<node::change::Change<Read>>(work, MembershipColumn::Wall, |row| Some(row.transaction())).await?,
                Step::TransactionFacts => acts.scan::<transaction::fact::Row<'_, Read>>(work, TransactionFactColumn::Wall, |row| Some(row.transaction())).await?,
                Step::NodeVersions => acts.scan::<node::VersionRow<Read>>(work, NodeVersionColumn::Wall, |row| Some(row.tx())).await?,
                Step::NodeFacts => acts.scan::<node::FactRow<Read>>(work, NodeFactColumn::Wall, |row| node_act.get(&row.node()).copied()).await?,
                Step::NodeCurrent => acts.scan_touching::<node::Current<Read>>(work, NodeCurrentColumn::Wall, |row| Touched::untagged(row.tx(), BTreeSet::from([row.node()]))).await?,
                Step::TriggerFacts => acts.scan::<trigger::fact::Row<'_, Read>>(work, TriggerFactColumn::Wall, |row| trigger_act.get(&row.trigger()).copied()).await?,
                Step::ActionFacts => acts.scan::<action::fact::Row<'_, Read>>(work, ActionFactColumn::Wall, |row| action_act.get(&row.action()).copied()).await?,
                Step::OriginKeys => acts.scan::<KeyRow<Read>>(work, KeyColumn::Wall, |row| Some(row.tx())).await?,
                Step::OriginKeyEnds => acts.scan::<KeyEndRow<Read>>(work, KeyEndColumn::Wall, |row| Some(row.tx())).await?,
                Step::GrantNodes => acts.scan::<crate::grant::Row<Read>>(work, GrantColumn::Wall, |row| node_act.get(&row.node()).copied()).await?,
                Step::ActNodes => acts.scan::<action::node::Row<crate::cause::Cause, Read>>(work, ActNodeColumn::Wall, |row| Some(row.transaction())).await?,
                Step::WallRootNodes => {
                    acts.scan_touching::<crate::wall_path::PathRow<Read>>(work, WallPathColumn::Wall, |row| {
                        let mut units = match path_units.get(&row.tx()) {
                            // A batch of the wall: the units its leaves that read name.
                            Some(units) => units.clone(),
                            // A path under a transaction the wall holds no header of: it names its batch by that id.
                            None => BTreeSet::from([row.tx()]),
                        };
                        let (level, place, _hash) = row.node();
                        if level == 0 {
                            let _own = units.insert(Uuid::from_u128(place));
                        }
                        // A batch none of whose leaves read names no unit: it is held by its transaction, never a hold of nothing.
                        if units.is_empty() {
                            let _batch = units.insert(row.tx());
                        }
                        Touched::untagged(row.tx(), units)
                    })
                    .await?;
                }
                Step::Commands => acts.scan::<CommandRow<Read>>(work, CommandColumn::Wall, |row| Some(row.tx())).await?,
                Step::RefusalUnits => acts.scan::<RefusalUnitRow<Read>>(work, RefusalUnitColumn::Wall, |row| Some(row.tx())).await?,
                Step::RefusalSeals => acts.scan::<RefusalSealRow<Read>>(work, RefusalSealColumn::Wall, |row| Some(row.tx())).await?,
                Step::Repeats => acts.scan_touching::<RepeatRow<Read>>(work, RepeatColumn::Wall, RepeatRow::<Read>::touches).await?,
                // The attempts table is outside the sealed record and read by no decision: its tags are audited by its own read
                // (`crate::attempts::audit`), never by the writer's (Decided 2026-11-15c).
                Step::Attempts
                // The founded walls table is outside the sealed record too: a row holds two ids and no act is decided from it.
                | Step::FoundedWalls
                // The request log is outside the sealed record too: no act is decided from a line, and a line names no act.
                | Step::RequestLog
                // A step that changes a table's columns, keys or indexes makes no table of its own.
                | Step::MembershipReferences
                | Step::TriggerTimes
                | Step::TriggerKeysShared
                | Step::TriggerAsks
                | Step::ActionTransactions
                | Step::TriggerTransactions
                | Step::FactLookup
                | Step::HoldingLookup
                | Step::RepeatBlocks
                | Step::UnitLookup
                | Step::ActionLookup
                | Step::NodeVersionLookup
                | Step::NodeFactLookup
                | Step::NodeCurrentLookup
                | Step::OriginKeyLookup
                | Step::OriginKeyEndLookup
                | Step::OriginKeyMeta
                // The key metadata table is outside the sealed record: its rows are read and tag-checked by the key reads that decide
                // from them, never by the writer's audit of act rows.
                | Step::OriginKeyMetaTable
                | Step::RowSecurity
                | Step::VerdictColumn => {}
            }
        }
        Ok(acts)
    }
}
