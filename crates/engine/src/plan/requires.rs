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

    #[test]
    fn correct_a_business_date_is_a_time_fact_and_a_missing_required_one_is_refused_jg314() -> Result<(), String> {
        // The business date is a fact a record carries (founder-rulings.md#time), of the declared time type with its range.
        let attribute = id::issue();
        let declaration = FactDeclaration::of(attribute, &StatedLimits::time(0, 1_000).needing(Need::Required))
            .map_err(|refusal| format!("a declaration refused: {refusal:?}"))?;
        let date = FactValue::time(900).map_err(|refusal| format!("a time refused: {refusal:?}"))?;
        let _held = declaration.check(&date).map_err(|refusal| format!("a date within its limits refused: {refusal:?}"))?;
        // No engine order against the system time: a later date within the declared range stands; only a declared rule orders it.
        let later = FactValue::time(999).map_err(|refusal| format!("a time refused: {refusal:?}"))?;
        let _held = declaration.check(&later).map_err(|refusal| format!("a later date within its limits refused: {refusal:?}"))?;
        // Above the declared range it is refused with its own limit's code.
        let above = FactValue::time(1_001).map_err(|refusal| format!("a time refused: {refusal:?}"))?;
        let refused = declaration.check(&above);
        if refused != Err(FactRefusal::FactAboveRange) {
            return Err(format!("want JG083 FactAboveRange, got {refused:?}"));
        }
        // A value of another type than the declared time is refused (JG060).
        let wrong = declaration.check(&FactValue::yes_no(true));
        if wrong != Err(FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch)) {
            return Err(format!("want JG060 ValueTypeMismatch, got {wrong:?}"));
        }
        // A date the declaration requires and a start leaves out is refused (JG314); stated, the start passes.
        if declaration.need() != Need::Required {
            return Err(String::from("a required business date's declaration does not require it at a start"));
        }
        let missing = Plan::requires(&[attribute], &[]);
        if missing != Err(Halt::Rule(Cause::Record(RecordRefusal::StartWithoutFact))) {
            return Err(format!("want JG314 StartWithoutFact, got {missing:?}"));
        }
        let stated = [Statement::assert(Fact::of(attribute, date))];
        Plan::requires(&[attribute], &stated).map_err(|halt| format!("a stated business date refused: {halt:?}"))
    }
}
