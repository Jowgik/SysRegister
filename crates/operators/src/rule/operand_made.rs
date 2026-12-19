//! Whether what an operand names can be made.

use super::fold::Fold;
use super::operand::Operand;
use crate::refusal::Refusal;
use base::fact::FactType;

impl Operand {
    /// Whether what the operand names can be made: a fold only of a type it can fold.
    pub(super) const fn made(&self) -> Result<(), Refusal> {
        match self {
            Self::Fold { function: Fold::Sum, fact_type: FactType::Amount | FactType::Number, .. }
            | Self::Fold { function: Fold::Minimum | Fold::Maximum | Fold::Distinct, fact_type: FactType::Amount | FactType::Number | FactType::Time, .. }
            | Self::Present { .. }
            | Self::Check(_)
            | Self::Stated(_)
            | Self::ActAgent
            | Self::AgentOfEarlier { .. }
            | Self::Holding { .. }
            | Self::Fact { .. }
            | Self::Identity(_)
            | Self::ActTime
            | Self::Constant(_)
            | Self::Span { .. }
            | Self::Bounds { .. }
            | Self::Count(_) => Ok(()),
            Self::Fold { .. } => Err(Refusal::FoldNotForType),
        }
    }
}
