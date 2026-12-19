//! What the units of a followed kind are on the wall.

use crate::kind_rules::kinds::Held;
use crate::timed::refusal::Refusal;

/// What the units of a kind a caused trigger kind follows are on the wall: record units, of an entity or an agent kind, or nodes, of
/// a membership kind (design.md section 3: a node is a unit of the Membership kind). Read from the kind the wall holds and nowhere
/// else; crate-private, so no program outside the engine names or builds one, and every reading of it is an exhaustive match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// Record units, each begun by a start row.
    Unit,
    /// Nodes, each begun by a node row.
    Node,
    /// No units of its own: an operation, a transaction or a trigger kind.
    Unitless,
}

impl Target {
    /// What the units of `held` are.
    pub(crate) const fn of(held: &Held) -> Self {
        match held {
            Held::Entity(_) | Held::Agent(_) => Self::Unit,
            Held::Membership(_) => Self::Node,
            Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Self::Unitless,
        }
    }

    /// What the units of the kind a caused kind follows are: a kind of units or of nodes.
    ///
    /// # Errors
    /// `FollowedKindNotHeld` for a kind with no units of its own.
    pub(super) const fn followed(held: &Held) -> Result<Self, Refusal> {
        match Self::of(held) {
            target @ (Self::Unit | Self::Node) => Ok(target),
            Self::Unitless => Err(Refusal::FollowedKindNotHeld),
        }
    }
}
