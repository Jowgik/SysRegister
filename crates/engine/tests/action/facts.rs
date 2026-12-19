//! The action's facts and hash (founder-rulings.md#atoms-and-units: "state and facts are also required."; "no, fix it.
//! everything must be typed sealed and hased."; #hash-and-seal: "2 is ok."): an action is written once, so its state is its
//! one version; its facts enter only as checked facts, are part of its leaf, and are rows of their own that read back as
//! they were. Each refusal is checked by its exact code beside a good case. No check is changed to pass.

mod common;

use store::stored::Reads;
use action::{Action, Row as StoredAction};
use action::fact::Row as FactRow;
use store::action::fact::{Column, Constraint};
use action::refusal::Refusal;
use common::{Loose, Row};
use engine::declaration::fact::{CheckedFact, FactDeclaration, StatedLimits};
use base::fact::FactValue;
use sea_query::{Iden, PostgresQueryBuilder};
use base::id;
use store::stored::{Cell, Stored};
use base::time;
use action::act::Act;
use transaction::Transaction;
pub(crate) use fixture::outcome::{shown};
use support::row::want_coded;


fn at(micros: i64) -> Result<i64, String> {
    time::parse(micros).map_err(shown)
}

fn checked(stated: &StatedLimits, value: FactValue) -> Result<CheckedFact, String> {
    FactDeclaration::parse(&id::issue().to_string(), stated).map_err(shown)?.check(&value).map_err(shown)
}

/// One checked fact of each of the six types.
fn six() -> Result<Vec<CheckedFact>, String> {
    Ok(vec![
        checked(&StatedLimits::time(0, 4_000_000_000_000_000), FactValue::time(at(1_700_000_000_000_000)?).map_err(shown)?)?,
        checked(&StatedLimits::amount(-1_000, 1_000), FactValue::amount(base::amount::parse_minor(-250).map_err(shown)?).map_err(shown)?)?,
        checked(&StatedLimits::yes_no(0, 1), FactValue::yes_no(true))?,
        checked(&StatedLimits::text(1, 10, engine::declaration::format::of([engine::declaration::fact::Class::Letter]).map_err(shown)?), FactValue::text("paid").map_err(shown)?)?,
        checked(&StatedLimits::bytes(0, 8), FactValue::bytes(vec![0, 255, 7]).map_err(shown)?)?,
        checked(&StatedLimits::number(-10, 10), FactValue::number(-3))?,
    ])
}

/// Every unit of one action but its facts, made once so two actions can differ in their facts only: the trigger that begins
/// the act and the transaction of its first round (option D: the act issues the action's id from its trigger).
struct Place {
    trigger: common::Signed,
    first: Transaction<engine::cause::Cause, base::mark::Lent>,
}

impl Place {
    fn new() -> Result<Self, String> {
        let trigger = common::signed(id::issue(), 500)?;
        let first = common::applied(&trigger.proven().map_err(shown)?, id::issue(), 1_000, Vec::new())?;
        Ok(Self { trigger, first })
    }

    fn action(&self, facts: Vec<CheckedFact>) -> Result<Action, Refusal> {
        let act = Act::<engine::cause::Cause, engine::declaration::fact::CheckedFact>::begin(self.trigger.proven()?, Vec::new(), self.first.clone(), &[], facts.into_iter().map(base::fact::Fact::from).fold(base::fact::Facts::None, base::fact::Facts::with), action::act::Entry::new(action::operation::Called::One(action::operation::Operation::Start), action::operation::Level::Unit, action::node::Used::Grant(base::id::issue()), record::start::Under::of("Trigger", 1).map_err(action::refusal::Refusal::from)?, record::start::Under::of("Operation", 1).map_err(action::refusal::Refusal::from)?))?;
        Ok(act.action().clone())
    }
}

#[test]
fn correct_an_actions_facts_are_in_its_leaf_in_one_order() -> Result<(), String> {
    let place = Place::new()?;
    let facts = six()?;
    let bare = place.action(Vec::new()).map_err(shown)?;
    let full = place.action(facts.clone()).map_err(shown)?;
    let mut reversed = facts.clone();
    reversed.reverse();
    let again = place.action(reversed).map_err(shown)?;
    if full.leaf() != again.leaf() || full.facts().len() != 6 {
        return Err(String::from("the same facts in another order gave another leaf, or a fact is lost"));
    }
    let mut changed = facts;
    let _dropped = changed.pop();
    changed.push(checked(&StatedLimits::number(-10, 10), FactValue::number(4))?);
    let other = place.action(changed).map_err(shown)?;
    if bare.leaf() == full.leaf() || other.leaf() == full.leaf() {
        return Err(String::from("a fact added or changed left the leaf as it was"));
    }
    Ok(())
}

#[test]
fn correct_an_attribute_stated_twice_is_refused() -> Result<(), String> {
    let place = Place::new()?;
    let fact = checked(&StatedLimits::number(-10, 10), FactValue::number(1))?;
    let _one = place.action(vec![fact.clone()]).map_err(shown)?;
    want_coded("an attribute twice", place.action(vec![fact.clone(), fact]), Refusal::FactAttributeRepeated, "JG1110")
}

#[test]
fn correct_a_stored_action_and_its_fact_rows_read_back_as_they_were() -> Result<(), String> {
    let full = Place::new()?.action(six()?).map_err(shown)?;
    let mut read = Vec::new();
    for row in full.fact_rows() {
        let back = FactRow::<base::mark::Read>::read(&Row::<Loose>::of(&row)?).map_err(shown)?;
        if back != row.kept() || back.action() != full.id() {
            return Err(format!("a fact row read back as another: {row:?}"));
        }
        read.push(back.into_fact());
    }
    read.reverse();
    let stored = StoredAction::<base::mark::Read>::read(&Row::<Loose>::of(&full.row())?).map_err(shown)?;
    if stored.clone().assemble(read.clone()).map_err(shown)? != full.kept() {
        return Err(String::from("the stored action and its facts did not assemble to the action"));
    }
    let _lost = read.pop();
    want_coded("a fact lost", stored.assemble(read), Refusal::ActionLeafMismatch, "JG1102")?;
    let yes = full.fact_rows().into_iter().find(|row| matches!(row.clone().into_fact().value(), FactValue::YesNo { .. })).ok_or("no yes/no fact")?;
    let mut flag = Row::<Loose>::of(&yes)?;
    flag.set(&Column::Value, Cell::Bytes(vec![2]))?;
    want_coded("a yes/no of 2", FactRow::<base::mark::Read>::read(&flag), Refusal::Unit(base::refusal::Refusal::ValueFlagInvalid), "JG319")?;
    // Fact types are 1 to 7 (Decimal is 7): the first number above them and the one below them are unknown.
    let mut unknown = Row::<Loose>::of(&yes)?;
    unknown.set(&Column::FactType, Cell::Int(8))?;
    want_coded("type 8", FactRow::<base::mark::Read>::read(&unknown), Refusal::Unit(base::refusal::Refusal::FactTypeUnknown), "JG317")?;
    let mut below = Row::<Loose>::of(&yes)?;
    below.set(&Column::FactType, Cell::Int(0))?;
    want_coded("type 0", FactRow::<base::mark::Read>::read(&below), Refusal::Unit(base::refusal::Refusal::FactTypeUnknown), "JG317")
}

#[test]
fn correct_the_action_facts_table_holds_its_key_reference_and_check() -> Result<(), String> {
    let table = <FactRow>::table().to_string(PostgresQueryBuilder);
    for need in [Constraint::Key, Constraint::Action, Constraint::TypeKnown] {
        let name = need.to_string();
        if !table.contains(&name) {
            return Err(format!("{name} missing from {table}"));
        }
    }
    Ok(())
}
