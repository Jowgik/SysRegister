//! The taking in of written changes.

use super::held::Roster;
use super::set_of::set_of;
use super::standing::Standing;
use super::tally::Tally;
use crate::change::{Change, Changes, Numbered, Step};
use crate::member::Member;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Roster {
    /// Takes in one stored row as it stands, held to nothing: a verifier's walk holds each row to the row before it as stored
    /// (`next`), so one break names one row and not the rows after it. `absorb` is the door that holds a change.
    pub fn stand<M>(&mut self, row: &Change<M>) {
        self.take(row);
    }

    /// Takes in the changes of one act, each held to what the roster holds: the next sequence of its (node, member), the next
    /// place of its node, the count after, and a step that follows the one before it. Whole or not at all.
    ///
    /// # Errors
    /// `MembershipOfAnotherWall`; `MembershipsOutOfStep` for a change that does not follow what the roster holds. On a
    /// refusal the roster is as it was.
    pub fn absorb<M>(&mut self, changes: &Changes<M>) -> Result<(), Refusal> {
        if changes.wall() != self.wall {
            return Err(Refusal::MembershipOfAnotherWall);
        }
        // Every change is held to what the roster holds, with the act's changes before it laid over it, before any is taken:
        // a refusal leaves the roster as it was, and no copy of the roster is made (rust-properties.md, Zero-cost
        // abstractions: the review read a clone of the four maps per act at roster.rs:257).
        let mut standing: BTreeMap<(Uuid, Member), Standing> = BTreeMap::new();
        let mut tally: BTreeMap<Uuid, Tally> = BTreeMap::new();
        for change in changes.as_slice() {
            let key = (change.node(), change.member());
            let held = self.stood(&standing, key.clone());
            let follows = held.follows(change.step());
            let numbered = Numbered::checked(change.member(), change.node(), change.step(), change.sequence(), change.place(), change.count_after(), held)?;
            let (place, count) = self.counted(&tally, change.node()).after(change.step())?;
            if !follows || numbered.place() != place || numbered.count_after() != count {
                return Err(Refusal::MembershipsOutOfStep);
            }
            let _prior = standing.insert(key, Standing { sequence: numbered.sequence(), step: change.step() });
            let _prior = tally.insert(change.node(), Tally { place, count });
        }
        for change in changes.as_slice() {
            self.take(change);
        }
        Ok(())
    }

    /// Takes one change `absorb` has held to the roster: its (node, member) stands at its sequence and step, its node at its
    /// place and count, and the member joins or leaves the node.
    fn take<M>(&mut self, change: &Change<M>) {
        let key = (change.node(), change.member());
        let _prior = self.standing.insert(key, Standing { sequence: change.sequence(), step: change.step() });
        let _prior = self.tally.insert(change.node(), Tally { place: change.place(), count: change.count_after() });
        match change.step() {
            Step::Join => {
                let _new = set_of(&mut self.of_node, change.node()).insert(change.member());
                let _new = set_of(&mut self.of_member, change.member()).insert(change.node());
            }
            Step::Leave => {
                let _gone = set_of(&mut self.of_node, change.node()).remove(&change.member());
                let _gone = set_of(&mut self.of_member, change.member()).remove(&change.node());
            }
        }
    }
}
