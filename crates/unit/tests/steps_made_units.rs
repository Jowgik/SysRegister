//! A step that names a unit takes one an earlier step of its operation makes, or a unit parameter, whichever primitive it is
//! (docs/design.md 4.1; docs/handover/2026-12-28-dev-list.md, issue 3): one check when the kind is declared and one place in a call's
//! parts. The writer's own part is `crates/engine/tests/steps_made_units`. No assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use std::collections::BTreeMap;
use support::failure::Failure;
use unit::operations::{Action, Bound, Once, Operation, Parameter, ParameterType, Part, Place, Step};
use unit::refusal::Refusal;

/// The kind of the units these operations start and are handed.
const BOOKING: &str = "booking";
/// The membership kind of the nodes they begin.
const CLASS: &str = "class";

fn text() -> ParameterType {
    ParameterType::Fact(FactType::Text)
}

/// The refusal `got` gives, or that it gave none.
fn refused<T>(got: Result<T, Refusal>, want: &Refusal, code: &str, what: &str) -> Result<(), Failure> {
    match got {
        Err(refusal) if refusal == *want && refusal.code() == code => Ok(()),
        Err(refusal) => Err(Failure::unrefused(want, &refusal).within(&(what, code))),
        Ok(_) => Err(Failure::unrefused(want, "it was taken").within(&(what, code))),
    }
}

/// The steps that start a unit "beside" and begin the node "group" with it.
fn begun(attribute: Uuid) -> Result<Vec<Bound>, Refusal> {
    Ok(vec![Bound::start("beside", BOOKING, &[])?, Bound::join_named("group", CLASS, "beside", &[], &[(attribute, "word")])?])
}

/// A State, a Retract and a Leave of the unit `unit`, each with its primitive.
fn naming(unit: &str, attribute: Uuid) -> Result<[(Primitive, Bound); 3], Refusal> {
    let facts = [(attribute, "word")];
    Ok([(Primitive::State, Bound::state(unit, &facts)?), (Primitive::Retract, Bound::retract(unit, &facts)?), (Primitive::Leave, Bound::leave(unit, "group")?)])
}

/// The place of the unit the last part of `parts` names.
fn named_last(parts: &[Part]) -> Result<Place, Failure> {
    match parts.last() {
        Some(Part::State { unit, .. } | Part::Retract { unit, .. } | Part::Leave { unit, .. }) => Ok(unit.clone()),
        other @ (Some(Part::Start { .. } | Part::Join { .. } | Part::Path { .. }) | None) => Err(Failure::missing("a last part that names one unit", &other)),
    }
}

#[test]
fn correct_a_state_a_retract_and_a_leave_name_a_unit_an_earlier_step_makes_or_a_unit_parameter() -> Result<(), Failure> {
    let attribute = id::issue();
    let word = [("word", FactValue::text("a word")?)];
    let made = Place::Made { scope: 0, name: String::from("made") };
    for (primitive, step) in naming("made", attribute)? {
        let mut steps = begun(attribute)?;
        steps.extend([Bound::start("made", BOOKING, &[])?, step]);
        let got = named_last(&Operation::declared(&[("word", text())], primitive.clone(), steps, &[])?.call_with(&word, &[])?)?;
        if got != made {
            return Err(Failure::unequal("the place of the unit made", &made, &got).within(&primitive));
        }
    }
    let handed = id::issue();
    for (primitive, step) in naming("on", attribute)? {
        let mut steps = begun(attribute)?;
        steps.push(step);
        let parameters = [("word", text()), ("on", ParameterType::Unit(String::from(BOOKING)))];
        let got = named_last(&Operation::declared(&parameters, primitive.clone(), steps, &[])?.call_with(&word, &[("on", handed)])?)?;
        if got != Place::Held(handed) {
            return Err(Failure::unequal("the place of the unit handed in", &Place::Held(handed), &got).within(&primitive));
        }
    }
    Ok(())
}

#[test]
fn enforced_a_unit_neither_made_before_nor_a_parameter_is_refused_jg1281_for_every_primitive() -> Result<(), Failure> {
    let attribute = id::issue();
    for (name, what) in [("ghost", "a name nothing makes"), ("word", "a fact parameter's name"), ("late", "a unit a later step makes")] {
        for (primitive, step) in naming(name, attribute)? {
            let mut steps = begun(attribute)?;
            steps.extend([step, Bound::start("late", BOOKING, &[])?]);
            refused(Operation::declared(&[("word", text())], primitive, steps, &[]), &Refusal::UnitUnknown, "JG1281", what)?;
        }
    }
    Ok(())
}

#[test]
fn enforced_a_unit_made_under_a_guard_or_by_an_item_is_stated_only_where_it_is_there() -> Result<(), Failure> {
    let attribute = id::issue();
    let start = || Bound::start("made", BOOKING, &[(attribute, "word")]).map(Action::Primitive);
    let state = || Bound::state("made", &[(attribute, "other")]).map(Action::Primitive);
    let guarded = [("word", Parameter::Optional(text())), ("other", Parameter::Required(text()))];
    let first = Step::Once(Once::when("word", start()?)?);
    let _good = Operation::varying(&guarded, Primitive::Start, vec![first.clone(), Step::Once(Once::when("word", state()?)?)], &[])?;
    let outside = Operation::varying(&guarded, Primitive::Start, vec![first, Step::Once(Once::Always(state()?))], &[]);
    refused(outside, &Refusal::OptionalOutsideGuard, "JG1358", "a unit made under a guard, stated outside it")?;
    let listed = [("lines", Parameter::List(BTreeMap::from([(String::from("word"), text())]))), ("other", Parameter::Required(text()))];
    let inside = Step::each("lines", vec![Once::Always(start()?), Once::Always(state()?)])?;
    let _good = Operation::varying(&listed, Primitive::Start, vec![inside.clone()], &[])?;
    let after = Operation::varying(&listed, Primitive::Start, vec![inside, Step::Once(Once::Always(state()?))], &[]);
    refused(after, &Refusal::UnitUnknown, "JG1281", "an item's unit, stated after the each")
}

#[test]
fn correct_a_unit_made_under_a_fact_parameters_name_is_taken_when_declared_and_resolved_when_called() -> Result<(), Failure> {
    let attribute = id::issue();
    let steps = vec![Bound::start("word", BOOKING, &[])?, Bound::state("word", &[(attribute, "word")])?];
    let parts = Operation::declared(&[("word", text())], Primitive::Start, steps, &[])?.call_with(&[("word", FactValue::text("a word")?)], &[])?;
    let (want, got) = (Place::Made { scope: 0, name: String::from("word") }, named_last(&parts)?);
    if got == want { Ok(()) } else { Err(Failure::unequal("the place of the unit made", &want, &got)) }
}

#[test]
fn correct_a_transfer_names_a_started_unit_in_from_and_to_and_a_transfer_only_grant_is_move() -> Result<(), Failure> {
    let measure = id::issue();
    let made = |name: &str| Place::Made { scope: 0, name: String::from(name) };
    let steps = vec![Bound::start("from", BOOKING, &[])?, Bound::start("to", BOOKING, &[])?, Bound::path(measure, "amount", "from", "to")?];
    let operation = Operation::declared(&[("amount", ParameterType::Fact(FactType::Amount))], Primitive::Move, steps, &[])?;
    if operation.grant() != Primitive::Move {
        return Err(Failure::unequal("the grant of a transfer-only kind", &Primitive::Move, &operation.grant()));
    }
    let parts = operation.call_with(&[("amount", FactValue::amount(5)?)], &[])?;
    match parts.as_slice() {
        [Part::Start { .. }, Part::Start { .. }, Part::Path { from, to, .. }] if *from == made("from") && *to == made("to") => {}
        other => return Err(Failure::missing("one path from the started unit to the other", other)),
    }
    let account = || ParameterType::Unit(String::from(BOOKING));
    let parameters = [("amount", ParameterType::Fact(FactType::Amount)), ("from", account()), ("to", account())];
    let only = Operation::declared(&parameters, Primitive::Move, vec![Bound::path(measure, "amount", "from", "to")?], &[])?;
    let (from, to) = (id::issue(), id::issue());
    let parts = only.call_with(&[("amount", FactValue::amount(5)?)], &[("from", from), ("to", to)])?;
    match parts.as_slice() {
        [Part::Path { from: left, to: right, .. }] if *left == Place::Held(from) && *right == Place::Held(to) => Ok(()),
        other => Err(Failure::missing("one path between the two units handed in", other)),
    }
}
