//! An act the kinds judged.

use super::decided::Carries;
use crate::cause::Cause;
use crate::command::Content;
use crate::kind_rules::act_plan::ActPlan;
use crate::memory::Memory;
use crate::plan::Plan;

/// An applied act's rows with the act as the judge read it, once the kinds in force after it have judged it: made only by `of`, so
/// rows no kind judged are never held to a grant, and so never written.
#[derive(Debug)]
pub struct JudgedAct {
    rows: Plan,
    act: ActPlan,
}

impl JudgedAct {
    /// The act `act` of the content `content`, whose rows are `rows`, judged by the kinds the wall holds once it applies: those
    /// `carried` puts in force, or those `memory` holds now.
    ///
    /// # Errors
    /// The cause of the first rule the act breaks: a rule of a kind, or a mod a start carries.
    pub(super) fn of(rows: Plan, act: ActPlan, content: &Content, carried: &Carries, memory: &Memory) -> Result<Self, Cause> {
        let kinds = carried.judged_under(memory.kinds()).kinds();
        // A move that carries a data step has its steps judged by the version the wall leaves or the one it moves to
        // (`judge_moving`); any other act is judged by the kinds the wall holds once it applies.
        match carried {
            Carries::Kinds(after) if !content.changes().is_empty() => after.judge_moving(memory.kinds(), &act),
            Carries::Kinds(_) | Carries::Nothing => kinds.judge(&act),
        }?;
        // A unit's mod of its kind, carried in its kind property (founder-rulings.md, 2026-11-19, "do A"), is judged against the
        // version in force of the kind it names, by that kind's own class, before the start that holds it is written.
        for starting in content.starts() {
            let _judged = kinds.carried_mod(starting.unit(), starting.kind(), memory).map_err(Cause::Kind)?;
        }
        Ok(Self { rows, act })
    }

    /// The act as the judge read it.
    pub(super) const fn act(&self) -> &ActPlan {
        &self.act
    }

    /// The act's rows, taken.
    pub(super) fn into_rows(self) -> Plan {
        self.rows
    }
}
