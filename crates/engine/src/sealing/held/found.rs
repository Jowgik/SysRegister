//! What the scan of the tags found.

use super::tags::Tags;
use super::why::Why;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// What the scan of the tags found: the acts that have a row failing; what a failing row of no act touches (a holding, a node's
/// current row, a path of the wall's root, a repeat), each by the id that names it; and whether any row failed at all (a row of
/// an act no row names is still a row the engine must read around).
#[derive(Debug)]
pub struct Found {
    pub(super) acts: BTreeSet<Uuid>,
    pub(super) touched: BTreeMap<Uuid, (Uuid, Why)>,
    pub(super) tags: Tags,
}
