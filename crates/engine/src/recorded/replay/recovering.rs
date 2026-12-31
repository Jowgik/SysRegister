//! Recovers a wall from the stored changes of its record.

use crate::memory::Memory;
use crate::recorded::{Act, Difference, Finding, Record, Recovery};
use crate::refusal::Refusal;
use seal::wall_root::{Batch, WallRoot};

impl Record {
    /// Recovery: the stored changes applied, batch by batch in sequence, to a wall with nothing in it. The versions a batch's acts
    /// made are fed to the tree as one update, a unit's last version standing for it, and the path it changes is compared with
    /// the path stored under the batch's acts; a path that differs is a finding with the batch's last act that made a version,
    /// under whose transaction the writer stored it (the batch's last act when none did). Nothing is written.
    ///
    /// # Errors
    /// The seal's refusal of a batch (a unit twice in one act) or of the tree's hash.
    pub fn recover(&self) -> Result<(Recovery, Vec<Finding>), Refusal> {
        let mut tree = WallRoot::new()?;
        let mut found = Vec::new();
        for run in Self::runs(&self.acts) {
            // The versions of the run's acts as one batch, and the last act that made one.
            let mut staged: Option<(Batch, &Act)> = None;
            let mut stored: Vec<(i64, u128, [u8; 32])> = Vec::new();
            for act in run {
                if let crate::memory::Batching::Of(own) = Memory::batch_of(&act.versions)? {
                    staged = Some(match staged {
                        Some((earlier, _before)) => (earlier.then(&own), act),
                        None => (own, act),
                    });
                }
                stored.extend(act.path.iter().copied());
            }
            stored.sort_unstable();
            let (mut made, named): (Vec<_>, Option<&Act>) = match staged {
                Some((batch, act)) => (crate::wall_path::PathRow::made(self.wall, act.id(), &tree.apply(&batch)?)?.iter().map(crate::wall_path::PathRow::node).collect(), Some(act)),
                None => (Vec::new(), run.last()),
            };
            made.sort_unstable();
            if made != stored
                && let Some(act) = named
            {
                found.push(act.finding(Difference::Path { stored, made }));
            }
        }
        Ok((Recovery { root: tree.root(), units: tree.count(), acts: self.acts.len() }, found))
    }
}
