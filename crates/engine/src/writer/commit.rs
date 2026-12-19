//! Makes the commit an act is sealed in.

use super::applying::Applying;
use crate::declaration::fact::CheckedFact;
use crate::refusal::Refusal;
use crate::sealing::Commit;
use action::act::Act;
use base::id::Uuid;
use node::change::Change;
use record::state::VersionRow;
use seal::table::Table as SealTable;

impl Applying {
    /// The leaves of the nodes the act begins, in the order of the nodes' ids: a commit's nodes are a set, and the verifier orders
    /// the nodes it reads back the same way.
    fn node_leaves(act: &Act<crate::cause::Cause, CheckedFact>) -> Vec<[u8; 32]> {
        let mut nodes: Vec<(Uuid, [u8; 32])> =
            std::iter::once(act.node()).chain(act.nodes().iter()).map(|node| (node.state().version().node(), node.leaf())).collect();
        nodes.sort_by_key(|(id, _leaf)| *id);
        nodes.into_iter().map(|(_id, leaf)| leaf).collect()
    }

    /// The commit of an act: its trigger, its transaction, the versions it made, its action, its node and its memberships,
    /// each as the leaves its rows wrote.
    pub(super) fn commit_of(act: &Act<crate::cause::Cause, CheckedFact>, versions: &[VersionRow]) -> Result<Commit, Refusal> {
        let transaction = act.transaction();
        Ok(Commit::of(transaction.header().id(), act.trigger().leaf(), transaction.leaf(), versions)?
            .and(SealTable::Actions, vec![act.action().leaf()])?
            .and(SealTable::Memberships, act.changes().as_slice().iter().map(Change::leaf).collect())?
            .and(SealTable::Nodes, Self::node_leaves(act))?)
    }
}
