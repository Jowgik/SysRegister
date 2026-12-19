//! Whether an earlier build may run beside a step.

use crate::refusal::Refusal;

/// Whether an earlier build may run on a database that holds this step and that build does not (docs/engine-architecture.md,
/// "the engine's own versions move by expand, migrate, contract, so the previous engine keeps working on the new schema").
/// A step is compatible unless it removes or tightens what an earlier build reads or writes. The verdict is the step's own
/// field and the recorded migration row carries it in a column of its own (`Compat::read`), never in the description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Compat {
    /// An earlier build runs beside this step: it adds a table, a column that may be absent, or an index.
    Compatible,
    /// An earlier build must not run once this step is applied: it removes or tightens something that build reads or writes.
    Breaking,
}

impl Compat {
    /// The word the recorded migration row carries for this verdict: the one source of the column's values and the one
    /// spelling `Compat::read` accepts.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Compatible => "compatible",
            Self::Breaking => "breaking",
        }
    }

    /// The verdict a recorded row carries, or the refusal that names the row: no verdict, or a word neither compatible nor
    /// breaking, is refused, never defaulted.
    ///
    /// # Errors
    /// `MigrationVerdict` naming the step whose recorded verdict is absent or unknown.
    pub(super) fn read(version: i64, recorded: Option<&str>) -> Result<Self, Refusal> {
        match recorded {
            Some(word) if word == Self::Compatible.word() => Ok(Self::Compatible),
            Some(word) if word == Self::Breaking.word() => Ok(Self::Breaking),
            Some(_unknown) => Err(Refusal::MigrationVerdict(version)),
            None => Err(Refusal::MigrationVerdict(version)),
        }
    }
}
