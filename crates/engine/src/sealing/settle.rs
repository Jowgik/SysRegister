//! Judges one batch's stored path against the wall's tree.

use super::batched::Batched;
use super::recomputes::Recomputes;
use crate::refusal::Refusal;
use base::id::Uuid;
use seal::verify::Finding;
use seal::wall_root::WallRoot;
use std::collections::BTreeSet;

impl Batched {
    /// The run applied to `tree` as one update (`Changes::apply`), its stored path and its blocks' root held to what the update
    /// gives. A run whose versions do not all recompute is not held to its path or root.
    pub(super) fn settle(self, tree: &mut WallRoot, versioned: &BTreeSet<Uuid>, broken: &mut BTreeSet<Finding<Refusal>>) -> Result<(), Refusal> {
        let applied = self.changes.apply(tree, versioned)?;
        match applied.whole {
            Recomputes::Every => {
                if self.changes.stored != applied.path {
                    let _named = broken.insert(Finding::<Refusal>::WallPathChanged { commit: self.named });
                }
                if self.root != tree.root() {
                    broken.extend(self.commits.into_iter().map(|commit| Finding::<Refusal>::WallRootChanged { commit }));
                }
            }
            Recomputes::NotEvery => {}
        }
        Ok(())
    }
}
