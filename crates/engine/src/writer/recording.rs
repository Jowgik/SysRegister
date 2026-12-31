//! Whether a refused move's units are recorded with it.

use crate::outcome::{Named, Outcome};
use crate::refusal::Refusal;

/// Whether the units a refused move names are recorded with its refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recording {
    /// They are: every refusal the writer decides on the database's clock.
    Units,
    /// They are not: the act replays a refusal recorded before its units were, whose rows a replay makes as they were stored
    /// (design.md section 9: "It reproduces each act's sealed rows as stored").
    Unrecorded,
}

impl Recording {
    /// How the act of `outcome`, an outcome of an earlier record, was recorded.
    fn of(outcome: &Outcome) -> Self {
        match outcome {
            Outcome::Refused(done) => Self::of_refusal(done.named()),
            Outcome::Applied(_) | Outcome::Repeated(_) | Outcome::Unproven(_) => Self::Units,
        }
    }

    /// How a refusal that names `named` was recorded.
    const fn of_refusal(named: &Named) -> Self {
        match named {
            Named::Unrecorded => Self::Unrecorded,
            Named::Units(_) | Named::Nothing => Self::Units,
        }
    }
}

/// What a replay gives the writer of one act of an earlier record: its time, and whether the units it names were recorded with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replayed {
    pub(super) time: i64,
    pub(super) recording: Recording,
}

impl Replayed {
    /// What a replay takes from `outcome`.
    ///
    /// # Errors
    /// `ReplayOfUnproven` for an unproven trigger, which has no transaction and no time.
    pub(super) fn of(outcome: &Outcome) -> Result<Self, Refusal> {
        Ok(Self { time: outcome.time()?, recording: Recording::of(outcome) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cause::Cause;
    use crate::kind_rules::refusal::Rule;
    use support::failure::{Failure, same};

    /// A refused move whose record holds no unit is replayed without them, so the determinism check makes its rows as they were stored.
    #[test]
    fn a_refusal_recorded_before_its_units_were_is_replayed_without_them() -> Result<(), Failure> {
        let moved = Named::of(&Cause::Kind(Rule::MoveBreaksUnit), Vec::new());
        same("a move whose record holds no unit", &Recording::of_refusal(&moved), &Recording::Unrecorded)?;
        let other = Named::of(&Cause::Kind(Rule::UnitWithoutKind), Vec::new());
        same("a refusal of another cause", &Recording::of_refusal(&other), &Recording::Units)
    }
}
