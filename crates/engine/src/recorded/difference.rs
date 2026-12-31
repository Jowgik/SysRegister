//! What a re-run or a recovery found other than what is stored.

use crate::outcome::Outcome;
use crate::recorded::unkept::Unkept;
use crate::refusal::Refusal;
use base::id::Uuid;

/// What a re-run or a recovery found other than what is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Difference {
    /// The act has no stored command.
    CommandMissing,
    /// The stored command cannot be read back.
    Unreadable(Refusal),
    /// The re-run answered the command otherwise than by an act.
    Answered(Outcome),
    /// The re-run made no act at this place of the sequence.
    NoAct,
    /// The block's head differs: some row or leaf the act made is not the one stored.
    Block {
        /// The head stored.
        stored: [u8; 32],
        /// The head the re-run made.
        made: [u8; 32],
    },
    /// The wall's tree changed along another path.
    Path {
        /// The nodes stored.
        stored: Vec<(i64, u128, [u8; 32])>,
        /// The nodes made.
        made: Vec<(i64, u128, [u8; 32])>,
    },
    /// The refusal names other units: the rows' leaves differ, in the order of their lines.
    Units {
        /// The leaves of the rows stored.
        stored: Vec<[u8; 32]>,
        /// The leaves of the rows the re-run made.
        made: Vec<[u8; 32]>,
    },
    /// The block of the wall's log of refusal units differs: the head of the one that seals the refusal, none where the log has no block
    /// of it.
    UnitsSeal {
        /// The head stored.
        stored: Option<[u8; 32]>,
        /// The head the re-run made.
        made: Option<[u8; 32]>,
    },
    /// A unit's version has another leaf.
    Version {
        /// The unit.
        unit: Uuid,
        /// The leaf stored.
        stored: [u8; 32],
        /// The leaf the re-run made.
        made: [u8; 32],
    },
    /// The re-run made no version of a unit the stored act made one of.
    VersionMissing {
        /// The unit.
        unit: Uuid,
        /// The leaf stored.
        stored: [u8; 32],
    },
}

impl From<Unkept> for Difference {
    fn from(unkept: Unkept) -> Self {
        match unkept {
            Unkept::Missing => Self::CommandMissing,
            Unkept::Unreadable(refusal) => Self::Unreadable(refusal),
        }
    }
}
