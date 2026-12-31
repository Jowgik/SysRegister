//! An act judged against the scope of its grant.

use crate::cause::Cause;
use crate::command::content::Content;
use crate::grant::clause::Clause;
use crate::grant::refusal::ScopeRefusal;
use crate::grant::scope::Clauses;
use crate::kind_rules::act_plan::ActPlan;
use crate::kind_rules::refusal::Rule as KindRule;
use base::fact::Fact;
use operators::outcome::Outcome as Judged;
use operators::rule::{Context, Member};
use unit::refusal::Refusal as UnitKindRefusal;

impl Clauses {
    /// The act against every clause, in the order given: the first it goes beyond is the refusal.
    ///
    /// # Errors
    /// `Cause::Scope` with the `ScopeRefusal` of the first clause the act breaks; for the rule of a holds clause that cannot be read of a
    /// unit (a fact missing, a sum past the range), the operator's own refusal, whole, as the kinds carry it
    /// (`Cause::Kind(Rule::Unit(Operator))`), the cause it reads back as from the store. The units the act erases are held to a kind
    /// clause by `erased`, their starts as the wall holds them: a unit erased that the wall holds no start of is of no kind the clause
    /// names (ADR 0012 step 2).
    pub(crate) fn judge(&self, content: &Content, plan: &ActPlan, erased: &[record::start::Start<base::mark::Read>]) -> Result<(), Cause> {
        for clause in self.clauses() {
            match clause {
                Clause::Kind(name) => {
                    let unheld = content.erasures().iter().any(|erasure| !erased.iter().any(|start| start.unit() == erasure.unit()));
                    if unheld || plan.units().any(|(_unit, pin)| pin.name() != name) || erased.iter().any(|start| start.under().name() != name) {
                        return Err(Cause::Scope(ScopeRefusal::KindOutside));
                    }
                }
                Clause::Fields(attributes) => {
                    let started = content.starts().iter().flat_map(|starting| starting.facts().iter());
                    let changed = content.changes().iter().flat_map(|change| change.facts().iter());
                    let erasing = content.erasures().iter().flat_map(|erasure| erasure.facts().iter());
                    if started.chain(changed).any(|ask| !attributes.contains(&ask.attribute())) || erasing.into_iter().any(|fact| !attributes.contains(fact)) {
                        return Err(Cause::Scope(ScopeRefusal::FieldOutside));
                    }
                }
                Clause::Holds(rule) => {
                    let unread = |refused| Cause::Kind(KindRule::Unit(UnitKindRefusal::Operator(refused)));
                    for (unit, stated, _started) in plan.stated() {
                        let facts: Vec<Fact> = stated.iter().map(|(attribute, value)| Fact::of(*attribute, value.clone())).collect();
                        let judged_by = Context::of(unit, &facts, &Member::Absent, plan.time()).map_err(unread)?;
                        match rule.check(&judged_by).map_err(unread)? {
                            Judged::Holds => {}
                            // The rule was read and does not hold: the operator's refusal names the relation and is passed up under
                            // the clause, so the stored cause holds both, the relation's number on the clause's path.
                            Judged::Refused(relation) => return Err(Cause::Scope(ScopeRefusal::HoldsNot(relation))),
                        }
                    }
                }
                Clause::Moves { measure, at_most } => {
                    // The sum is held in a type wider than an amount, so no running total of at most 2^64 amounts of an i64 each is out of range.
                    let moved = content.moves().iter().filter(|each| each.measure() == *measure).try_fold(0_i128, |sum, each| sum.checked_add(i128::from(each.amount()))).ok_or_else(|| Cause::of_record(record::refusal::Refusal::AmountOverflow))?;
                    if moved > i128::from(*at_most) {
                        return Err(Cause::Scope(ScopeRefusal::MovesOver));
                    }
                }
            }
        }
        Ok(())
    }
}
