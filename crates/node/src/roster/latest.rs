//! The making of a roster from stored rows.

use super::held::Roster;
use super::set_of::set_of;
use super::standing::Standing;
use super::tally::Tally;
use crate::change::{Change, Step};
use crate::member::Member;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeSet;

impl Roster {
    /// The roster the last rows leave: the rows given are the last row of each (node, member) and of each node, in any
    /// order, and when a (node, member) or a node is given more than once, its highest sequence or place stands. Nothing is
    /// read from any earlier row.
    ///
    /// # Errors
    /// `MembershipOfAnotherWall` for a row of another wall; `WalkTooDeep` as `Roster::loops` gives it.
    pub fn from_latest<M>(wall: Uuid, rows: &[Change<M>]) -> Result<Self, Refusal> {
        let mut roster = Self::empty(wall);
        for row in rows {
            if row.wall() != wall {
                return Err(Refusal::MembershipOfAnotherWall);
            }
            let key = (row.node(), row.member());
            let later = match roster.standing.get(&key) {
                Some(held) => held.sequence < row.sequence(),
                None => true,
            };
            if later {
                let _prior = roster.standing.insert(key, Standing { sequence: row.sequence(), step: row.step() });
            }
            let further = match roster.tally.get(&row.node()) {
                Some(held) => held.place < row.place(),
                None => true,
            };
            if further {
                let _prior = roster.tally.insert(row.node(), Tally { place: row.place(), count: row.count_after() });
            }
        }
        let current: Vec<(Uuid, Member)> = roster
            .standing
            .iter()
            .filter_map(|(key, held)| match held.step {
                Step::Join => Some(key.clone()),
                Step::Leave => None,
            })
            .collect();
        for (node, member) in current {
            let _new = set_of(&mut roster.of_node, node).insert(member.clone());
            let _new = set_of(&mut roster.of_member, member).insert(node);
        }
        // The one detector of a stored nesting loop (`graph::Roster::loops`, which walks from each node): a loop the engine's
        // writes refuse (`admit`) can still be in rows read from outside (an old backup, an older writer's bug). The nodes on it
        // are held out and named, never read, and the rest of the roster stands.
        let mut candidates: BTreeSet<Uuid> = BTreeSet::new();
        for (node, member) in roster.standing.keys() {
            let _node = candidates.insert(*node);
            match member {
                Member::Node(inner) => {
                    let _inner = candidates.insert(*inner);
                }
                Member::Record(_) | Member::Trigger(_) | Member::Action(_) | Member::Transaction(_) => {}
            }
        }
        roster.looped = roster.loops(&candidates)?;
        Ok(roster)
    }
}
