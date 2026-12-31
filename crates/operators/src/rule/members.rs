//! The members of the node a context is in.

use super::context::Context;
use super::crowd::Crowd;
use super::filter::Filter;
use super::node::Node;
use super::node_member::NodeMember;
use crate::refusal::Refusal;

impl<'a> Context<'a> {
    /// The members of the node the context is in, one by one.
    ///
    /// # Errors
    /// `NodeNotGiven` for a context in no node, or in one whose members were given counted and not one by one.
    pub(super) fn members(&self) -> Result<&'a [NodeMember<'a>], Refusal> {
        match &self.node {
            Node::Outside => Err(Refusal::NodeNotGiven),
            Node::Around { members, .. } | Node::Itself { crowd: Crowd::Listed(members) } => Ok(members),
            Node::Itself { crowd: Crowd::Counted { listed, .. } } => (*listed).ok_or(Refusal::NodeNotGiven),
        }
    }

    /// How many members of the node `filter` takes: read from the members' count when the context was given one, never by a walk
    /// over them (ADR 0020, decision 5).
    ///
    /// # Errors
    /// `NodeNotGiven` for a context in no node; `CountOverflows` for a count past the range of its integer.
    pub(super) fn counted(&self, filter: &Filter) -> Result<usize, Refusal> {
        match &self.node {
            Node::Outside => Err(Refusal::NodeNotGiven),
            Node::Around { members, .. } | Node::Itself { crowd: Crowd::Listed(members) } => Ok(members.iter().filter(|member| filter.takes(member)).count()),
            Node::Itself { crowd: Crowd::Counted { heads, .. } } => heads.taken(filter),
        }
    }
}
