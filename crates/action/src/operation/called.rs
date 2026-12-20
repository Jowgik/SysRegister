//! What an act called.

use super::primitive::Operation;
use base::id::Uuid;
use base::leaf::Field;
use std::collections::BTreeSet;

/// The tag mixed operations hash under for their action id. A single operation keeps its own `Operation::action` id; two or
/// more hash their sorted numbers under this tag, so the claim names the whole set and the same set gives the same id.
const MANY_TAG: &str = "act.operations";

/// What an act called: one operation, a mixed set of unit primitives, or a request that calls none. An act whose content names
/// no primitive calls none, is refused, and records that it called none; no operation is invented for it. `C` is the cause a
/// refused call of a kind holds: the engine's, as the act's transaction holds it (`transaction::outcome::Cause`), so the atom
/// names no kind rule's refusal and holds none as a bare number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Called<C> {
    /// The act's content is exactly this operation.
    One(Operation),
    /// The act's content calls this mixed set of unit primitives, in ascending operation order.
    Many(BTreeSet<Operation>),
    /// The act's content is empty.
    NoSingleOne,
    /// The act names an operation kind the wall cannot call as named: the kind rule's refusal, whole, kept with what the act
    /// called so the call's own cause is never dropped, and stored as every cause is, its number beside its pass path.
    Unheld(C),
}

/// The action id of a mixed set of operations: the leaf of the tag and the sorted numbers in the action domain, at time 0.
///
/// # Errors
/// A leaf field the id cannot take.
fn many_action(operations: &BTreeSet<Operation>) -> Result<Uuid, base::refusal::Refusal> {
    let mut fields = vec![Field::count(operations.len())?];
    for operation in operations {
        fields.push(Field::Int(operation.number()));
    }
    base::id::derived(MANY_TAG, &fields, 0)
}

impl<C> Called<C> {
    /// Every operation the act calls, in ascending order: the one operation, the mixed set, or none for an act that calls none
    /// or a refused call of a kind.
    #[must_use]
    pub fn operations(&self) -> Vec<Operation> {
        match self {
            Self::One(operation) => vec![operation.clone()],
            Self::Many(operations) => operations.iter().cloned().collect(),
            Self::NoSingleOne | Self::Unheld(_) => Vec::new(),
        }
    }

    /// The action a trigger's claim of this call names, whatever its origin (a signer's or the writer's own): the action of the one
    /// operation claimed, or of the mixed set, hashed from its sorted operation numbers. The one home of that rule; whether the
    /// wall holds the call is the writer's, judged by `holds`.
    ///
    /// # Errors
    /// `ActionNotOperation` for a claim of no operation; the abstract unit's refusal of the operation's action id.
    pub fn claimed_action(&self) -> Result<Uuid, trigger::refusal::Refusal> {
        match self {
            Self::One(operation) => Ok(operation.action()?),
            Self::Many(operations) => Ok(many_action(operations)?),
            Self::NoSingleOne | Self::Unheld(_) => Err(trigger::refusal::Refusal::ActionNotOperation),
        }
    }

    /// A proven trigger held to this call: the action it names must be the action of what the act called. A call of no operation
    /// (`NoSingleOne`, `Unheld`) is withheld by the gate whatever its trigger names (`OperationNotOne`), its own cause kept with
    /// it, so its action is not compared: its claim names what the command claims, a kind the wall cannot call as named included.
    /// The one home of that rule, on every path the writer proves a trigger by.
    ///
    /// # Errors
    /// `ActionNotOperation` when the action is not the call's; the abstract unit's refusal of the operation's action id.
    pub fn holds(&self, proven: trigger::Proven) -> Result<trigger::Proven, trigger::refusal::Refusal> {
        match self {
            Self::One(operation) if proven.action() != operation.action()? => Err(trigger::refusal::Refusal::ActionNotOperation),
            Self::One(_) => Ok(proven),
            Self::Many(operations) if proven.action() != many_action(operations)? => Err(trigger::refusal::Refusal::ActionNotOperation),
            Self::Many(_) | Self::NoSingleOne | Self::Unheld(_) => Ok(proven),
        }
    }
}
