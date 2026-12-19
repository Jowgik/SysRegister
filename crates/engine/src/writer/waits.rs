//! How long the writer waits for a command before it acts on its own.

use super::applying::Applying;
use super::looking::Looking;
use super::timer::Left;
use std::time::Duration;

/// How long a writer that holds a scheduled kind waits for a command before it looks at the wall's clock for a due time.
const TICK: Duration = Duration::from_millis(100);

/// How long the writer waits for a command before it acts on its own (`Applying::waits`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wait {
    /// This long, then it writes the attempts or looks at the clock.
    For(Duration),
    /// Until a command comes: a writer on the hand clock that holds no scheduled kind.
    #[cfg(feature = "hand-clock")]
    Until,
}

impl Applying {
    /// How long the writer waits for a command before it acts on its own: the rest of the attempts minute, or the tick when the
    /// wall holds a scheduled kind and the writer is on the database's clock; `Until` a command comes for a writer that waits for
    /// nothing else.
    pub(super) fn waits(&self) -> Wait {
        match (self.timer.left(), self.looks()) {
            (Left::Running(left), Looking::ForDue) => Wait::For(left.min(TICK)),
            (Left::Running(left), Looking::Not) => Wait::For(left),
            (Left::Ended, Looking::ForDue | Looking::Not) => Wait::For(Duration::ZERO),
            // A wall on the hand clock has no minute to wait for, and still looks at its clock for due times.
            #[cfg(feature = "hand-clock")]
            (Left::ByHand, Looking::ForDue) => Wait::For(TICK),
            #[cfg(feature = "hand-clock")]
            (Left::ByHand, Looking::Not) => Wait::Until,
        }
    }
}
