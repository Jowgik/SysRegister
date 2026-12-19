//! An operator of a filter.

use serde::{Deserialize, Serialize};

/// An operator of a filter.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Eq,
    Lt,
    Lte,
    Gt,
    Gte,
    Between,
    Contains,
}
