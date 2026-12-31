//! Every row of a wall the seal covers, held as the store holds them.

use super::covering::Covering;
use super::holding_check::HoldingCheck;
use super::lost::Lost;
use crate::refusal::Refusal;
use crate::repeat::RepeatRow;
use crate::wall_path::PathRow;
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use seal::table::Table as SealTable;
use std::collections::{BTreeMap, BTreeSet};
use transaction::Header;
use transaction::path::Row;

// Every row the verifier reads is a read row (`base::mark::Read`): it compares what the store holds with what the seal holds and
// writes no row, so each row type of a table is named here by its read mark once. The one lent row of this module is the block
// the writer seals (`BlockRow`, lent by `Tip::seal`).

/// Every row of a wall that the seal covers, as the store holds them.
#[derive(Debug)]
pub struct Rows {
    pub(super) headers: Vec<Header<crate::cause::Cause, Read>>,
    pub(super) triggers: BTreeMap<Uuid, Vec<trigger::Row<'static, Read>>>,
    pub(super) paths: BTreeMap<Uuid, Vec<Row<'static, Read>>>,
    pub(super) transaction_facts: BTreeMap<Uuid, Vec<transaction::fact::Row<'static, Read>>>,
    pub(super) by_transaction: BTreeMap<Uuid, Vec<VersionRow<Read>>>,
    pub(super) by_unit: BTreeMap<(Uuid, i64), VersionRow<Read>>,
    pub(super) facts: BTreeMap<(Uuid, Uuid), Vec<FactRow<Read>>>,
    pub(super) holdings: BTreeMap<(Uuid, Uuid), Vec<HoldingRow<Read>>>,
    pub(super) derived: BTreeMap<(Uuid, Uuid), Vec<HoldingRow<Read>>>,
    pub(super) derived_refused: BTreeMap<Uuid, RecordRefusal>,
    pub(super) trigger_facts: BTreeMap<Uuid, Vec<trigger::fact::Row<'static, Read>>>,
    pub(super) nodes: BTreeMap<Uuid, Vec<node::Header<Read>>>,
    pub(super) node_versions_by_transaction: BTreeMap<Uuid, Vec<node::VersionRow<Read>>>,
    pub(super) node_facts: BTreeMap<(Uuid, i64), Vec<node::FactRow<Read>>>,
    pub(super) actions: BTreeMap<Uuid, Vec<action::Row<Read>>>,
    pub(super) action_facts: BTreeMap<Uuid, Vec<action::fact::Row<'static, Read>>>,
    pub(super) memberships: BTreeMap<Uuid, Vec<node::change::Change<Read>>>,
    pub(super) repeats: BTreeMap<Uuid, Vec<RepeatRow<Read>>>,
    pub(super) wall_paths: BTreeMap<Uuid, Vec<PathRow<Read>>>,
    /// The unit's refusal of each path node of the wall's root it could not read (`Finding::WallPathUnreadable`).
    pub(super) wall_paths_unread: Vec<Refusal>,
    pub(super) starts: BTreeMap<Uuid, Vec<Start<Read>>>,
    /// What each unit is realized under, from its start row: the one home the first leaf's kind is checked against.
    pub(super) unders: BTreeMap<Uuid, record::start::Under>,
    /// Whether a stored holding row that is not the one the paths make is named, or left unnamed because the audit that holds units
    /// out makes holdings again from the paths and names none of them (design.md section 11).
    pub(super) holding_check: HoldingCheck,
    /// The rows of the wall their unit refused to read.
    pub(super) lost: BTreeSet<Lost>,
    pub(super) covered: BTreeMap<SealTable, Covering>,
}
