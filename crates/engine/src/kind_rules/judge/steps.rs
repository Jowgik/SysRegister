//! Holds each state step of an act to a step a kind names.

use crate::kind_rules::act_plan::ActPlan;
use crate::kind_rules::judge::stepping::Stepping;
use crate::kind_rules::kinds::{HeldKind, WallKinds};
use crate::kind_rules::refusal::Rule;

impl WallKinds {
    /// The state steps of the act, each one a kind names: the kind the wall holds, or, for a move's data step (`Stepping::Between`), the
    /// version the wall leaves or the version it moves to, since the data step brings units out of a state the version moved to drops.
    pub(super) fn steps(&self, act: &ActPlan, stepping: &Stepping<'_>) -> Result<(), Rule> {
        for step in act.steps() {
            let pin = act.pin_of(step.unit()).ok_or(Rule::UnitWithoutKind)?;
            let named = self.resolved(pin)?.step(step.from(), step.to());
            match stepping {
                Stepping::Held => named?,
                Stepping::Between(left) => {
                    if left.resolved(pin)?.step(step.from(), step.to()).is_err() {
                        named?;
                    }
                }
            }
        }
        Ok(())
    }
}
