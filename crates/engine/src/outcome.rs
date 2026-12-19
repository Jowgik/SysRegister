//! The outcome a caller gets (founder-rulings.md#transaction, "a refusal is a transaction"): the command was applied, it was
//! refused and the refusal is recorded as a transaction that moved nothing, or its trigger was not proven and nothing is
//! held, since an attempt with no proven agent is not a transaction (founder-rulings.md#transaction, "1. is ok."). A failure
//! of the database or of the writer is not an outcome: it is the `Err` of `apply`, and it leaves nothing.

use record::state::VersionRow;
use base::mark::Read;
use crate::cause::Cause;
use crate::kind_rules::suggest::Suggestion;
use base::id::Uuid;
use trigger::refusal::Refusal as TriggerRefusal;
use crate::refusal::Refusal;
use crate::repeat::RepeatRow;
use transaction::Header;



/// A command applied: the transaction was written with its paths, and every unit it touched has its new version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    transaction: Uuid,
    time: i64,
    leaf: [u8; 32],
    versions: Vec<VersionRow<Read>>,
}

impl Applied {
    /// The transaction.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// The time the writer set.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// The transaction's leaf.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }

    /// The version each touched unit now has, in the order the command named them.
    #[must_use]
    pub fn versions(&self) -> &[VersionRow<Read>] {
        &self.versions
    }
}

/// A command refused by a rule of a unit: the refusal is written as a transaction with its cause, and nothing else is. A refused
/// move of a wall to a kind version also names every unit and node that blocks it (design.md 4.7: "the refusal names each one").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    transaction: Uuid,
    time: i64,
    leaf: [u8; 32],
    cause: Cause,
    suggestions: Vec<Suggestion>,
}

impl Refused {
    /// The transaction that records the refusal.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// The time the writer set.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// The transaction's leaf.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }

    /// Why it was refused, by the unit that owns the refusal.
    #[must_use]
    pub fn cause(&self) -> Cause {
        self.cause.clone()
    }

    /// The units and nodes a refused move names as its blockers, in the order of their ids: the answer of the move's own judgment,
    /// given with the outcome of the writer's turn that refused it. The record holds the cause and no names, so a refusal read back
    /// from it (a retry of the ask, a reload, a replay) names none: its blockers are asked of `Writer::blocking`.
    #[must_use]
    pub fn blockers(&self) -> Vec<Uuid> {
        self.suggestions.iter().map(Suggestion::unit).collect()
    }

    /// What each blocker of a refused move breaks and the change that brings it to the version moved to, one for each blocker, in the
    /// order of their ids (founder, 2026-11-27: "refusal without suggestion is worthless"). Like the blockers, the record holds none:
    /// a refusal read back from it names none.
    #[must_use]
    pub fn suggestions(&self) -> &[Suggestion] {
        &self.suggestions
    }
}

/// A command refused as its agent's last refusal was, by the same operation and the same cause, with no applied act of the agent
/// between (Decided 2026-11-14b, A): the refusal is recorded once, by the first refusal's transaction, and this one by its one
/// repeat row (B).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repeated {
    trigger: Uuid,
    first: Uuid,
    time: i64,
    cause: Cause,
}

impl Repeated {
    /// The repeat's trigger: the key of its row.
    #[must_use]
    pub const fn trigger(&self) -> Uuid {
        self.trigger
    }

    /// The first refusal's transaction, the one this repeats.
    #[must_use]
    pub const fn first(&self) -> Uuid {
        self.first
    }

    /// The time the writer set.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// Why it was refused: the first refusal's cause.
    #[must_use]
    pub fn cause(&self) -> Cause {
        self.cause.clone()
    }
}

/// What came of one command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// It changed what it says.
    Applied(Applied),
    /// It was refused and the refusal is recorded.
    Refused(Refused),
    /// It was refused as the agent's last refusal was, and recorded by its repeat row.
    Repeated(Repeated),
    /// Its trigger was not proven by the origin's keys at the writer's time: nothing is written.
    Unproven(TriggerRefusal),
}

impl Outcome {
    /// An applied act's outcome, as its transaction's header records it, with the versions the transaction made.
    #[must_use]
    pub(crate) fn applied<M, N>(header: &Header<crate::cause::Cause, M>, versions: Vec<VersionRow<N>>) -> Self {
        Self::Applied(Applied { transaction: header.id(), time: header.time(), leaf: header.leaf(), versions: versions.iter().map(VersionRow::kept).collect() })
    }

    /// A refused act's outcome, as its transaction's header records it, with the cause that refused it.
    #[must_use]
    pub(crate) fn refused<M>(header: &Header<crate::cause::Cause, M>, cause: Cause) -> Self {
        Self::Refused(Refused { transaction: header.id(), time: header.time(), leaf: header.leaf(), cause, suggestions: Vec::new() })
    }

    /// A refused move's outcome, as its transaction's header records it, with the cause and every unit and node that blocks the move.
    #[must_use]
    pub(crate) fn refused_naming<M>(header: &Header<crate::cause::Cause, M>, cause: Cause, suggestions: Vec<Suggestion>) -> Self {
        Self::Refused(Refused { transaction: header.id(), time: header.time(), leaf: header.leaf(), cause, suggestions })
    }

    /// The outcome a retry of an act's ask is answered with, as its record holds it: its transaction's header, with the
    /// versions the transaction made, in the order a commit seals them (`VersionRow::in_sealed_order`), when it applied. The
    /// writer keeps it from the act's own rows and `Memory::load` makes it from the rows the audit vouches for, by this one
    /// function, so a retry is answered the same before a reload and after it.
    #[must_use]
    pub(crate) fn recorded<M, N>(header: &Header<crate::cause::Cause, M>, versions: &[VersionRow<N>]) -> Self {
        match header.outcome() {
            transaction::outcome::Outcome::<crate::cause::Cause>::Applied => {
                let mut kept: Vec<VersionRow<Read>> = versions.iter().map(VersionRow::kept).collect();
                VersionRow::<Read>::in_sealed_order(&mut kept);
                Self::applied(header, kept)
            }
            transaction::outcome::Outcome::<crate::cause::Cause>::Refused(cause) => Self::refused(header, cause),
        }
    }

    /// A repeated refusal's outcome: its row's trigger, time and first refusal, with the first refusal's cause.
    #[must_use]
    pub(crate) const fn repeated<M>(row: &RepeatRow<M>, cause: Cause) -> Self {
        Self::Repeated(Repeated { trigger: row.trigger(), first: row.first(), time: row.time(), cause })
    }

    /// The time the writer set on the outcome's transaction: what a replay gives the next writer.
    ///
    /// # Errors
    /// `ReplayOfUnproven` for an unproven trigger, which has no transaction and no time.
    pub(crate) const fn time(&self) -> Result<i64, Refusal> {
        match self {
            Self::Applied(done) => Ok(done.time),
            Self::Refused(done) => Ok(done.time),
            Self::Repeated(done) => Ok(done.time),
            Self::Unproven(_refusal) => Err(Refusal::ReplayOfUnproven),
        }
    }
}
