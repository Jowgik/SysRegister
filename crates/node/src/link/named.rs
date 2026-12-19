//! A unit a developer's body names by its id.

use super::held::Held;
use super::meeting::Meeting;
use crate::member::Member;
use base::id::{self, Uuid};
use base::refusal::Refusal as UnitRefusal;

/// A unit or a node a developer's body names by its id (ADR 0004: the signed JSON body is the record of an act): the id is the text of a
/// version 7 id, read by the one parser of an id, so no bare id is held. The id came to the developer from an outcome or a read; whether
/// the wall holds it is the act's turn's, which refuses a join or a leave of what does not stand (`Asked::admit`). It is `Held` as the member it
/// names and `Meeting` as the node it names, so a join or a leave made of two of them is made by the same doors as one made of units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Named {
    /// A unit, by its id.
    Unit(Uuid),
    /// A node, by its id.
    Node(Uuid),
}

impl Named {
    /// The unit whose id is `text`.
    ///
    /// # Errors
    /// The abstract unit's refusal of an id.
    pub fn unit(text: &str) -> Result<Self, UnitRefusal> {
        Ok(Self::Unit(id::parse(text)?))
    }

    /// The node whose id is `text`.
    ///
    /// # Errors
    /// The abstract unit's refusal of an id.
    pub fn node(text: &str) -> Result<Self, UnitRefusal> {
        Ok(Self::Node(id::parse(text)?))
    }
}

impl Held for Named {
    fn member(&self) -> Member {
        match self {
            Self::Unit(id) => Member::Record(*id),
            Self::Node(id) => Member::Node(*id),
        }
    }
}

impl Meeting for Named {
    fn node(&self) -> Uuid {
        match self {
            Self::Unit(id) | Self::Node(id) => *id,
        }
    }
}
