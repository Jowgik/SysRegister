//! The query tree of a graph read.

use super::page::Page;
use base::id::Uuid;

/// The query tree of one graph read: its root and, under it, the hops the graph holds. Every place in the tree names the kind it
/// reads, so the tree is held to the wall's declarations before any row is read (`Bounded::declared`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tree {
    /// One unit by its id, of the kind named.
    Unit {
        /// The unit.
        unit: Uuid,
        /// The kind the unit is realized under.
        kind: String,
        /// What is read of the unit.
        branch: UnitBranch,
    },
    /// The units of a kind, a page of them.
    Kind {
        /// The kind.
        kind: String,
        /// The page asked, by the units' ids.
        page: Page<Uuid>,
        /// What is read of each unit.
        branch: UnitBranch,
    },
    /// One node by its id, of the membership kind named.
    Node {
        /// The node.
        node: Uuid,
        /// The membership kind the node is realized under.
        kind: String,
        /// The hops under the node, in the order asked.
        branch: Vec<NodeHop>,
    },
}

/// What is read of each unit at one place in the tree: the facts it holds, by their attributes, and the hops under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitBranch {
    pub(super) facts: Vec<Uuid>,
    pub(super) hops: Vec<UnitHop>,
}

impl UnitBranch {
    /// The attributes of the facts asked.
    #[must_use]
    pub fn facts(&self) -> &[Uuid] {
        &self.facts
    }

    /// The hops under the unit, in the order asked.
    #[must_use]
    pub fn hops(&self) -> &[UnitHop] {
        &self.hops
    }
}

/// A hop under a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitHop {
    /// The nodes of a membership kind the unit stands in.
    Nodes {
        /// The membership kind.
        kind: String,
        /// The page asked, by the nodes' ids.
        page: Page<Uuid>,
        /// The hops under each node, in the order asked.
        branch: Vec<NodeHop>,
    },
    /// The unit's versions, a page of them by their numbers.
    Versions {
        /// The page asked.
        page: Page<i64>,
    },
    /// The unit as it stood at a system time.
    AsOf {
        /// The time, in microseconds.
        at: i64,
    },
}

/// A hop under a node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeHop {
    /// The units of a kind standing in the node as members.
    Members {
        /// The unit kind.
        kind: String,
        /// The page asked, by the members' ids.
        page: Page<Uuid>,
        /// What is read of each member.
        branch: UnitBranch,
    },
    /// The nodes of a membership kind standing in the node as members: the nodes nested inside it.
    Inner {
        /// The membership kind.
        kind: String,
        /// The page asked, by the nodes' ids.
        page: Page<Uuid>,
        /// The hops under each inner node, in the order asked.
        branch: Vec<NodeHop>,
    },
}
