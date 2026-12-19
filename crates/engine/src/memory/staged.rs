//! What the batch being decided has staged of the wall's root.

use base::id::Uuid;
use seal::wall_root::Batch;

/// What the acts of the batch being decided changed of the wall's root, before the batch's commit applies it once (docs/design.md,
/// section 8: "One level-tree update and one root per batch"): every unit an act made a version of, by the leaf of its last
/// version, and the transaction of the last act that made one, the transaction the batch's path is stored under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Staged {
    pub(super) batch: Batch,
    pub(super) by: Uuid,
}

/// What the batch being decided has staged of the wall's root: nothing yet, or the versions its acts made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Staging {
    /// No act of the batch made a version.
    Nothing,
    /// The versions staged so far.
    Staged(Staged),
}
