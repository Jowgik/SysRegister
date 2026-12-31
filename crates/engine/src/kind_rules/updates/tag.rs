//! The one closed set of the tags an update of a wall's kinds carries.

use crate::kind_rules::carried::{Act, Restores};
use crate::kind_rules::ending::EndStep;

/// What an update of a wall's kinds is: the one closed set of tags (design.md 4.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateTag {
    /// The project declares a version of a kind.
    Declared,
    /// The wall moves to a version.
    Moved,
    /// The wall moves to a version by an act whose data step brings units to it.
    DataStep,
    /// The wall deprecates a kind.
    Deprecated,
    /// The wall moves the end of a deprecated kind.
    EndMoved,
    /// The kind's end came.
    Retired,
    /// The wall puts a deprecated kind back in force.
    Kept,
    /// The project declares an earlier version's body as the next version, or the wall moves to that version.
    Rollback,
}

/// Whether an act that moves a wall to a version changes units beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stepped {
    /// It changes units: the act carries a data step.
    Units,
    /// It changes none.
    Nothing,
}

impl UpdateTag {
    /// The tag's word, as the routes show it.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Declared => "declared",
            Self::Moved => "moved",
            Self::DataStep => "data_step",
            Self::Deprecated => "deprecated",
            Self::EndMoved => "end_moved",
            Self::Retired => "retired",
            Self::Kept => "kept",
            Self::Rollback => "rollback",
        }
    }

    /// The tag of an act that carries a version by `act`, restoring `restores`, with the data step `stepped`.
    pub(super) const fn of_version(act: &Act, restores: &Restores, stepped: &Stepped) -> Self {
        match (restores, act, stepped) {
            (Restores::Version(_), Act::Declared | Act::Moved, Stepped::Units | Stepped::Nothing) => Self::Rollback,
            (Restores::Nothing, Act::Declared, Stepped::Units | Stepped::Nothing) => Self::Declared,
            (Restores::Nothing, Act::Moved, Stepped::Units) => Self::DataStep,
            (Restores::Nothing, Act::Moved, Stepped::Nothing) => Self::Moved,
        }
    }

    /// The tag of an act that takes the step `step` of a kind's end.
    pub(super) const fn of_step(step: &EndStep) -> Self {
        match step {
            EndStep::Deprecated => Self::Deprecated,
            EndStep::EndsAt(_) => Self::EndMoved,
            EndStep::Kept => Self::Kept,
        }
    }
}
