//! A signed read of a query, not yet proven.

use super::body::QueryBody;
use trigger::claim::Received;

/// A signed read of the units of a kind held to a query, not yet proven.
#[derive(Debug)]
pub struct QueryRead {
    pub(super) kind: String,
    pub(super) body: QueryBody,
    pub(super) received: Received,
}

impl QueryRead {
    /// The claim and its proof, which the front counts once (`Front::entered`) before it proves them.
    #[must_use]
    pub const fn received(&self) -> &Received {
        &self.received
    }
}
