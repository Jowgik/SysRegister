//! What one check of a run came to.

use crate::ops::CheckAnswer;

/// What one check came to, each case with the words that say why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checked {
    /// It held.
    Passed(String),
    /// It did not hold, or could not be measured.
    Failed(String),
}

impl Checked {
    /// The check numbered `number` as the run answers it.
    pub(super) fn answer(self, number: i64) -> CheckAnswer {
        match self {
            Self::Passed(words) => CheckAnswer { number, outcome: String::from("passed"), words },
            Self::Failed(words) => CheckAnswer { number, outcome: String::from("failed"), words },
        }
    }
}
