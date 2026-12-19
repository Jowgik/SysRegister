//! Whether an operand reads the other member of a pair.

use super::holder::Holder;
use super::operand::Operand;

impl Operand {
    /// Whether the operand reads the other member of a pair (`Holder::Peer`).
    pub(super) const fn reads_peer(&self) -> bool {
        match self {
            Self::Fact { holder: Holder::Peer, .. }
            | Self::Identity(Holder::Peer)
            | Self::Span { holder: Holder::Peer, .. }
            | Self::Present { holder: Holder::Peer, .. }
            | Self::AgentOfEarlier { holder: Holder::Peer, .. }
            | Self::Holding { holder: Holder::Peer, .. } => true,
            Self::Fact { .. }
            | Self::Identity(_)
            | Self::ActTime
            | Self::Constant(_)
            | Self::Span { .. }
            | Self::Bounds { .. }
            | Self::Count(_)
            | Self::Fold { .. }
            | Self::Present { .. }
            | Self::Check(_)
            | Self::Stated(_)
            | Self::ActAgent
            | Self::AgentOfEarlier { .. }
            | Self::Holding { .. } => false,
        }
    }
}
