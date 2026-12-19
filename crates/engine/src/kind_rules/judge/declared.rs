//! Holds a measure that the kind versions of two units both declare, the one thing a typed value move is made from.

use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use unit::records::Entity;
use unit::shelf::Version;

/// A measure that the kind versions of two units both declare, with those two units: the one thing a typed value move is made from.
/// Its fields are private and `between` is its one door, which takes the entity kind version of each unit and refuses
/// `ValueNotDeclared` (JG1236) when either declares no such measure, so a leg on a kind that holds no value is never made. The type
/// holds that a leg is built from an entity kind version: the version of an agent, a membership, an operation or a transaction is
/// another type and does not compile. That the entity version declares value in this measure is a run-time answer (`declares`),
/// because whether an entity declares value is a value of its body, not a type, and the atom crates stay unchanged. What it does not
/// hold is that each version is the one the wall pins its unit to; `legs` reads that at the act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub(super) measure: Uuid,
    pub(super) from: Uuid,
    pub(super) to: Uuid,
}

impl Declared {
    /// The measure `measure` for a move from `from`, of kind version `from_kind`, to `to`, of `to_kind`.
    ///
    /// # Errors
    /// `ValueNotDeclared` (JG1236) when either kind version declares no such measure.
    pub fn between(measure: Uuid, from: Uuid, from_kind: &Version<Entity>, to: Uuid, to_kind: &Version<Entity>) -> Result<Self, Rule> {
        if from_kind.body().measured(measure) && to_kind.body().measured(measure) { Ok(Self { measure, from, to }) } else { Err(Rule::Unit(unit::refusal::Refusal::ValueNotDeclared)) }
    }
}
