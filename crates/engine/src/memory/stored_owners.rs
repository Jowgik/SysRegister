//! Reads each unit's owner from the stored rows.

use super::node_rows::NodeRows;
use super::whole::Memory;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use record::start::Start;
use std::collections::{BTreeMap, BTreeSet};

impl Memory {
    /// The owner of each unit and each node the wall holds, by the id of the unit or the node: the agent of the trigger of the
    /// transaction that began it, a unit by its start's transaction and a node by the transaction of its first version
    /// (docs/design/individual-wall.md). Read through the trigger and never stored beside the unit or the node, so it has one source.
    ///
    /// # Errors
    /// `StoredRowUnowned` for a start, or a node's first version, whose transaction the store holds no header of, and for a node
    /// that has fact rows and no version: no unit or node is left without its owner. A start or node a `failing` act began is held
    /// out, so it has no owner to read and is left out here: the audit names it, not this read.
    pub(super) fn owned(by_tx: &BTreeMap<Uuid, Uuid>, starts: &[Start<Read>], nodes: &BTreeMap<Uuid, NodeRows>, failing: &BTreeSet<Uuid>) -> Result<BTreeMap<Uuid, Uuid>, Refusal> {
        let agent_of = |tx: Uuid| by_tx.get(&tx).copied().ok_or(Refusal::StoredRowUnowned);
        let units = starts.iter().filter(|start| !failing.contains(&start.tx())).map(|start| Ok((start.unit(), agent_of(start.tx())?)));
        let nodes = nodes.iter().filter_map(|(node, rows)| match rows.versions.iter().min_by_key(|version| version.version()) {
            Some(first) if failing.contains(&first.tx()) => None,
            Some(first) => Some(agent_of(first.tx()).map(|agent| (*node, agent))),
            None => Some(Err(Refusal::StoredRowUnowned)),
        });
        units.chain(nodes).collect()
    }
}
