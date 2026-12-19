//! What a part of a transaction does.

use crate::refusal::Refusal;

/// What a part of a transaction does (founder-rulings.md#transaction, rule 1).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Effect {
    /// Value moves by a path.
    Value,
    /// A fact is stated or taken back.
    Fact,
    /// A member joins or leaves a node.
    Membership,
}

base::numbered!(Effect, number, Refusal::BodyMalformed, Value = 1, Fact = 2, Membership = 3);
