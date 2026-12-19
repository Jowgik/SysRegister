//! The members of the node a context is in.

use super::context::Context;
use super::node::Node;
use super::node_member::NodeMember;
use crate::refusal::Refusal;

impl<'a> Context<'a> {
    /// The members of the node the context is in.
    ///
    /// # Errors
    /// `NodeNotGiven` for a context in no node.
    pub(super) fn members(&self) -> Result<&'a [NodeMember<'a>], Refusal> {
        match &self.node {
            Node::Outside => Err(Refusal::NodeNotGiven),
            Node::Around { members, .. } | Node::Itself { members } => Ok(members),
        }
    }
}
