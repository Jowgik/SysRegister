//! Takes the answers of the batches that committed.

use super::applying::Applying;
use crate::outcome::Outcome;

impl Applying {
    /// The answers of the batches at the front that committed, taken from the pipe, and the erasures of their applied acts moved to
    /// those whose keys are to be destroyed (`destroy_committed`).
    pub(super) fn released(&mut self) {
        let mut committed = Vec::new();
        self.pipe.release(&mut committed);
        for heard in &committed {
            if let Ok(Outcome::Applied(applied)) = &heard.outcome
                && let Some(act) = self.erasing.remove(&applied.transaction())
            {
                self.unerased.push(act);
            }
        }
        self.heard.extend(committed);
    }
}
