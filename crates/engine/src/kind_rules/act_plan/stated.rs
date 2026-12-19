//! Says what a unit's or a node's current row of an attribute states.

use crate::kind_rules::act_plan::unopened::Unopened;
use base::fact::FactValue;

/// What a unit's or a node's current row of an attribute states (`Standing::fact`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stated {
    /// Its last row asserts this value.
    Holds(FactValue),
    /// No row of the attribute was ever written for it.
    NeverStated,
    /// Its last row takes the attribute back.
    TakenBack,
    /// Its last row asserts a sensitive value, sealed, and the standing could not open it: the rule that reads it is refused with
    /// the cause named, never judged with the sealed bytes, a guess or nothing (`Unopened`).
    Sealed(Unopened),
}
