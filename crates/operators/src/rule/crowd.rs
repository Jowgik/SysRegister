//! The members of the node a rule judges, as the context holds them.

use super::headcount::Headcount;
use super::node_member::NodeMember;

/// The members of the node a rule judges: listed one by one, or counted, with the list beside the count only when a rule reads the
/// members' own facts (`Rule::reads_members`).
#[derive(Debug, Clone)]
pub enum Crowd<'a> {
    /// Every member, one by one.
    Listed(&'a [NodeMember<'a>]),
    /// The members counted by kind and state: what a count reads (ADR 0020, decision 5).
    Counted {
        /// How many members stand under each kind, in each state.
        heads: &'a Headcount,
        /// Every member one by one, given when a rule reads their facts.
        listed: Option<&'a [NodeMember<'a>]>,
    },
}
