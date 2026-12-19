//! Says how far the nodes a membership kind's rules read are followed from the nodes an act touches.

/// How far the nodes a membership kind's rules read are followed from the nodes an act touches (`ActPlan::member_floor`): through the
/// members of every node reached, when a member's count of nodes has a floor, or only to the nodes holding what the act touches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Followed {
    /// Through the members of each node reached, until none is new.
    Members,
    /// The nodes that hold what the act touches, and no further.
    Touched,
}
