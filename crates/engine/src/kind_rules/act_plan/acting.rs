//! Holds the act a unit is part of, as a kind reads it.

use crate::kind_rules::act_plan::signed::Signed;
use crate::kind_rules::act_plan::told::Told;
use base::id::Uuid;
use operators::rule::{Balance, Earlier};
use std::collections::{BTreeMap, BTreeSet};
use unit::transactions::Effect;

/// The act a unit is part of, as a kind reads it: the act's reason and the effects its parts have, the agent that signs it and, for
/// each unit it starts or changes, what memory holds of who asserted its facts and what it holds (`Told`). The one owner of the act's
/// agent: a plan no one signed (`ActPlan::by` not called) gives a rule that asks for the agent no agent, and the rule is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acting {
    reason: String,
    effects: Vec<Effect>,
    pub(super) signed: Signed,
    pub(super) told: BTreeMap<Uuid, Told>,
}

impl Acting {
    /// An act with `reason` whose parts have `effects`, signed by no agent and telling nothing of any unit.
    #[must_use]
    pub fn of(reason: &str, effects: &[Effect]) -> Self {
        Self { reason: reason.to_owned(), effects: effects.to_vec(), signed: Signed::Nobody, told: BTreeMap::new() }
    }

    /// The data step of a move, signed by `agent`, as it reaches `unit`: the attributes it asserts, `stated`, who asserted each fact the
    /// unit held before it, `earlier`, and what the unit holds, `balances`, so a rule that reads who acts, what the act states or a
    /// holding is judged with the act that brings the unit to the version.
    #[must_use]
    pub fn stepping(agent: Uuid, unit: Uuid, stated: BTreeSet<Uuid>, earlier: Vec<Earlier>, balances: Vec<Balance>) -> Self {
        let told = BTreeMap::from([(unit, Told { stated, earlier, balances })]);
        Self { reason: String::new(), effects: Vec::new(), signed: Signed::By(agent), told }
    }

    /// The act signed by `agent`.
    #[must_use]
    pub const fn by(mut self, agent: Uuid) -> Self {
        self.signed = Signed::By(agent);
        self
    }

    /// The act's reason.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// The effects of the act's parts: one for each kind of part the act has.
    #[must_use]
    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }
}
