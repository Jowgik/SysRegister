//! Judges whether an agent acts for a unit.

use super::owners::Owner;
use super::whole::Memory;
use base::id::Uuid;
use node::member::Member;
use node::roster::Joined;
use std::collections::BTreeSet;

impl Memory {
    /// Whether `agent` may lower or restate `unit` (the individual wall, docs/design/individual-wall.md): it owns the unit, or
    /// its owner gave it authority. Authority is a membership the owner holds in its own nodes: the unit is a member of a
    /// pool, the pool is a member of an authority node, the agent is a member of that authority node, and the owner owns the
    /// pool and the authority node, so nobody else can have made them. Read from the roster as it stands before the act, so
    /// a leave of the agent from the authority node takes the authority away at the next act and none before it.
    #[must_use]
    pub fn acts_for(&self, agent: Uuid, unit: Uuid) -> bool {
        let owner = match self.owner(unit) {
            Owner::Agent(owner) => owner,
            Owner::Unheld => return false,
        };
        // A node is a unit of its Membership kind (design.md section 3): it is in a pool as a node member.
        // A member that never joined a node meets none.
        let meets = |member: Member| match self.roster.nodes_of(&member) {
            Joined::Ever(nodes) => nodes.clone(),
            Joined::Never => BTreeSet::new(),
        };
        owner == agent
            || meets(Member::Record(unit))
                .into_iter()
                .chain(meets(Member::Node(unit)))
                .filter(|pool| self.owner(*pool) == Owner::Agent(owner))
                .flat_map(|pool| meets(Member::Node(pool)))
                .filter(|authority| self.owner(*authority) == Owner::Agent(owner))
                .any(|authority| matches!(self.roster.standing(authority, Member::Record(agent)), node::roster::Stood::Last(held) if held.step() == node::change::Step::Join))
    }
}
