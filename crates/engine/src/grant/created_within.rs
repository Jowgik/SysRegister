//! Whether a grant an act gives is within its giver's rights.

use crate::grant::created::Created;
use crate::grant::opens::Opens;
use crate::grant::reach::Reach;
use crate::grant::read_grant::ReadGrant;
use crate::grant::row::Row;
use action::operation::Operation;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Created {
    /// Whether the giver's rights (`held`, the grant nodes it is a member of, and `reads`, the read grants among them) cover this
    /// grant: an agent may grant only what it holds (ADR 0009: "a grant cannot widen its creator's reach"). The one rule for every way
    /// an act gives a grant: a grant it creates, the grant of a node it joins a member to, and the grants of an agent it begins a key
    /// for. A read grant needs a reach no wider than the giver's own: a grant within no clause opens every attribute the wall declares,
    /// now and later, so only a giver holding such a grant gives one; a grant within clauses opens only attributes the giver's own
    /// read grants open. Every other grant needs one grant the giver holds for the same operation whose scope is no narrower
    /// (`Clauses::no_wider_than`): an act is decided under one grant and held to that grant's scope alone, so a scope that only several
    /// held grants cover together is one no act of the giver is admitted in.
    pub(super) fn within<H>(&self, reads: &[ReadGrant], held: &BTreeMap<Uuid, &Row<H>>) -> bool {
        match self.operation {
            Operation::Read => match self.scope.opens() {
                Opens::Every => reads.iter().any(|own| own.reach == Reach::Wall),
                Opens::Named(attributes) => !reads.is_empty() && attributes.iter().all(|attribute| reads.iter().any(|own| own.attributes.contains(attribute))),
            },
            Operation::Start
            | Operation::State
            | Operation::Retract
            | Operation::Join
            | Operation::Leave
            | Operation::Move
            | Operation::Declare
            | Operation::End
            | Operation::Found
            | Operation::BeginKey
            | Operation::EndKey
            | Operation::Grant
            | Operation::Erase => held.values().any(|own| own.operation == self.operation && self.scope.no_wider_than(&own.scope)),
        }
    }
}
