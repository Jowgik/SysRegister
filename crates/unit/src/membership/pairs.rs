//! The pair rule a membership kind declares.

use crate::refusal::Refusal;

/// Whether two members may be together in more than one node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pairs {
    /// A pair of members may share any number of nodes.
    Any,
    /// A pair of members joins once: no two members are together in two nodes (a block design of at most one node per pair).
    Once,
}

base::numbered!(Pairs, number, Refusal::BodyMalformed, Any = 1, Once = 2);
