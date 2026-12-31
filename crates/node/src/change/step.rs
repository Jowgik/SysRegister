//! Whether a member joins or leaves.

use crate::refusal::Refusal;
use base::leaf::Field;

/// Whether a member joins a node or leaves it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    /// The member becomes a member.
    Join,
    /// The member stops being a member.
    Leave,
}

// Each step's number, as the store holds it: given once, read back by `from_number`, one match.
base::numbered!(Step, number, Refusal::StepUnknown | SentStepUnknown, Join = 1, Leave = 2);

impl Step {
    /// The step as a field of a leaf: its number, as the store holds it, so the case is written once, by its table, and no yes or
    /// no stands for it: the one encoding of a step in a hash.
    #[must_use]
    pub const fn field(&self) -> Field<'static> {
        Field::Int(self.number())
    }

    /// Whether the member joins: after its last step, whether it stands in the node.
    #[must_use]
    pub const fn joins(&self) -> bool {
        match self {
            Self::Join => true,
            Self::Leave => false,
        }
    }
}
