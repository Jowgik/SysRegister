//! How the nodes of a membership kind give direction.

use crate::refusal::Refusal;

/// How a kind's nodes give direction: by none, or by nesting (design.md section 3: "the special member sits in the outer node, the
/// rest in a node nested inside it").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Direction {
    /// No direction: every member of a node is alike.
    Flat,
    /// One special member sits in the outer node beside the inner node; the rest sit in the inner node, a node of the membership kind
    /// named here, as a member kind is named. A nested kind is never made without it: the name is checked where the kind is stated
    /// (`Membership::stating`), and the wall that declares the kind must hold the kind it names.
    Nested(String),
}

base::numbered!(data Direction, number, DirectionCase, Refusal::BodyMalformed, Direction::Flat = 1 as Flat, Direction::Nested(_) = 2 as Nested);

impl Direction {
    /// The name of the inner node's kind of a nested kind; none for a flat kind, whose nodes hold no inner node.
    #[must_use]
    pub fn inner(&self) -> Option<&str> {
        match self {
            Self::Flat => None,
            Self::Nested(inner) => Some(inner.as_str()),
        }
    }
}
