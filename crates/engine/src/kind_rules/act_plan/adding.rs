//! Adds each part of an act to its plan.

use crate::command::Realized;
use crate::kind_rules::act_plan::acting::Acting;
use crate::kind_rules::act_plan::block::Block;
use crate::kind_rules::act_plan::declarer::Declarer;
use crate::kind_rules::act_plan::entrance::Entrance;
use crate::kind_rules::act_plan::landed::Landed;
use crate::kind_rules::act_plan::moved::Moved;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::signed::Signed;
use crate::kind_rules::act_plan::stating::Stating;
use crate::kind_rules::kinds::Held;
use base::fact::FactValue;
use base::id::Uuid;
use record::start::Under;
use std::collections::{BTreeMap, BTreeSet};

impl ActPlan {
    /// The plan with the facts its action and its transaction state, and the transaction kind it names, each held to its kind by the
    /// one door `Held::checks` (the judge's `owned`).
    #[must_use]
    pub fn stating(mut self, action: Vec<Uuid>, transaction: Vec<Uuid>, under: Realized<Under>) -> Self {
        self.action_stated = action;
        self.transaction_stated = transaction;
        self.transaction_under = under;
        self
    }

    /// The plan with the facts its trigger states and the trigger kind in force it is realized under (or the generic Trigger kind),
    /// each fact held to that kind by the judge's `owned`.
    #[must_use]
    pub fn triggered(mut self, attributes: Vec<Uuid>, kind: Realized<Held>) -> Self {
        self.trigger_stated = attributes;
        self.trigger_kind = kind;
        self
    }

    /// The plan with the unit `unit` touched, pinned to `pin`.
    #[must_use]
    pub fn unit(mut self, unit: Uuid, pin: Under) -> Self {
        let _before = self.units.insert(unit, pin);
        self
    }

    /// The plan with `unit` started by the act.
    #[must_use]
    pub fn began(mut self, unit: Uuid) -> Self {
        let _new = self.began.insert(unit);
        self
    }

    /// The plan with `unit` moving from the state `from` to the state `to`.
    #[must_use]
    pub fn step(mut self, unit: Uuid, from: &str, to: &str) -> Self {
        self.steps.push(Moved { unit, from: from.to_owned(), to: to.to_owned() });
        self
    }

    /// The plan with a leg of `minor` in `measure` landing on `unit`.
    #[must_use]
    pub fn leg(mut self, unit: Uuid, measure: Uuid, minor: i64) -> Self {
        self.legs.push(Landed { unit, measure, minor });
        self
    }

    /// The plan with the nodes of a membership kind as they stand after the act.
    #[must_use]
    pub fn block(mut self, block: Block) -> Self {
        self.blocks.push(block);
        self
    }

    /// The plan with the facts `unit` states after the act, each stated by the act: what the checks its kind owns read.
    #[must_use]
    pub fn facts(self, unit: Uuid, facts: BTreeMap<Uuid, FactValue>) -> Self {
        let asserted = facts.keys().copied().collect();
        self.unit_states(unit, facts, asserted)
    }

    /// The plan with `unit`, a unit of the kind named `kind` the act does not touch, holding `facts` before the act: a peer of the
    /// kind's own mark the uniqueness check reads in a plan a test builds by hand.
    #[must_use]
    pub fn holding(mut self, kind: &str, unit: Uuid, facts: BTreeMap<Uuid, FactValue>) -> Self {
        match self.peers.entry(Declarer::Kind(kind.to_owned())) {
            std::collections::btree_map::Entry::Occupied(mut units) => {
                let _was = units.get_mut().insert(unit, facts);
            }
            std::collections::btree_map::Entry::Vacant(first) => {
                let _peer = first.insert(BTreeMap::from([(unit, facts)]));
            }
        }
        self
    }

    /// The plan with the facts `unit` states after the act, `after`, and the attributes the act itself states of it, `asserted`,
    /// added to those an earlier part of the act stated.
    pub(super) fn unit_states(mut self, unit: Uuid, after: BTreeMap<Uuid, FactValue>, asserted: BTreeSet<Uuid>) -> Self {
        match self.facts.entry(unit) {
            std::collections::btree_map::Entry::Vacant(first) => {
                let _stating = first.insert(Stating { after, asserted });
            }
            std::collections::btree_map::Entry::Occupied(mut earlier) => {
                let stating = earlier.get_mut();
                stating.after = after;
                stating.asserted.extend(asserted);
            }
        }
        self
    }

    /// The plan about to change `unit`: of a unit the act starts, the facts its start gave are kept once, before the first change of it,
    /// for its kind to begin it by. Any other unit has none.
    pub(super) fn continuing(mut self, unit: Uuid) -> Self {
        if self.began.contains(&unit)
            && let Some(stating) = self.facts.get(&unit)
            && let std::collections::btree_map::Entry::Vacant(first) = self.begun.entry(unit)
        {
            let _begun = first.insert(stating.after.clone());
        }
        self
    }

    /// The plan of an act that calls the operation kind `pin` names, at `time`.
    #[must_use]
    pub fn calls(mut self, pin: Under, time: i64) -> Self {
        self.entrance = Entrance::Calling(pin);
        self.time = time;
        self
    }

    /// The plan of an act whose call reaches the operation kinds `below` names through the kind it calls (ADR 0018), each held to its own
    /// time guards as the kind called is.
    #[must_use]
    pub fn nesting(mut self, below: Vec<Under>) -> Self {
        self.below = below;
        self
    }

    /// The plan of the wall's founding act: an operation of the engine's own, so it enters no kind by a primitive act. A plan that
    /// calls an operation kind already enters by an operation and keeps its call.
    #[must_use]
    pub fn founded(mut self) -> Self {
        self.entrance = match self.entrance {
            Entrance::Primitive | Entrance::Founding => Entrance::Founding,
            Entrance::Calling(pin) => Entrance::Calling(pin),
        };
        self
    }

    /// The plan of an act at `time`.
    #[must_use]
    pub const fn at(mut self, time: i64) -> Self {
        self.time = time;
        self
    }


    /// The plan of an act with the reason and effects `acting` names.
    #[must_use]
    pub fn acting_as(mut self, acting: Acting) -> Self {
        self.acting = acting;
        self
    }

    /// The plan of an act signed by `agent`: the one agent a rule that reads who acts is given.
    #[must_use]
    pub const fn by(mut self, agent: Uuid) -> Self {
        self.acting.signed = Signed::By(agent);
        self
    }
}
