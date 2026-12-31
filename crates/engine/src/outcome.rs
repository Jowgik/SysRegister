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
use crate::refusal_history::RefusalHistory;
use crate::refusal_units::RefusalUnitRow;
use crate::repeat::RepeatRow;
use transaction::Header;

pub mod named;

pub use named::Named;

/// Whether an outcome is the first answer to its ask or the replay of a recorded one. One typed shape for the outcome's
/// `first` marker: the first answer is `First`, a replay or repeated outcome is `Repeat`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum First {
    /// The act was decided now and its outcome recorded by it.
    First,
    /// The ask was answered from its record; nothing new was written.
    Repeat,
}

impl First {
    /// Whether this answer is the first of its ask.
    #[must_use]
    pub const fn is_first(&self) -> bool {
        match self {
            Self::First => true,
            Self::Repeat => false,
        }
    }

    /// Whether this answer is a replay or a repeat of its ask.
    #[must_use]
    pub const fn is_repeat(&self) -> bool {
        match self {
            Self::First => false,
            Self::Repeat => true,
        }
    }
}

/// A command applied: the transaction was written with its paths, and every unit it touched has its new version.
#[derive(Debug, Clone)]
pub struct Applied {
    transaction: Uuid,
    time: i64,
    leaf: [u8; 32],
    versions: Vec<VersionRow<Read>>,
    first: First,
}

/// Two applied outcomes are equal when they name the same transaction, time, leaf and versions; `first` marks the delivery, not
/// the outcome, so a retry compares equal to the first applied outcome it replays.
impl PartialEq for Applied {
    fn eq(&self, other: &Self) -> bool {
        self.transaction == other.transaction && self.time == other.time && self.leaf == other.leaf && self.versions == other.versions
    }
}

impl Eq for Applied {}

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

    /// Whether this applied outcome is the first answer to its ask or the replay of a recorded one.
    #[must_use]
    pub fn first(&self) -> First {
        self.first.clone()
    }

    /// Whether this applied outcome is the first answer to its ask (`false` for a replay).
    #[must_use]
    pub const fn is_first(&self) -> bool {
        self.first.is_first()
    }
}

/// A command refused by a rule of a unit: the refusal is written as a transaction with its cause, and nothing else is. A refused
/// move of a wall to a kind version also names every unit and node that blocks it (design.md 4.7: "the refusal names each one"), which
/// are written with it (`refusal_units`).
#[derive(Debug, Clone)]
pub struct Refused {
    transaction: Uuid,
    time: i64,
    leaf: [u8; 32],
    cause: Cause,
    named: Named,
    first: First,
}

/// Two refused outcomes are equal when they name the same transaction, time, leaf, cause and named units; `first` marks the
/// delivery, not the refusal, so a retry compares equal to the first refusal it replays.
impl PartialEq for Refused {
    fn eq(&self, other: &Self) -> bool {
        self.transaction == other.transaction && self.time == other.time && self.leaf == other.leaf && self.cause == other.cause && self.named == other.named
    }
}

impl Eq for Refused {}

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

    /// What the refusal names, as its record holds it: the first answer, every retry's, a restart's and a replay's are made from the same
    /// stored units, and none reads the wall again. An answer that leaves the engine is made from this, so a refusal whose record holds no
    /// units says so.
    #[must_use]
    pub const fn named(&self) -> &Named {
        &self.named
    }

    /// The units and nodes named, in the order of their ids: the list alone, which holds nothing for a refusal whose units were not
    /// recorded; `named` tells that apart.
    #[must_use]
    pub fn blockers(&self) -> Vec<Uuid> {
        self.named.suggestions().iter().map(Suggestion::unit).collect()
    }

    /// What each blocker of a refused move breaks and the change that brings it to the version moved to, one for each blocker, in the
    /// order of their ids (founder, 2026-11-27: "refusal without suggestion is worthless"): the list alone, as `blockers`.
    #[must_use]
    pub fn suggestions(&self) -> &[Suggestion] {
        self.named.suggestions()
    }

    /// Whether this refused outcome is the first answer to its ask or the replay of a recorded one.
    #[must_use]
    pub fn first(&self) -> First {
        self.first.clone()
    }

    /// Whether this refused outcome is the first answer to its ask (`false` for a replay).
    #[must_use]
    pub const fn is_first(&self) -> bool {
        self.first.is_first()
    }
}

/// A command refused as its agent's last refusal was, by the same operation and the same cause, with no applied act of the agent
/// between (Decided 2026-11-14b, A): the first refusal is recorded in full by its transaction (its one refusal act) and this one
/// by its one recorded attempt, a repeat row (B), never a second refusal act or a second attempt table. Its typed history keeps
/// the per-attempt count, first and last time and actor, and the first refusal's transaction it repeats. A repeated refusal of a
/// move names every unit and node that blocks its own ask as the wall stands when it is answered (`Memory::answered`); its row
/// holds none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repeated {
    trigger: Uuid,
    time: i64,
    cause: Cause,
    named: Named,
    history: RefusalHistory,
}

impl Repeated {
    /// This repeat with `suggestions` as what blocks its move.
    #[must_use]
    pub(crate) fn naming(self, suggestions: Vec<Suggestion>) -> Self {
        Self { named: Named::of(&self.cause, suggestions), ..self }
    }

    /// What the repeat names, as `Refused::named`.
    #[must_use]
    pub const fn named(&self) -> &Named {
        &self.named
    }

    /// The repeat's trigger: the key of its row.
    #[must_use]
    pub const fn trigger(&self) -> Uuid {
        self.trigger
    }

    /// The first refusal's transaction, the one this repeats.
    #[must_use]
    pub const fn first(&self) -> Uuid {
        self.history.first()
    }

    /// The time the writer set on this repeat row.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// The repeated refusal's history: its actor, per-attempt count, first and last time, and first refusal transaction.
    #[must_use]
    pub const fn history(&self) -> &RefusalHistory {
        &self.history
    }

    /// How many attempts this refusal has had, the first refusal counted.
    #[must_use]
    pub const fn count(&self) -> i64 {
        self.history.count()
    }

    /// The writer's time of the first refusal of this history.
    #[must_use]
    pub const fn first_time(&self) -> i64 {
        self.history.first_time()
    }

    /// The writer's time of the latest attempt of this history.
    #[must_use]
    pub const fn last_time(&self) -> i64 {
        self.history.last_time()
    }

    /// The agent that made the attempts.
    #[must_use]
    pub const fn actor(&self) -> Uuid {
        self.history.actor()
    }

    /// Why it was refused: the first refusal's cause.
    #[must_use]
    pub fn cause(&self) -> Cause {
        self.cause.clone()
    }

    /// The units and nodes that block the repeated move, in the order of their ids, as `Refused::blockers`.
    #[must_use]
    pub fn blockers(&self) -> Vec<Uuid> {
        self.named.suggestions().iter().map(Suggestion::unit).collect()
    }

    /// What each blocker breaks and the change that brings it to the version moved to, as `Refused::suggestions`.
    #[must_use]
    pub fn suggestions(&self) -> &[Suggestion] {
        self.named.suggestions()
    }

    /// A repeated outcome is never the first answer to its ask.
    #[must_use]
    pub const fn is_first(&self) -> bool {
        false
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
    pub(crate) fn applied<M, N>(header: &Header<Cause, M>, versions: &[VersionRow<N>]) -> Self {
        Self::Applied(Applied { transaction: header.id(), time: header.time(), leaf: header.leaf(), versions: versions.iter().map(VersionRow::kept).collect(), first: First::First })
    }

    /// A refused act's outcome, as its transaction's header records it, with the cause that refused it and `units`, the rows of the units
    /// it names.
    #[must_use]
    pub(crate) fn refused<M, N>(header: &Header<Cause, M>, cause: Cause, units: &[RefusalUnitRow<N>]) -> Self {
        let named = Named::recorded(&cause, units);
        Self::Refused(Refused { transaction: header.id(), time: header.time(), leaf: header.leaf(), cause, named, first: First::First })
    }

    /// The outcome a retry of an act's ask is answered with, as its record holds it: its transaction's header, with the
    /// versions the transaction made, in the order a commit seals them (`VersionRow::in_sealed_order`), when it applied, and with the
    /// units it names when it was refused. The writer keeps it from the act's own rows and `Memory::load` makes it from the rows the audit
    /// vouches for, by this one function, so a retry is answered the same before a reload and after it.
    #[must_use]
    pub(crate) fn recorded<M, N, U>(header: &Header<Cause, M>, versions: &[VersionRow<N>], units: &[RefusalUnitRow<U>]) -> Self {
        match header.outcome() {
            transaction::outcome::Outcome::<Cause>::Applied => {
                let mut kept: Vec<VersionRow<Read>> = versions.iter().map(VersionRow::kept).collect();
                VersionRow::<Read>::in_sealed_order(&mut kept);
                Self::Applied(Applied { transaction: header.id(), time: header.time(), leaf: header.leaf(), versions: kept, first: First::Repeat })
            }
            transaction::outcome::Outcome::<Cause>::Refused(cause) => {
                let named = Named::recorded(&cause, units);
                Self::Refused(Refused { transaction: header.id(), time: header.time(), leaf: header.leaf(), cause, named, first: First::Repeat })
            }
        }
    }

    /// A repeated refusal's outcome: its row's trigger, time and first refusal, with the first refusal's cause and its typed
    /// history. Its row holds no unit.
    #[must_use]
    pub(crate) fn repeated<M>(row: &RepeatRow<M>, cause: Cause, history: RefusalHistory) -> Self {
        let named = Named::of(&cause, Vec::new());
        Self::Repeated(Repeated { trigger: row.trigger(), time: row.time(), cause, named, history })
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

    /// Whether this outcome is the first answer to its ask (`First::First`), the replay or repeat of one (`First::Repeat`),
    /// or unproven, which recorded no outcome (`None`). A replay carries the same transaction and units with `First::Repeat`.
    #[must_use]
    pub fn first(&self) -> Option<First> {
        match self {
            Self::Applied(done) => Some(done.first.clone()),
            Self::Refused(done) => Some(done.first.clone()),
            Self::Repeated(_done) => Some(First::Repeat),
            Self::Unproven(_refusal) => None,
        }
    }

    /// Whether this outcome is the first answer to its ask: `Some(true)` on a first applied or refused outcome,
    /// `Some(false)` on a replay, a repeat or a repeated outcome, and `None` for an unproven trigger.
    #[must_use]
    pub fn is_first(&self) -> Option<bool> {
        self.first().as_ref().map(First::is_first)
    }
}

#[cfg(test)]
mod tests {
    use super::{Applied, First, Named, Outcome, Refused, Repeated};
    use crate::cause::Cause;
    use crate::refusal_history::RefusalHistory;
    use base::id::{self, Uuid};
    use support::failure::{Failure, same};
    use trigger::refusal::Refusal as TriggerRefusal;

    /// A replay carries the first outcome's transaction, time, leaf and versions with `First::Repeat`, compares equal to the first
    /// outcome, and tells its caller it is not first; an applied, refused, repeated and unproven outcome each answer `first`.
    #[test]
    fn correct_a_replay_keeps_the_first_outcome_and_carries_first_false() -> Result<(), Failure> {
        let tx: Uuid = id::issue();
        let leaf = [3_u8; 32];
        let first = Applied { transaction: tx, time: 9, leaf, versions: Vec::new(), first: First::First };
        let again = Applied { transaction: tx, time: 9, leaf, versions: Vec::new(), first: First::Repeat };
        same("the first applied outcome's marker", &first.first(), &First::First)?;
        same("the first applied outcome is first", &first.is_first(), &true)?;
        same("the replay's marker", &again.first(), &First::Repeat)?;
        same("the replay is not first", &again.is_first(), &false)?;
        same("the replay's transaction and versions", &(again.transaction(), again.versions()), &(first.transaction(), first.versions()))?;
        if again != first {
            return Err(Failure::unequal("the replay against the first applied outcome", &first, &again));
        }
        same("the first applied outcome is first", &Outcome::Applied(first.clone()).is_first(), &Some(true))?;
        same("the replay is not first", &Outcome::Applied(again).is_first(), &Some(false))?;
        let refusal = Refused { transaction: tx, time: 9, leaf, cause: Cause::Unit(base::refusal::Refusal::ClockWentBack), named: Named::Nothing, first: First::Repeat };
        same("a replayed refusal is not first", &Outcome::Refused(refusal).first(), &Some(First::Repeat))?;
        let actor = id::issue();
        let repeated = Repeated { trigger: id::issue(), time: 9, cause: Cause::Unit(base::refusal::Refusal::ClockWentBack), named: Named::Nothing, history: RefusalHistory::from_first(actor, id::issue(), 9) };
        same("a repeated outcome is not first", &Outcome::Repeated(repeated).first(), &Some(First::Repeat))?;
        same("an unproven trigger has no outcome marker", &Outcome::Unproven(TriggerRefusal::KeyUnknown).first(), &None)
    }
}
