//! One condition of a query on the wire.

use super::op::Op;
use super::typed::Typed;
use base::fact::FactValue;
use base::id::Uuid;
use serde::{Deserialize, Serialize};
use unit::unique::Comparison;

/// One condition on the wire: a fact by name, an operator and its value (and `to` for between).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub(super) fact: String,
    pub(super) op: Op,
    pub(super) value: Typed,
    pub(super) to: Option<Typed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) comparison: Option<String>,
}

/// A contains condition as it is tested: the fact, the text its current value must hold and the comparison it is held by.
#[derive(Debug)]
pub struct Contained {
    pub(super) attribute: Uuid,
    pub(super) part: FactValue,
    pub(super) comparison: Comparison,
}

/// The tests of a query's conditions: keyed tests for the store's page and contains tests over the rows the page reads.
#[derive(Debug)]
pub struct Tests {
    pub(super) keyed: Vec<(Uuid, super::test::Test)>,
    pub(super) contained: Vec<Contained>,
}
