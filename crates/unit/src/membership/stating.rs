//! A node membership kind as stated, before it is judged whole.

use crate::access::Access;
use crate::membership::count::Count;
use crate::membership::direction::Direction;
use crate::records::Sensitivity;
use crate::rules::Rules;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// A node membership kind as stated, before it is judged whole: the states of the node kind and of its member kind, and the
/// rules given so far. It is no kind until `declared` finds a rule for every pair of states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stating {
    pub(super) node_states: BTreeSet<String>,
    pub(super) member_states: BTreeSet<String>,
    pub(super) rules: BTreeMap<(String, String), (Count, Count)>,
    pub(super) direction: Direction,
    pub(super) state: Uuid,
    pub(super) facts: BTreeMap<Uuid, Sensitivity>,
    pub(super) node_rules: Rules,
    pub(super) access: Access,
}
