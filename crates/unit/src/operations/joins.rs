//! Which node an expanded Join is of.

use crate::operations::node_name::NodeName;
use base::fact::FactValue;
use base::id::Uuid;

/// Which node an expanded Join is of: the primitive's two forms ("A member joins a node, or a node begins with its members",
/// `action::operation::Operation::Join`), a sealed pair matched exhaustively wherever it is read, so a join of a node that stands holds
/// no kind, no name and no fact of a node begun.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Joins {
    /// A node begun, its members the first it holds.
    Begun {
        /// The scope the node's name is of.
        scope: usize,
        /// Whether later parts call the node by a name.
        node: NodeName,
        /// The membership kind.
        kind: String,
        /// Each fact's attribute and value.
        facts: Vec<(Uuid, FactValue)>,
    },
    /// The node that stands, whose id a unit parameter's argument gives (ADR 0020).
    Standing(Uuid),
}
