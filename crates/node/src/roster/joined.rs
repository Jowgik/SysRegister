//! What the roster holds under one key.

use std::collections::BTreeSet;

/// What the roster holds under a node, its members, or under a member, the nodes it meets: the key was joined, and its set now
/// (none once every one has left), or no row ever joined it. A case, never an empty list standing for one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Joined<'r, T> {
    /// A row joined the key: its set now.
    Ever(&'r BTreeSet<T>),
    /// No row ever joined the key.
    Never,
}
