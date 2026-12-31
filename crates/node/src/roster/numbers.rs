//! The numbers the next row of a member at a node has.

use super::counted::Counted;
use super::held::Roster;
use super::standing::Standing;
use super::stood::Stood;
use super::tally::Tally;
use crate::change::{Numbered, Step};
use crate::member::Member;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Roster {
    /// Where `member` stands at `node`: its last row, or never joined.
    #[must_use]
    pub fn standing(&self, node: Uuid, member: Member) -> Stood {
        self.stood(&BTreeMap::new(), &(node, member))
    }

    /// Where `node` stands: the tally of its last row, or never joined.
    #[must_use]
    pub fn tally(&self, node: Uuid) -> Counted {
        self.counted(&BTreeMap::new(), node)
    }

    /// The numbers the next row of `step` by `member` at `node` has after what the roster holds: the next sequence of the
    /// (node, member), the next place of the node and its count after. The one statement of the membership runs (`admit` and
    /// `absorb` number and hold a row by it; a verifier reads it to hold each stored row to the row before it).
    ///
    /// # Errors
    /// `CountOverflow` for a sequence, a place or a count past the range of an i64.
    pub fn next(&self, node: Uuid, member: Member, step: Step) -> Result<Numbered, Refusal> {
        let stood = self.standing(node, member.clone());
        let sequence = stood.clone().next()?;
        let (place, count) = self.tally(node).after(&step)?;
        Numbered::checked(member, node, step, sequence, place, count, stood)
    }

    /// Where `key` stands: the act's own rows laid over the roster's (`laid`), then the roster's, else never joined.
    pub(super) fn stood(&self, laid: &BTreeMap<(Uuid, Member), Standing>, key: &(Uuid, Member)) -> Stood {
        match (laid.get(key), self.standing.get(key)) {
            (Some(held), Some(_) | None) | (None, Some(held)) => Stood::Last(held.clone()),
            (None, None) => Stood::Never,
        }
    }

    /// Where `node` stands: the act's own tallies laid over the roster's (`laid`), then the roster's, else never joined.
    pub(super) fn counted(&self, laid: &BTreeMap<Uuid, Tally>, node: Uuid) -> Counted {
        match (laid.get(&node), self.tally.get(&node)) {
            (Some(last), Some(_) | None) | (None, Some(last)) => Counted::Last(last.clone()),
            (None, None) => Counted::Never,
        }
    }
}
