//! An operation named on the wire.

use action::operation::Operation;
use serde::Deserialize;

/// An operation by name, the names of `Operation`'s cases in snake case.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationBody {
    Start,
    State,
    Retract,
    Join,
    Leave,
    Move,
    Declare,
    End,
    Found,
    BeginKey,
    EndKey,
}

impl OperationBody {
    /// The operation the name names: every case of `Operation` is matched, so a case added to it is a build error here.
    pub(super) const fn operation(&self) -> Operation {
        match self {
            Self::Start => Operation::Start,
            Self::State => Operation::State,
            Self::Retract => Operation::Retract,
            Self::Join => Operation::Join,
            Self::Leave => Operation::Leave,
            Self::Move => Operation::Move,
            Self::Declare => Operation::Declare,
            Self::End => Operation::End,
            Self::Found => Operation::Found,
            Self::BeginKey => Operation::BeginKey,
            Self::EndKey => Operation::EndKey,
        }
    }
}
