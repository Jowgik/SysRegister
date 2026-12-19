//! The structural nodes a command names, each assembled from its stored versions.

use crate::memory::NodesAsked;
use crate::plan::node_held::NodeHeld;
use base::id::Uuid;
use base::mark::Read;
use node::refusal::Refusal as NodeRefusal;
use node::{Last as NodeLast, State as NodeState};
use record::effect::Held;
use record::fact::Stance;
use std::collections::{BTreeMap, BTreeSet};

/// The structural nodes a command names, read once: each by its id, held to its chain or refused with the refusal of the first
/// version that is not, and the ids that are acts' nodes.
#[derive(Debug)]
pub struct NodesHeld {
    held: BTreeMap<Uuid, Result<NodeHeld, NodeRefusal>>,
    acts: BTreeSet<Uuid>,
}

/// A node's stored version with its own fact rows: what its chain is assembled from.
#[derive(Debug)]
pub struct Chained {
    version: node::VersionRow<Read>,
    facts: Vec<node::FactRow<Read>>,
}

impl NodesHeld {
    /// Each node's stored versions assembled in order, each with its own fact rows, after the one before it: a version read
    /// back stands as the node's last only once `State::assemble` has held it to its chain.
    pub(super) fn of(asked: NodesAsked) -> Self {
        let NodesAsked { headers, acts, versions, facts } = asked;
        // Each version with its own fact rows, in node and version order.
        let mut chains: BTreeMap<(Uuid, i64), Chained> =
            versions.into_iter().map(|row| ((row.node(), row.version()), Chained { version: row, facts: Vec::new() })).collect();
        let mut held: BTreeMap<Uuid, Result<NodeHeld, NodeRefusal>> =
            headers.into_iter().map(|header| (header.id(), Ok(NodeHeld { header, last: NodeLast::Never, facts: BTreeMap::new() }))).collect();
        // A fact row of no version read is of no chain: its node is refused with `FactOfAnotherNode`.
        for row in facts {
            match chains.get_mut(&(row.node(), row.version())) {
                Some(chained) => chained.facts.push(row),
                None => {
                    let _broken = held.insert(row.node(), Err(NodeRefusal::FactOfAnotherNode));
                }
            }
        }
        for ((id, _number), Chained { version, facts: own }) in chains {
            let node = match held.get_mut(&id) {
                Some(Ok(node)) => node,
                // A node refused already stays refused: its later versions follow nothing.
                Some(Err(_refused)) => continue,
                // A version of a node whose row memory does not hold: the node is unknown, refused by its case, never assembled.
                None => {
                    let _unknown = held.insert(id, Err(NodeRefusal::NodeUnknown));
                    continue;
                }
            };
            match NodeState::assemble(&node.header, &node.last, version, own) {
                Ok(state) => {
                    // Each statement, in version order, makes its attribute's last statement on its node.
                    for statement in state.facts() {
                        let stated = match statement.stance() {
                            Stance::Assert => Held::Asserted(statement.fact().value().clone()),
                            Stance::Retract => Held::Retracted,
                        };
                        let _prior = node.facts.insert(statement.fact().attribute(), stated);
                    }
                    node.last = NodeLast::Was(state);
                }
                Err(refusal) => {
                    let _broken = held.insert(id, Err(refusal));
                }
            }
        }
        Self { held, acts }
    }

    /// The node `id` as the command finds it.
    ///
    /// # Errors
    /// `NodeUnknown` when the wall holds no node `id`; `ActNodeTakesNoRequest` when it is an act's node; the node unit's
    /// refusal of a stored version that is not held to its chain.
    pub(super) fn of_id(&self, id: Uuid) -> Result<&NodeHeld, NodeRefusal> {
        if self.acts.contains(&id) {
            return Err(NodeRefusal::ActNodeTakesNoRequest);
        }
        match self.held.get(&id) {
            Some(Ok(node)) => Ok(node),
            Some(Err(refusal)) => Err(refusal.clone()),
            None => Err(NodeRefusal::NodeUnknown),
        }
    }
}
