//! A start of a unit on the wire.

use crate::body::fact::FactBody;
use serde::Deserialize;

/// A unit the act starts, by its kind's name and version; its id is the engine's.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartBody {
    pub(super) kind: String,
    pub(super) version: i64,
    pub(super) facts: Vec<FactBody>,
    /// The units the start names for the links of its kind, each by the link's field. Absent in a body signed before contract 9, which
    /// replays as written (founder-rulings.md#place, 2026-12-01, his "yes" to point 6): an absent list is no link named.
    pub(super) links: Option<Vec<LinkedBody>>,
}

/// A unit a start names for one of the links its kind declares.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedBody {
    pub(super) field: String,
    pub(super) unit: String,
}
