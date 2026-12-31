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
    pub(super) touched: BTreeMap<Uuid, HeldBy>,
    pub(super) tags: Tags,
}

/// What holds a unit, a node or a key out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldBy {
    /// The act, or the id that names a row of no act: the transaction it is stored under, or a repeat's trigger.
    pub(super) act: Uuid,
    /// Why.
    pub(super) why: Why,
}

/// What a row of no act bears on.
#[derive(Debug)]
pub struct Touched {
    /// The units, nodes and keys held out.
    pub(super) ids: BTreeSet<Uuid>,
    /// What holds each of them.
    pub(super) by: HeldBy,
}

impl Touched {
    /// `ids`, touched by a row stored under `act` whose tag fails.
    pub(super) const fn untagged(act: Uuid, ids: BTreeSet<Uuid>) -> Self {
        Self { ids, by: HeldBy { act, why: Why::TagFailed } }
    }
}
