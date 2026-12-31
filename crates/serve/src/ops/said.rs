//! The words a refused act is shown by, as the refusal's own unit says them.

use base::words::Said;

/// What a refusal says to a developer, as an answer shows it: both parts, or neither when the unit that owns the code writes no words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaidWords {
    /// What the refusal says; none for a code whose unit writes none.
    pub(crate) says: Option<String>,
    /// The next step; none for a code whose unit writes none.
    pub(crate) next: Option<String>,
}

impl SaidWords {
    /// The words `said` holds, as the unit that owns the code writes them (`Cause::words`).
    pub(crate) fn of(said: &Said) -> Self {
        match said {
            Said::Own(words) => Self { says: Some(String::from(words.says())), next: Some(String::from(words.next())) },
            Said::Unsaid => Self::none(),
        }
    }

    /// No words: an applied act refuses nothing, so nothing is said of it.
    pub(crate) const fn none() -> Self {
        Self { says: None, next: None }
    }
}
