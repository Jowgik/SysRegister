//! Says whose ids a start is made under.

use base::id::Uuid;

/// Whose ids a start is made under: issued by this engine, or carried from the platform wall that issued them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ids {
    /// The engine issues the developer's id and the organization's.
    Issued,
    /// The platform wall issued both, and this engine starts the developer and the organization under them.
    Carried {
        /// The developer's id.
        developer: Uuid,
        /// The organization's id.
        organization: Uuid,
    },
}
