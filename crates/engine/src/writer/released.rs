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
            match &heard.outcome {
                Ok(Outcome::Applied(applied)) => self.unerased.extend(self.erasing.remove(&applied.transaction())),
                // An act that was not applied erases nothing, and a refusal is its caller's own answer, given with the others below.
                Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => {}
            }
        }
        self.heard.extend(committed);
    }
}
