//! The unit kinds a node kind's members may be.

use std::collections::BTreeSet;

/// The unit kinds a node kind's members may be: not declared (every body made before kinds were named, which write nothing for
/// them, and every kind that does not name them), or declared by name, at least one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemberKinds {
    /// The kind names no member kind: a member of any kind may join.
    Undeclared,
    /// Only a unit of one of these kinds may join.
    Declared(BTreeSet<String>),
}
