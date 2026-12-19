//! Holds what a unit the act starts or changes states.

use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// What a unit the act starts or changes states: its facts after the act and the attributes the act itself states of it (a start's,
/// a change's or none for a unit reached only by a path), kept together so every unit with facts has what it states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stating {
    pub(super) after: BTreeMap<Uuid, FactValue>,
    pub(super) asserted: BTreeSet<Uuid>,
}
