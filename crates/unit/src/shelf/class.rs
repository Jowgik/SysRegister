//! The class of a kind.

use crate::refusal::Refusal;

/// The class of a kind: which body it holds. Numbered once, here.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    /// A unit with facts and a state, and with measures and sides when it declares them.
    Entity,
    /// A node whose members are held in exact counts on both sides.
    Membership,
    /// An operation: a name, typed parameters, the grant it needs and its expansion into atom steps.
    Operation,
    /// A transaction applied whole or refused whole.
    Transaction,
    /// A unit that signs acts: the one kind of every actor, a person, a company's service or an AI agent.
    Agent,
    /// The one generic kind of the trigger atom: it describes the trigger unit itself, its origin, signed or caused, and its facts
    /// (founder, 2026-11-19: "yes. one trigger kind. record it"). Numbers 7 and 8 were the Reacting and Expiring classes and are retired,
    /// never reused.
    Trigger,
}

base::numbered!(Class, number, Refusal::ClassUnknown, Entity = 1, Membership = 2, Operation = 3, Transaction = 4, Agent = 5, Trigger = 6);

impl Class {
    /// The lowest number a class has, read from the numbering above: the floor of a stated class number.
    pub const LOWEST: i64 = Self::Entity.number();
    /// The highest number a class has, read from the numbering above: the ceiling of a stated class number.
    pub const HIGHEST: i64 = Self::Trigger.number();
}
