//! What an act body's names are turned with.

use base::id::Uuid;
use contract::names::Names;
use engine::kind_rules::kinds::WallKinds;
use std::collections::BTreeSet;

/// What an act body's names are turned with: the project's names, the attributes the wall declares and the kinds it holds in force.
#[derive(Debug)]
pub struct Translating<'a> {
    pub(super) names: Names,
    pub(super) standing: &'a BTreeSet<Uuid>,
    pub(super) kinds: &'a WallKinds,
}
