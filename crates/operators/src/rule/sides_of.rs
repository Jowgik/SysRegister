//! Whether an operand is one value or two bounds.

use super::operand::Operand;
use super::sides::Sides;

impl Operand {
    pub(super) const fn sides(&self) -> Sides<'_> {
        match self {
            Self::Bounds { low, high } => Sides::Bounds(low, high),
            Self::Fact { .. }
            | Self::Identity(_)
            | Self::ActTime
            | Self::Constant(_)
            | Self::Span { .. }
            | Self::Count(_)
            | Self::Fold { .. }
            | Self::Present { .. }
            | Self::Check(_)
            | Self::Stated(_)
            | Self::ActAgent
            | Self::AgentOfEarlier { .. }
            | Self::Holding { .. } => Sides::One,
        }
    }
}
