//! What an act called.

use super::primitive::Operation;
use base::id::Uuid;

/// What an act called: one operation, or a request that is not one. An act whose content names no primitive, or more than
/// one, calls none, is refused, and records that it called none; no operation is invented for it. `C` is the cause a refused
/// call of a kind holds: the engine's, as the act's transaction holds it (`transaction::outcome::Cause`), so the atom names no
/// kind rule's refusal and holds none as a bare number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Called<C> {
    /// The act's content is exactly this operation.
    One(Operation),
    /// The act's content is empty or names more than one primitive.
    NoSingleOne,
    /// The act names an operation kind the wall cannot call as named: the kind rule's refusal, whole, kept with what the act
    /// called so the call's own cause is never dropped, and stored as every cause is, its number beside its pass path.
    Unheld(C),
}

impl<C> Called<C> {
    /// The action a trigger's claim of this call names, whatever its origin (a signer's or the writer's own): the action of the one
    /// operation claimed. The one home of that rule; whether the wall holds the call is the writer's, judged by `holds`.
    ///
    /// # Errors
    /// `ActionNotOperation` for a claim of no single operation; the abstract unit's refusal of the operation's action id.
    pub fn claimed_action(&self) -> Result<Uuid, trigger::refusal::Refusal> {
        match self {
            Self::One(operation) => Ok(operation.action()?),
            Self::NoSingleOne | Self::Unheld(_) => Err(trigger::refusal::Refusal::ActionNotOperation),
        }
    }

    /// A proven trigger held to this call: the action it names must be the action of the one operation called. A call of no single
    /// operation (`NoSingleOne`, `Unheld`) is withheld by the gate whatever its trigger names (`OperationNotOne`), its own cause
    /// kept with it, so its action is not compared: its claim names what the command claims, a kind the wall cannot call as named
    /// included. The one home of that rule, on every path the writer proves a trigger by.
    ///
    /// # Errors
    /// `ActionNotOperation` when the action is not the operation's; the abstract unit's refusal of the operation's action id.
    pub fn holds(&self, proven: trigger::Proven) -> Result<trigger::Proven, trigger::refusal::Refusal> {
        match self {
            Self::One(operation) if proven.action() != operation.action()? => Err(trigger::refusal::Refusal::ActionNotOperation),
            Self::One(_) | Self::NoSingleOne | Self::Unheld(_) => Ok(proven),
        }
    }
}
