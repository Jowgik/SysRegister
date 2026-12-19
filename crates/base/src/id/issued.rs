//! The issue of a new id.

use uuid::Uuid;

/// A new id. Ids issued in one process sort by their issue.
#[must_use]
pub fn issue() -> Uuid {
    Uuid::now_v7()
}
