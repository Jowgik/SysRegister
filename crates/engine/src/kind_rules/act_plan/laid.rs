//! Says how the nodes of one membership kind are held for its judgement.

use base::id::Uuid;
use std::collections::BTreeMap;
use unit::membership::{Node, Settling};

/// How the nodes of one membership kind are held for its judgement: a design given whole, or what an act changes of the kind's nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Laid {
    /// Each node whole, its state and its members with their own states: judged by `Membership::admits`.
    Whole(BTreeMap<Uuid, Node>),
    /// What an act changes, each node and member by the count kept of it: judged by `Membership::settles`.
    Settling(Settling),
}
