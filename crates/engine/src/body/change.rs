//! A change of a unit or a node on the wire.

use crate::body::fact::FactBody;
use serde::Deserialize;

/// What a change names: a unit, or a structural node.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetBody {
    Unit(String),
    Node(String),
}

/// A unit or a node the act changes: the facts it states or takes back.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeBody {
    pub(super) target: TargetBody,
    pub(super) facts: Vec<FactBody>,
}
