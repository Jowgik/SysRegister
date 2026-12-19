//! Applies some changes to the wall's tree.

use super::changes::Changes;
use super::recomputes::Recomputes;
use crate::refusal::Refusal;
use base::id::Uuid;
use seal::wall_root::{Batch, Changed, WallRoot};
use std::collections::BTreeSet;

/// What applying some changes to the wall's tree gave: whether every leaf recomputes, and the path the update gives, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    pub(super) whole: Recomputes,
    pub(super) path: Vec<(i64, u128, [u8; 32])>,
}

impl Changes {
    /// These changes applied to `tree` as one update: whether every leaf recomputes, and the path the update gives. A leaf the
    /// changes stored for a unit their rows give no version of: the unit has another version, so a version was removed (named
    /// by its own finding), and the tree goes on from the leaf stored. A leaf of a unit with no version at all is no unit's: it
    /// stays out of the tree and the stored path differs.
    pub(super) fn apply(&self, tree: &mut WallRoot, versioned: &BTreeSet<Uuid>) -> Result<Applied, Refusal> {
        let mut whole = self.whole.clone();
        let mut carried: Vec<Changed> = self.units.iter().map(|(unit, leaf)| Changed::new(*unit, *leaf)).collect();
        let distinct: BTreeSet<&(i64, u128, [u8; 32])> = self.stored.iter().collect();
        for (level, place, hash) in distinct {
            let unit = Uuid::from_u128(*place);
            if *level == 0 && !self.units.contains_key(&unit) && versioned.contains(&unit) {
                whole = Recomputes::NotEvery;
                carried.push(Changed::stored_node(unit, *hash));
            }
        }
        let mut expected: Vec<(i64, u128, [u8; 32])> = Vec::new();
        let mut each = carried.into_iter();
        if let Some(first) = each.next() {
            let mut batch = Batch::of(first);
            for next in each {
                batch = batch.and(next)?;
            }
            for node in tree.apply(&batch)?.path() {
                let level = i64::from(node.level());
                expected.push((level, node.place(), node.hash()));
            }
        }
        expected.sort_unstable();
        Ok(Applied { whole, path: expected })
    }

    /// The changes of transactions no block names, when there are any, applied to `tree`: they change it all the same, and no
    /// commit is named for them, so neither their path nor a root is held to anything.
    pub(super) fn settle_loose(loose: Option<Self>, tree: &mut WallRoot, versioned: &BTreeSet<Uuid>) -> Result<(), Refusal> {
        if let Some(changes) = loose {
            let _applied = changes.apply(tree, versioned)?;
        }
        Ok(())
    }
}
