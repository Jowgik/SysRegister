//! The grant an act used.

use base::id::Uuid;

/// The grant an act used, as its act node records it: the grant node, or none for an act the gate withheld.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Used {
    /// The act used the grant at this node.
    Grant(Uuid),
    /// The gate withheld the act: it used no grant.
    Nothing,
}
