//! Makes the wall's root from the stored versions.

use super::batching::Batching;
use super::whole::Memory;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;
use seal::wall_root::WallRoot;
use std::collections::BTreeMap;

impl Memory {
    /// The last version of each unit among `versions`, as stored: the leaves the wall's root is made from.
    pub(super) fn latest(versions: Vec<VersionRow<Read>>) -> BTreeMap<Uuid, VersionRow<Read>> {
        let mut last: BTreeMap<Uuid, VersionRow<Read>> = BTreeMap::new();
        for row in versions {
            let newer = last.get(&row.unit()).is_none_or(|held| held.version() < row.version());
            if newer {
                let _earlier = last.insert(row.unit(), row);
            }
        }
        last
    }

    /// The wall's root over the units as the versions give them: each unit's hash is its last version's leaf (docs/design.md,
    /// 4.6). The one way the writer's tree is made at its start, and it holds exactly what the stored path was made from.
    pub(super) fn rooted(last: &BTreeMap<Uuid, VersionRow<Read>>) -> Result<WallRoot, Refusal> {
        let mut tree = WallRoot::new()?;
        match Self::batch_of(last.values())? {
            Batching::Of(batch) => {
                let _applied = tree.apply(&batch)?;
            }
            Batching::Empty => {}
        }
        Ok(tree)
    }
}
