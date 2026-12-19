//! A member of a node on the wire.

use crate::refusal::Refusal as EngineRefusal;
use node::link::Named;
use serde::Deserialize;

/// Who joins or leaves a node: a unit, or a node, by its id.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberBody {
    Unit(String),
    Node(String),
}

impl MemberBody {
    /// The member named, through the node unit's door of a named id.
    pub(super) fn named(&self) -> Result<Named, EngineRefusal> {
        Ok(match self {
            Self::Unit(text) => Named::unit(text)?,
            Self::Node(text) => Named::node(text)?,
        })
    }
}
