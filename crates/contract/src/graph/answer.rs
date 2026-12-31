//! Is the answer of a graph read.

use crate::answer::{VersionAnswer, VersionFactAnswer};
use crate::customer::AsOfAnswer;
use base::id::Uuid;
use base::mark::Read as Marked;
use record::fact::FactRow;
use serde::Serialize;
use std::collections::BTreeMap;

/// `POST /v1/walls/{wall}/graph`: the tree's answer, read at one head of the wall, each place in the shape the tree asked.
#[derive(Debug, Serialize)]
pub struct GraphAnswer {
    /// What the root reads.
    root: Rooted,
    /// The most rows the tree could answer, under the read ceiling's 2,000.
    most_rows: usize,
}

impl GraphAnswer {
    /// The answer of a tree whose root read `root` and which could answer at most `most_rows` rows.
    #[must_use]
    pub const fn of(root: Rooted, most_rows: usize) -> Self {
        Self { root, most_rows }
    }
}

/// The answer of the root, by what it starts from.
#[derive(Debug, Serialize)]
#[serde(tag = "by", rename_all = "camelCase")]
pub enum Rooted {
    /// One unit.
    Unit {
        /// The unit.
        unit: UnitAnswer,
    },
    /// A page of the units of a kind.
    Kind {
        /// The units the read grant reaches, in the order of their ids.
        units: Vec<UnitAnswer>,
        /// The cursor of the next page, none when no unit is left.
        next: Option<String>,
    },
    /// One node.
    Node {
        /// The node.
        node: NodeAnswer,
    },
}

/// One unit at its place in the tree: its kind, the facts asked that the read grant reads, and each hop's answer in the order asked.
#[derive(Debug, Serialize)]
pub struct UnitAnswer {
    /// The unit's id.
    unit: String,
    /// The kind the unit is realized under.
    kind: String,
    /// The version of that kind the unit is pinned to.
    kind_version: i64,
    /// The facts asked the unit holds now, each a sensitive value's sealed bytes as the facts read returns them.
    facts: Vec<VersionFactAnswer>,
    /// The hops under the unit.
    hops: Vec<UnitHopAnswer>,
}

/// The answer of a hop under a unit.
#[derive(Debug, Serialize)]
#[serde(tag = "hop", rename_all = "camelCase")]
pub enum UnitHopAnswer {
    /// The nodes the unit stands in.
    Nodes {
        /// The nodes, in the order of their ids.
        nodes: Vec<NodeAnswer>,
        /// The cursor of the next page.
        next: Option<String>,
    },
    /// The unit's versions.
    Versions {
        /// The versions, in their order, as the versions read shows them.
        versions: Vec<VersionAnswer>,
        /// The number of the last version given, when versions are left after it.
        next: Option<i64>,
    },
    /// The unit as it stood at a time, as the as-of read shows it.
    AsOf {
        /// The unit at the time.
        stood: AsOfAnswer,
    },
}

/// One node at its place in the tree.
#[derive(Debug, Serialize)]
pub struct NodeAnswer {
    /// The node's id.
    node: String,
    /// The membership kind the node is realized under.
    kind: String,
    /// The version of that kind the node is pinned to.
    kind_version: i64,
    /// The hops under the node.
    hops: Vec<NodeHopAnswer>,
}

/// The answer of a hop under a node.
#[derive(Debug, Serialize)]
#[serde(tag = "hop", rename_all = "camelCase")]
pub enum NodeHopAnswer {
    /// The unit members standing in the node.
    Members {
        /// The members the read grant reaches, in the order of their ids.
        members: Vec<UnitAnswer>,
        /// The cursor of the next page.
        next: Option<String>,
    },
    /// The nodes standing in the node as members.
    Inner {
        /// The inner nodes the read grant reaches, in the order of their ids.
        nodes: Vec<NodeAnswer>,
        /// The cursor of the next page.
        next: Option<String>,
    },
}

impl NodeAnswer {
    /// The node `header`, under its kind, and the answers of the hops under it.
    #[must_use]
    pub fn of(header: &node::Header<Marked>, hops: Vec<NodeHopAnswer>) -> Self {
        Self { node: header.id().to_string(), kind: String::from(header.under().name()), kind_version: header.under().version(), hops }
    }
}

impl UnitAnswer {
    /// The unit `start` started, under its kind, with the fact rows `facts` named by `labels`, and the answers of the hops under it.
    #[must_use]
    pub fn of(start: &record::start::Start<Marked>, facts: &[FactRow<Marked>], labels: &BTreeMap<Uuid, String>, hops: Vec<UnitHopAnswer>) -> Self {
        Self {
            unit: start.unit().to_string(),
            kind: String::from(start.under().name()),
            kind_version: start.under().version(),
            facts: facts.iter().map(|row| VersionFactAnswer::stored(row, labels)).collect(),
            hops,
        }
    }
}
