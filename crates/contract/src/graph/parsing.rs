//! Reads a graph read's tree from its body.

use super::bounded::{DEPTH, HOP_ROWS, ROWS};
use super::page::{After, Page};
use super::tree::{NodeHop, Tree, UnitBranch, UnitHop};
use crate::grouped::grouped;
use crate::refusal::Refusal;
use crate::wire::body::json;
use base::id::{self, Uuid};
use serde::Deserialize;
use serde::de::value::{Error, StrDeserializer};
use serde_json::Value;

/// The root of a graph read's body, by what it starts from (`by`).
#[derive(Debug, Deserialize)]
#[serde(tag = "by", rename_all = "camelCase", deny_unknown_fields)]
pub enum RootBody {
    /// One unit by its id.
    Unit { unit: String, kind: String, facts: Vec<String>, hops: Vec<Value> },
    /// The units of a kind.
    Kind { kind: String, limit: i64, after: Option<String>, facts: Vec<String>, hops: Vec<Value> },
    /// One node by its id.
    Node { node: String, kind: String, hops: Vec<Value> },
}

impl RootBody {
    /// The body as the contract shows it, in words: a tree of hops has no flat list of fields.
    #[must_use]
    pub fn schema() -> Value {
        Value::String(format!("a query tree: {{by: unit|kind|node, ...}}, each unit with facts and hops (nodes, versions, asOf), each node with hops (members, inner); at most {DEPTH} hops deep, {HOP_ROWS} rows a hop, {} rows in all (ADR 0019)", grouped(ROWS)))
    }
}

/// The hops the graph holds, by the name a hop's `hop` field gives.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HopName {
    Nodes,
    Versions,
    AsOf,
    Members,
    Inner,
}

/// The body of a hop to the nodes a unit stands in.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodesBody {
    #[serde(rename = "hop")]
    _hop: String,
    kind: String,
    limit: i64,
    after: Option<String>,
    hops: Vec<Value>,
}

/// The body of a hop to a unit's versions.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionsBody {
    #[serde(rename = "hop")]
    _hop: String,
    limit: i64,
    after: Option<i64>,
}

/// The body of a hop to a unit as it stood at a time.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AsOfBody {
    #[serde(rename = "hop")]
    _hop: String,
    at: i64,
}

/// The body of a hop to a node's unit members.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MembersBody {
    #[serde(rename = "hop")]
    _hop: String,
    kind: String,
    limit: i64,
    after: Option<String>,
    facts: Vec<String>,
    hops: Vec<Value>,
}

/// The body of a hop to the nodes nested in a node.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InnerBody {
    #[serde(rename = "hop")]
    _hop: String,
    kind: String,
    limit: i64,
    after: Option<String>,
    hops: Vec<Value>,
}

/// The name of the hop `value` is.
fn name_of(value: &Value) -> Result<HopName, Refusal> {
    let named = value.get("hop").and_then(Value::as_str).ok_or(Refusal::BodyNotJson)?;
    HopName::deserialize(StrDeserializer::<Error>::new(named)).map_err(|_unknown| Refusal::GraphHopUndeclared)
}

/// `value` read as the body of its hop.
fn body_of<T: for<'de> Deserialize<'de>>(value: Value) -> Result<T, Refusal> {
    serde_json::from_value(value).map_err(|_not_it| Refusal::BodyNotJson)
}

/// A page of ids from its limit and cursor.
fn id_page(limit: i64, after: Option<String>) -> Result<Page<Uuid>, Refusal> {
    let after = match after {
        Some(cursor) => After::Past(id::parse(&cursor)?),
        None => After::First,
    };
    Page::of(limit, after)
}

/// The attributes named.
fn attributes(facts: &[String]) -> Result<Vec<Uuid>, Refusal> {
    facts.iter().map(|fact| id::parse(fact).map_err(Refusal::from)).collect()
}

/// What is read of a unit.
fn unit_branch(facts: &[String], hops: Vec<Value>) -> Result<UnitBranch, Refusal> {
    let mut read = Vec::with_capacity(hops.len());
    for hop in hops {
        read.push(match name_of(&hop)? {
            HopName::Nodes => {
                let body: NodesBody = body_of(hop)?;
                UnitHop::Nodes { page: id_page(body.limit, body.after)?, kind: body.kind, branch: node_branch(body.hops)? }
            }
            HopName::Versions => {
                let body: VersionsBody = body_of(hop)?;
                let after = match body.after {
                    Some(number) => After::Past(number),
                    None => After::First,
                };
                UnitHop::Versions { page: Page::of(body.limit, after)? }
            }
            HopName::AsOf => {
                let body: AsOfBody = body_of(hop)?;
                UnitHop::AsOf { at: body.at }
            }
            HopName::Members | HopName::Inner => return Err(Refusal::GraphHopUndeclared),
        });
    }
    Ok(UnitBranch { facts: attributes(facts)?, hops: read })
}

/// What is read of a node.
fn node_branch(hops: Vec<Value>) -> Result<Vec<NodeHop>, Refusal> {
    let mut read = Vec::with_capacity(hops.len());
    for hop in hops {
        read.push(match name_of(&hop)? {
            HopName::Members => {
                let body: MembersBody = body_of(hop)?;
                NodeHop::Members { page: id_page(body.limit, body.after)?, kind: body.kind, branch: unit_branch(&body.facts, body.hops)? }
            }
            HopName::Inner => {
                let body: InnerBody = body_of(hop)?;
                NodeHop::Inner { page: id_page(body.limit, body.after)?, kind: body.kind, branch: node_branch(body.hops)? }
            }
            HopName::Nodes | HopName::Versions | HopName::AsOf => return Err(Refusal::GraphHopUndeclared),
        });
    }
    Ok(read)
}

impl Tree {
    /// The tree of `POST /v1/walls/{wall}/graph`'s body: its root by `by` (`unit`, `kind` or `node`), and under each unit its `facts`
    /// and its `hops` (`nodes`, `versions`, `asOf`), under each node its `hops` (`members`, `inner`), each hop named by its `hop`.
    ///
    /// # Errors
    /// `BodyNotJson` for a body that is not the tree's JSON; `GraphHopUndeclared` for a hop the graph does not hold, or one under a
    /// unit that only a node holds or the other way round; the abstract unit's refusal of an id; `QueryLimitOutside` for a limit below
    /// 1; `GraphOverCeiling` for a limit above the rows of one hop.
    pub fn parse(body: &[u8]) -> Result<Self, Refusal> {
        Self::of(json(body)?)
    }

    /// The tree of a body read, as `parse` reads one from its bytes.
    ///
    /// # Errors
    /// As `parse`; `BodyNotJson` for a hop's body alone, the root being read.
    pub fn of(root: RootBody) -> Result<Self, Refusal> {
        Ok(match root {
            RootBody::Unit { unit, kind, facts, hops } => Self::Unit { unit: id::parse(&unit)?, kind, branch: unit_branch(&facts, hops)? },
            RootBody::Kind { kind, limit, after, facts, hops } => Self::Kind { page: id_page(limit, after)?, kind, branch: unit_branch(&facts, hops)? },
            RootBody::Node { node, kind, hops } => Self::Node { node: id::parse(&node)?, kind, branch: node_branch(hops)? },
        })
    }
}
