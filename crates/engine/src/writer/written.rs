//! What a command left behind.

use crate::outcome::Outcome;
use crate::sealing::Commit;

/// What a command left behind: nothing (its trigger was not proven, or its key repeats an ask already recorded), or rows,
/// with the commit its rows are sealed in, and the time of the act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Written {
    /// Nothing was written.
    Nothing(Outcome),
    /// Rows were written and are to be sealed at the batch's end under the batch's root, one commit for the act.
    Rows {
        /// What came of the act.
        outcome: Outcome,
        /// The commit of the act.
        commit: Commit,
        /// The time of the act.
        last: i64,
    },
}
