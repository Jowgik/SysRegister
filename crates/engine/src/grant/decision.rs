//! The gate's decision for one act.

use action::operation::Operation;
use base::id::Uuid;
use node::refusal::Refusal as NodeRefusal;
use std::collections::BTreeMap;

/// The gate's decision for one act. Its grants are made only by `decide`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// The agent holds the grant for every operation the act calls, keyed by the operation it grants.
    Held { grants: BTreeMap<Operation, Uuid> },
    /// The agent holds no grant for an operation the act calls, or the act calls none, or it founds a wall that is founded: the
    /// refusal.
    Withheld(NodeRefusal),
}
