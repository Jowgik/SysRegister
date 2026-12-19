//! What the platform wall holds of an invited developer.

/// What the platform wall holds of an invited developer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvitedHeld {
    /// Nothing: the developer is started.
    Nothing,
    /// The developer's unit, which is no member of the organization yet: a start that stopped before the join.
    Started,
    /// The developer, a member of the organization.
    Joined,
}
