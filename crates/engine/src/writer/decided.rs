//! What an act's transaction came to.

use crate::declaration::fact::{CheckedFact, CheckedFacts};
use crate::grant::Decision;
use crate::plan::Plan;
use crate::timed::Timed;
use record::state::VersionRow;
use transaction::Transaction;

/// What the act's transaction came to before the act is begun: the plan of an applied transaction, every row it writes, with
/// the facts its action and its node state, or the transaction a rule's refusal records, which moves nothing, changes no unit
/// and whose action and node state no fact: a refused act has no case that holds a fact for its node.
#[derive(Debug, Clone)]
pub enum Decided {
    /// The plan, its transaction applied, its action's facts, the facts its node states and the gate's decision it was planned
    /// under, the kinds the wall holds once it applies when it carries a kind version (a `Carried`, made only through its doors), and the
    /// trigger kinds the wall holds once it applies: a trigger kind's version the act moves to judged by `Timed::moved_under`.
    /// The last part is the act's erasures, each held to the facts the kinds in force mark sensitive (ADR 0012 step 2).
    Applied(Box<Plan>, CheckedFacts, Vec<CheckedFact>, Decision, Carries, Timed, Vec<crate::keys::SensitiveErasure>),
    /// The refused transaction and the gate's decision for the act.
    Refused(Transaction<crate::cause::Cause, base::mark::Lent>, Decision),
}

/// The kinds the wall holds once an act applies, when its action carries a kind version, or that it carries none.
#[derive(Debug, Clone)]
pub enum Carries {
    /// The kinds the carried version puts in force.
    Kinds(crate::kind_rules::kinds::WallKinds),
    /// The action carries no kind version: the wall's kinds stay as they are.
    Nothing,
}

impl Decided {
    /// The versions the act's transaction made: none for a refused one.
    pub(super) fn versions(&self) -> &[VersionRow] {
        match self {
            Self::Applied(plan, _facts, _stated, _decision, _carried, _timed, _erasing) => plan.versions(),
            Self::Refused(_transaction, _decision) => &[],
        }
    }
}
