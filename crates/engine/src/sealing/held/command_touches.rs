//! What a command touches that already stands.

use crate::command::{Changed, Command, Keying};
use base::id::Uuid;
use node::member::Member;
use std::collections::BTreeSet;

impl Command {
/// What the command touches that already stands: the units and nodes it changes, the units its paths leave and reach, the nodes
/// it joins members to or takes them from and those members' units, and the origin keys it ends. A unit, a node or a key it
/// begins is new and cannot be held out. The one answer to "what does this command touch", for the writer that refuses a
/// command touching what is held out and for the audit that holds out what a failing act touched.
#[must_use]
pub fn touched(&self) -> BTreeSet<Uuid> {
    let content = self.content();
    let mut touched: BTreeSet<Uuid> = content
        .changes()
        .iter()
        .map(|change| match change.changed() {
            Changed::Unit(id) | Changed::Node(id) => id,
        })
        .collect();
    // Read from the command's own moves, never from the paths numbered from them: a move whose paths the transaction refuses
    // still names the units it leaves and reaches.
    for each in content.moves() {
        let _from = touched.insert(each.from());
        let _to = touched.insert(each.to());
    }
    let links = content.links();
    for (node, member) in links.touched() {
        let _node = touched.insert(node);
        if let Member::Record(unit) = member {
            let _unit = touched.insert(unit);
        }
    }
    for member in links.members() {
        if let Member::Record(unit) = member {
            let _unit = touched.insert(unit);
        }
    }
    for keying in content.keyings() {
        match keying {
            Keying::Begin(_new) | Keying::Named { public: _new, meta: _ } => {}
            Keying::End(key) => {
                let _key = touched.insert(*key);
            }
        }
    }
    touched
}

/// What the command acted by `agent` touches, with the agent itself: the gate reads the agent's memberships to decide what it may
/// do, so an agent held out acts on rows the seal does not vouch for.
#[must_use]
pub fn acting(&self, agent: Uuid) -> BTreeSet<Uuid> {
    let mut touched = self.touched();
    let _agent = touched.insert(agent);
    touched
}
}
