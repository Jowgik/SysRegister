//! The path of the wall's root each batch stored, held to the path the units' hashes give.

use super::batched::Batched;
use super::blocks::{Blocks, SealedUnder};
use super::changes::Changes;
use super::observation::Remade;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::id::Uuid;
use seal::verify::Finding;
use seal::wall_root::WallRoot;
use std::collections::{BTreeMap, BTreeSet};

impl Rows {
    /// The path of the wall's root each batch stored, held to the path the units' hashes give (docs/design.md 4.6; section 8:
    /// "One level-tree update and one root per batch"). The writer seals every commit of a batch under the batch's one root, so
    /// a batch is read back as a run of consecutive commits whose blocks hold the same root; a later batch that changed no unit
    /// keeps the root, joins the run and changes nothing in it. The tree is rebuilt run by run from the versions as they
    /// recompute: the run's changed nodes are compared with the rows stored under its transactions and named with the last commit
    /// of the run that made a version, the one the writer stores them under, and each block of the run is held to the root after
    /// it. The tree goes on from the leaf a run stored for a unit whose version does not recompute or is gone (the cause is
    /// named once, by its own finding), so the runs after it are not named for it. A transaction no block names changes the tree
    /// all the same and is named by no commit: it joins the run around it when the commits after it hold that run's root, and
    /// changes the tree before the next run otherwise. A path row that was itself edited or added is named.
    pub(super) fn paths(&self, blocks: &Blocks, made: &BTreeMap<Uuid, Vec<Remade>>) -> Result<BTreeSet<Finding<Refusal>>, Refusal> {
        let versioned: BTreeSet<Uuid> = self.by_unit.keys().map(|(unit, _number)| *unit).collect();
        let mut tree = WallRoot::new()?;
        let mut broken = BTreeSet::new();
        let mut open: Option<Batched> = None;
        let mut loose: Option<Changes> = None;
        for tx in self.ordered(blocks) {
            let changes = self.changes_of(tx, made)?;
            match blocks.sealed_under(tx) {
                Some(&SealedUnder { number, root }) => match open.take() {
                    Some(mut run) if run.root == root => {
                        if let Some(between) = loose.take() {
                            run.absorb(between);
                        }
                        run.seal(number, changes);
                        open = Some(run);
                    }
                    Some(earlier) => {
                        earlier.settle(&mut tree, &versioned, &mut broken)?;
                        Changes::settle_loose(loose.take(), &mut tree, &versioned)?;
                        open = Some(Batched::sealed(number, root, changes));
                    }
                    None => {
                        Changes::settle_loose(loose.take(), &mut tree, &versioned)?;
                        open = Some(Batched::sealed(number, root, changes));
                    }
                },
                None => {
                    loose = Some(match loose.take() {
                        Some(mut between) => {
                            between.absorb(changes);
                            between
                        }
                        None => changes,
                    });
                }
            }
        }
        if let Some(run) = open {
            run.settle(&mut tree, &versioned, &mut broken)?;
        }
        Changes::settle_loose(loose, &mut tree, &versioned)?;
        Ok(broken)
    }
}
