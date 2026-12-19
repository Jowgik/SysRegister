//! What caused a trigger that no key signs.

use super::by::By;
use crate::refusal::Refusal;
use base::time;
use record::start::Pinned;

/// What caused a trigger that carries no signature: the name of its kind, the version of the kind in force, and by what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caused {
    pub(super) kind: Pinned,
    pub(super) by: By,
}

impl Caused {
    /// A cause of kind `kind` at `version`, by `by`: the kind through its one parser (`record::start::Pinned::of`), a due time
    /// through the one parser of a time.
    ///
    /// # Errors
    /// The abstract unit's `TextHoldsNul`, `TextTooLong` or `TimeBeforeEpoch`; the record unit's `VersionBelowOne`.
    pub fn new(kind: &str, version: i64, by: By) -> Result<Self, Refusal> {
        match by {
            By::Time(due) | By::TimeOn { due, node: _ } => {
                let _checked = time::parse(due)?;
            }
            By::Act(_) | By::ActOn { .. } => {}
        }
        Ok(Self { kind: Pinned::of(kind, version)?, by })
    }

    /// The kind that caused the trigger, at the version in force when it did.
    #[must_use]
    pub const fn pinned(&self) -> &Pinned {
        &self.kind
    }

    /// The name of the kind that caused the trigger.
    #[must_use]
    pub fn kind(&self) -> &str {
        self.kind.name()
    }

    /// The version of the kind in force when it caused the trigger.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.kind.version()
    }

    /// By what it caused the trigger.
    #[must_use]
    pub fn by(&self) -> By {
        self.by.clone()
    }
}
