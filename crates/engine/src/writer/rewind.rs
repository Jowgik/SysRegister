//! Puts the writer's state back to what it was before a batch.

use super::applying::Applying;
use super::snap::Snap;

impl Applying {
    /// The state of the writer a batch changes, kept so it can be put back when the batch is dropped.
    pub(super) fn snap(&self) -> Snap {
        Snap { last: self.last.clone(), tip: self.tip.clone(),ticker: self.ticker.clone(), attempts: self.attempts.clone(), timed: self.timed.clone() }
    }

    /// The state a batch began from, put back.
    pub(super) fn rewind(&mut self, snap: Snap) {
        self.last = snap.last;
        self.tip = snap.tip;
        self.ticker = snap.ticker;
        // The attempts the batch counted are counted again when its commands are decided again, and so are the kinds the batch
        // declared and the acts it started for them.
        self.attempts = snap.attempts;
        self.timed = snap.timed;
        // The committed batches were released before a rewind (`finish`), so every erasure still waiting is of a batch that did not
        // commit: its acts are decided again, and an act that applies then waits again.
        self.erasing.clear();
    }
}
