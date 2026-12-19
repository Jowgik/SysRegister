//! A query's JSON.

use super::condition::Condition;
use super::order_by::OrderBy;
use serde::Deserialize;

/// The query's JSON: the project whose fact names are used, the conditions, the order, the page.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QueryBody {
    pub(super) project: String,
    #[serde(rename = "where")]
    pub(super) conditions: Option<Vec<Condition>>,
    pub(super) order: Option<OrderBy>,
    pub(super) limit: Option<i64>,
    pub(super) after: Option<String>,
}
