//! Why the writer's decision on a command stops, shared by every part of the decision (the declarations, the origin keys, the
//! writer's memory and the plan): a rule's refusal, which is recorded, or the engine's own failure, which leaves nothing.

use crate::cause::Cause;
use crate::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use crate::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;
use node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use transaction::refusal::Refusal as TransactionRefusal;
use trigger::refusal::Refusal as TriggerRefusal;

/// Why a plan stops: a rule of a unit refused the command, which is recorded, or the engine itself failed, which leaves
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Halt {
    /// A rule of a unit refused the command; the refusal is written as a transaction.
    Rule(Cause),
    /// The database or the engine failed; the command's database transaction is rolled back.
    Engine(Refusal),
}

impl From<Refusal> for Halt {
    fn from(failure: Refusal) -> Self {
        Self::Engine(failure)
    }
}

impl From<RecordRefusal> for Halt {
    fn from(refusal: RecordRefusal) -> Self {
        Self::Rule(Cause::of_record(refusal))
    }
}

impl From<TransactionRefusal> for Halt {
    fn from(refusal: TransactionRefusal) -> Self {
        Self::Rule(Cause::of_transaction(refusal))
    }
}

impl From<FactRefusal> for Halt {
    fn from(refusal: FactRefusal) -> Self {
        Self::Rule(Cause::of_declaration(refusal))
    }
}

impl From<DeclarationRefusal> for Halt {
    fn from(refusal: DeclarationRefusal) -> Self {
        Self::Rule(Cause::of_declaration(refusal.into()))
    }
}

impl From<TriggerRefusal> for Halt {
    fn from(refusal: TriggerRefusal) -> Self {
        Self::Rule(Cause::Trigger(refusal))
    }
}

impl From<UnitRefusal> for Halt {
    fn from(refusal: UnitRefusal) -> Self {
        Self::Rule(Cause::Unit(refusal))
    }
}

impl From<NodeRefusal> for Halt {
    fn from(refusal: NodeRefusal) -> Self {
        Self::Rule(Cause::of_node(refusal))
    }
}
