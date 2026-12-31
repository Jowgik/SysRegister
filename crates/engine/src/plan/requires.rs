//! The check that a start states the facts its kind requires.

use crate::halt::Halt;
use crate::plan::whole::Plan;
use base::id::Uuid;
use record::effect::Held;
use record::fact::Statement;
use record::refusal::Refusal as RecordRefusal;
use std::collections::BTreeMap;

impl Plan {
    /// A start states every fact `required` names (JG314), the required facts of its own kind: a standing declaration that
    /// requires its fact, and a start that does not leave it asserted (it asserts none of it, or takes back what it asserted), is refused. What a
    /// start leaves is its statements of the attribute in the order stated, from nothing held (`Held::after_all`).
    pub(super) fn requires(required: &[Uuid], statements: &[Statement]) -> Result<(), Halt> {
        let mut stated: BTreeMap<Uuid, Vec<&Statement>> = BTreeMap::new();
        for statement in statements {
            match stated.entry(statement.attribute()) {
                std::collections::btree_map::Entry::Occupied(mut held) => held.get_mut().push(statement),
                std::collections::btree_map::Entry::Vacant(first) => {
                    let _list = first.insert(vec![statement]);
                }
            }
        }
        for attribute in required {
            let own = stated.get(attribute).into_iter().flatten().map(|statement| (statement.stance(), statement.value()));
            match Held::Never.after_all(own) {
                Held::Asserted(_) => {}
                Held::Never | Held::Retracted => return Err(Halt::from(RecordRefusal::StartWithoutFact)),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Halt, Plan};
    use crate::cause::Cause;
    use crate::declaration::fact::{FactDeclaration, StatedLimits};
    use crate::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
    use base::fact::{Fact, FactValue, Need};
    use base::id;
    use record::fact::Statement;
    use record::refusal::Refusal as RecordRefusal;
    use support::failure::{Failure, same};

    #[test]
    fn correct_a_business_date_is_a_time_fact_and_a_missing_required_one_is_refused_jg314() -> Result<(), Failure> {
        // The business date is a fact a record carries (founder-rulings.md#time), of the declared time type with its range.
        let attribute = id::issue();
        let declaration = FactDeclaration::of(attribute, &StatedLimits::time(0, 1_000).needing(Need::Required))?;
        let date = FactValue::time(900)?;
        let _held = declaration.check(&date)?;
        // No engine order against the system time: a later date within the declared range stands; only a declared rule orders it.
        let later = FactValue::time(999)?;
        let _held = declaration.check(&later)?;
        // Above the declared range it is refused with its own limit's code.
        let above = FactValue::time(1_001)?;
        same("a date above its range, by JG083", &declaration.check(&above), &Err(FactRefusal::FactAboveRange))?;
        // A value of another type than the declared time is refused (JG060).
        let wrong = declaration.check(&FactValue::yes_no(true));
        same("a value of another type, by JG060", &wrong, &Err(FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch)))?;
        // A date the declaration requires and a start leaves out is refused (JG314); stated, the start passes.
        same("the need of a required business date at a start", &declaration.need(), &Need::Required)?;
        let missing = Plan::requires(&[attribute], &[]);
        same("a start without its required date, by JG314", &missing, &Err(Halt::Rule(Cause::Record(RecordRefusal::StartWithoutFact))))?;
        let stated = [Statement::assert(Fact::of(attribute, date))];
        Ok(Plan::requires(&[attribute], &stated)?)
    }
}
