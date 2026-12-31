//! Is a repeated refusal.

use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use engine::cause::Cause;
use engine::words::Said;

/// A repeated refusal: the engine's cause, and the transaction that first refused the same ask, which the repeat names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repeat {
    cause: Cause,
    first: Uuid,
}

impl Repeat {
    /// The repeat of the ask `first` refused for `cause`.
    #[must_use]
    pub const fn new(cause: Cause, first: Uuid) -> Self {
        Self { cause, first }
    }

    /// The engine's cause.
    #[must_use]
    pub fn cause(&self) -> Cause {
        self.cause.clone()
    }

    /// The transaction that first refused the ask.
    #[must_use]
    pub const fn first(&self) -> Uuid {
        self.first
    }

    /// The cause's code: a repeat shows the code of the refusal it repeats.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.cause.code()
    }

    /// The cause's class: a repeat is answered under the class of the refusal it repeats.
    #[must_use]
    pub const fn class(&self) -> base::RefusalClass {
        self.cause.class()
    }

    /// The cause's words: a repeat says what the refusal it repeats says.
    #[must_use]
    pub const fn words(&self) -> Said {
        self.cause.words()
    }

    /// The cause's number.
    #[must_use]
    pub const fn number(&self) -> i64 {
        self.cause.number()
    }
}

/// A repeat's pass path is its cause's; it carries the transaction it repeats, which no path and number make, so it is not
/// read back, as a refusal that carries data is not (`base::coded!`).
impl base::Passed for Repeat {
    fn passage(&self) -> Vec<i64> {
        base::Passed::passage(&self.cause)
    }

    fn from_passage(_passage: &[i64], _number: i64) -> Result<Self, UnitRefusal> {
        Err(UnitRefusal::CodeUnknown)
    }
}
