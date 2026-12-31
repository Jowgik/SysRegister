//! The case of a step, by which a stored body numbers it (`bound::StepCase`).

use crate::operations::bound::{Bound, StepCase};
use crate::operations::node_name::NodeName;
use crate::operations::step::{Action, Once, Step};

impl Bound {
    /// The case of the primitive.
    pub(super) const fn case(&self) -> StepCase {
        match self {
            Self::Start { .. } => StepCase::Start,
            Self::Join { node: NodeName::Unnamed, .. } => StepCase::Join,
            Self::Join { node: NodeName::Named(_), .. } => StepCase::JoinNamed,
            Self::Path { .. } => StepCase::Path,
            Self::State { .. } => StepCase::State,
            Self::Retract { .. } => StepCase::Retract,
            Self::Leave { .. } => StepCase::Leave,
            Self::JoinInto { .. } => StepCase::JoinInto,
        }
    }
}

impl Action {
    /// The case of the action.
    pub(super) const fn case(&self) -> StepCase {
        match self {
            Self::Primitive(bound) => bound.case(),
            Self::Call(_) => StepCase::Call,
        }
    }
}

impl Once {
    /// The case of the step: an unguarded one is its action's, so its bytes hold no mark of the absent guard.
    pub(super) const fn case(&self) -> StepCase {
        match self {
            Self::Always(action) => action.case(),
            Self::When { .. } => StepCase::When,
        }
    }
}

impl Step {
    /// The case of the step.
    pub(super) const fn case(&self) -> StepCase {
        match self {
            Self::Once(once) => once.case(),
            Self::Each { .. } => StepCase::Each,
        }
    }
}
