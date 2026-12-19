//! A call's change aimed at what it names on the wall.

use crate::command::changing::{Changed, Changing};
use crate::kind_rules::kinds::WallKinds;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Changing {
    /// This change of a call's expansion as what it names is on the wall: a change of a unit argument whose parameter declares a
    /// membership kind (`handed`, each argument with its parameter's kind) names that node, since a node is a unit of the Membership
    /// kind (design.md section 3) and its facts are held in its node rows; a change of a node is itself, and so is a change of a unit
    /// argument whose parameter declares a kind of units.
    ///
    /// # Errors
    /// `OperationArgumentsWrong` for a unit no argument hands (a State or a Retract step names only a unit parameter, so the call gives
    /// no such argument); `UnitOfNoKindInForce` for a parameter whose kind the wall holds no version of, as for a start or a join of the
    /// expansion under such a kind.
    pub(crate) fn aimed(&self, handed: &BTreeMap<Uuid, &str>, kinds: &WallKinds) -> Result<Self, crate::kind_rules::refusal::Rule> {
        let unit = match self.changed {
            Changed::Unit(unit) => unit,
            Changed::Node(_node) => return Ok(self.clone()),
        };
        let kind = handed.get(&unit).ok_or(crate::kind_rules::refusal::Rule::OperationArgumentsWrong)?;
        let held = kinds.in_force(kind).ok_or(crate::kind_rules::refusal::Rule::UnitOfNoKindInForce)?;
        Ok(match crate::timed::Target::of(held) {
            crate::timed::Target::Node => Self { changed: Changed::Node(unit), facts: self.facts.clone() },
            crate::timed::Target::Unit | crate::timed::Target::Unitless => self.clone(),
        })
    }
}
