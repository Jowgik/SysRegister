//! Runs the checks each kind owns on what the act does to it.

use crate::command::Realized;
use crate::kind_rules::act_plan::{ActPlan, Entrance};
use crate::kind_rules::kinds::{Began, HeldKind, Stating, Subject, WallKinds};
use crate::kind_rules::refusal::Rule;

impl WallKinds {
    /// The checks each kind owns, for every unit the act starts or changes, for the operation the act calls and for every node of each
    /// membership kind the act touches: the one door `Held::checks`, called alike for every kind, so the judge adds no check of its own
    /// to any kind. A unit the act starts or changes, a path's two units among them, runs its kind's checks with the facts it states
    /// after the act and the act it is part of, and one pinned to no kind is refused `UnitWithoutKind`; the operation called runs its
    /// time guards against the act's time, once for each unit the act touches, or once with no unit's facts when it touches none; the
    /// nodes of each membership kind run the kind's checks as they stand after the act.
    pub(super) fn owned(&self, act: &ActPlan) -> Result<(), Rule> {
        for (unit, facts, began) in act.stated() {
            let pin = act.pin_of(unit).ok_or(Rule::UnitWithoutKind)?;
            self.resolved(pin)?.checks(&Subject::Unit { unit, facts, began, acting: act.acting() }, act.time())?;
        }
        if let Entrance::Calling(named) = act.entrance() {
            // The kind the act calls, then each its call reaches: a kind called by another keeps its own time guards.
            for pin in std::iter::once(named).chain(act.below()) {
                let called = self.resolved(pin)?;
                let mut touched = act.stated().peekable();
                if touched.peek().is_none() {
                    called.checks(&Subject::NoUnit, act.time())?;
                }
                for (unit, facts, _began) in touched {
                    called.checks(&Subject::Unit { unit, facts, began: Began::Changed, acting: act.acting() }, act.time())?;
                }
            }
        }
        for block in act.blocks() {
            self.resolved(block.pin())?.checks(&Subject::Nodes(block), act.time())?;
        }
        // The facts the action and the transaction state, through the same door: the operation kind the act calls and the transaction kind
        // it names. An act that calls none or names none is under the generic kind of its atom, shipped in the crates
        // (`unit::records::Generic`), which names no attribute (founder-rulings.md, 2026-11-19, "make engine strict."): its facts
        // are held there by the door's own `Stating::checks`, so a fact it states is refused `AttributeNotInKind` and no kind's
        // `describes` is called from the judge.
        let calling = match act.entrance() {
            Entrance::Calling(pin) => Realized::Kind(pin),
            Entrance::Primitive | Entrance::Founding => Realized::Generic,
        };
        for (stating, under, attributes) in [(Stating::Action, calling, act.action_stated()), (Stating::Transaction, act.transaction_under(), act.transaction_stated())] {
            if attributes.is_empty() {
                continue;
            }
            match under {
                Realized::Kind(pin) => self.resolved(pin)?.checks(&Subject::Stated { stating, attributes }, act.time())?,
                Realized::Generic => stating.checks(attributes)?,
            }
        }
        // The act's effects against the transaction kind it names: no unit of the act is pinned to a transaction kind, so the act
        // itself meets that kind's one decision (`Transaction::decide`) here, through the same door `Held::checks`. An act that
        // names no transaction kind is under the generic Transaction kind, which names no effect and so allows every one.
        match act.transaction_under() {
            Realized::Kind(under) => self.resolved(under)?.checks(&Subject::Effects { acting: act.acting() }, act.time())?,
            Realized::Generic => {}
        }
        // The facts the trigger states, held to the trigger kind the command names, in force, with the refusal the action's and the
        // transaction's facts get; a trigger that names none is under the generic Trigger kind, which names no attribute.
        if !act.trigger_stated().is_empty() {
            match act.trigger_kind() {
                Realized::Kind(held) => held.checks(&Subject::Stated { stating: Stating::Trigger, attributes: act.trigger_stated() }, act.time())?,
                Realized::Generic => Stating::Trigger.checks(act.trigger_stated())?,
            }
        }
        Ok(())
    }
}
