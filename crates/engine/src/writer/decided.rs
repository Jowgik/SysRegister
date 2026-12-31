//! What an act's transaction came to.

use super::granted_act::GrantedAct;
use crate::declaration::fact::CheckedFact;
use crate::grant::Decision;
use crate::kind_rules::kinds::{JudgedUnder, WallKinds};
use crate::timed::Timed;
use record::state::VersionRow;
use transaction::Transaction;

/// What the act's transaction came to before the act is begun: the plan of an applied transaction, every row it writes, with
/// the facts its action and its node state, or the transaction a rule's refusal records, which moves nothing, changes no unit
/// and whose action and node state no fact: a refused act has no case that holds a fact for its node.
#[derive(Debug, Clone)]
pub enum Decided {
    /// The plan, its transaction applied, judged and within its grants, with its action's facts (`GrantedAct`), the facts its node states and
    /// the gate's decision it was planned under, the kinds the wall holds once it applies when it carries a kind version (a `Carried`, made only through its doors), and the
    /// trigger kinds the wall holds once it applies: a trigger kind's version the act moves to judged by `Timed::moved_under`.
    /// The last part is the act's erasures, each held to the facts the kinds in force mark sensitive (ADR 0012 step 2).
    Applied(GrantedAct, Vec<CheckedFact>, Decision, Carries, Timed, Vec<crate::keys::SensitiveErasure>),
    /// The refused transaction and the gate's decision for the act.
    Refused(Transaction<crate::cause::Cause, base::mark::Lent>, Decision),
}

/// The kinds the wall holds once an act applies, when its action carries a kind version or takes a step of a kind's end, or that it does
/// neither.
#[derive(Debug, Clone)]
pub enum Carries {
    /// The kinds the carried version puts in force, or the step of a kind's end leaves.
    Kinds(WallKinds),
    /// The action carries no kind version and ends no kind: the wall's kinds stay as they are.
    Nothing,
}

impl Carries {
    /// The kinds the act is judged under, those the wall holds once it applies: those the carried version puts in force, which are not
    /// yet the memory's, or `standing`, those the memory holds in force now. Which of the two is kept with them, since the memory's counts
    /// are kept under its own alone (`Memory::heads_in`).
    pub(super) const fn judged_under<'a>(&'a self, standing: &'a WallKinds) -> JudgedUnder<'a> {
        match self {
            Self::Kinds(after) => JudgedUnder::Other(after),
            Self::Nothing => JudgedUnder::InForce(standing),
        }
    }
}

impl Decided {
    /// The versions the act's transaction made: none for a refused one.
    pub(super) fn versions(&self) -> &[VersionRow] {
        match self {
            Self::Applied(granted, _stated, _decision, _carried, _timed, _erasing) => granted.rows().versions(),
            Self::Refused(_transaction, _decision) => &[],
        }
    }
}
