//! Is every state name the front's kinds state.

/// Every state and role name the front's kinds state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// The state an agent, an organization, a product and a sandbox start in.
    Active,
    /// A developer's first state, and a membership's role of a developer.
    Developer,
    /// A developer who owns their organization, and a membership's role of an owner.
    Owner,
    /// A membership node's state.
    Open,
    /// A product being deleted: its delete is recorded and its walls' keys are being ended (ADR 0011).
    Closing,
    /// A deleted product: every key of its walls ended, its walls kept, closed and readable (ADR 0011).
    Closed,
    /// A product its owner stopped: its walls take no write until it is restored (ADR 0017, point 1).
    Stopped,
    /// The sandbox of a developer removed from a product: every key of its wall ended, its wall kept.
    Removed,
}

impl State {
    /// The name as a kind states it.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Developer => "developer",
            Self::Owner => "owner",
            Self::Open => "open",
            Self::Closing => "closing",
            Self::Closed => "closed",
            Self::Stopped => "stopped",
            Self::Removed => "removed",
        }
    }
}
