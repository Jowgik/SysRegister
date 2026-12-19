//! Is what came of one delivery.

use serde::{Deserialize, Serialize};

/// What came of one delivery to an endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Delivered {
    /// The endpoint answered with a success status.
    Delivered,
    /// No attempt of the delivery was answered with a success status.
    Failed,
}

impl Delivered {
    /// The word the line and the wire carry for the outcome.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Delivered => "delivered",
            Self::Failed => "failed",
        }
    }
}
