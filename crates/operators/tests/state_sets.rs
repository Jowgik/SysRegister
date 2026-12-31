//! A filter over several named states (ADR 0020, decision 2): it takes a member in any of them and no other, in a count and in a sum
//! alike; its bytes read back whole, one meaning in one form, and bytes no filter writes are refused; a filter over one state keeps
//! the bytes it had. No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

use base::codec::{Part as _, Put as _, Take as _};
use base::fact::{Fact, FactType, FactValue};
use base::id;
use operators::outcome::Outcome;
use operators::refusal::Refusal;
use operators::rule::{Context, Filter, Fold, NodeMember, Operand, Operator, Rule};
use operators::value::Value;
use support::failure::{Failure, same};

/// The bytes of `filter`.
fn bytes(filter: &Filter) -> Vec<u8> {
    let mut held = Vec::new();
    filter.put(&mut held);
    held
}

/// The bytes of a filter of any kind and of the states `names`, as a hand that skips the doors would write them.
fn written(names: &[&str]) -> Vec<u8> {
    let mut held = Vec::new();
    held.number(1);
    held.number(3);
    held.count(names.len());
    for name in names {
        held.text(name);
    }
    held
}

/// What `rule` gives over members in the states `states`, each stating the number 5 of `attribute`.
fn over(rule: &Rule, attribute: base::id::Uuid, states: &[&str]) -> Result<Outcome, Failure> {
    let facts = [Fact::of(attribute, FactValue::number(5))];
    let members: Vec<NodeMember<'_>> = states.iter().map(|state| NodeMember::of(id::issue(), "booking", state, &facts)).collect();
    Ok(rule.check(&Context::of_node(id::issue(), &[], &members, 100)?)?)
}

/// The rule that `left` is the number `wanted`.
fn is(left: Operand, wanted: i64) -> Result<Rule, Failure> {
    Ok(Rule::declared(left, Operator::Equal, Operand::Constant(Value::fact(FactValue::number(wanted))))?)
}

#[test]
fn correct_a_filter_over_requested_and_confirmed_takes_both_and_no_other() -> Result<(), Failure> {
    let attribute = id::issue();
    let states = ["requested", "cancelled", "confirmed", "requested"];
    let either = Filter::all().of_kind("booking")?.in_states("requested", &["confirmed"])?;
    same("the count over both states", &over(&is(Operand::Count(either.clone()), 3)?, attribute, &states)?, &Outcome::Holds)?;
    same("the count is not of every member", &over(&is(Operand::Count(either.clone()), 4)?, attribute, &states)?, &Outcome::Refused(Refusal::MustBeEqual))?;
    let one = Filter::all().in_state("requested")?;
    same("the count over one state", &over(&is(Operand::Count(one), 2)?, attribute, &states)?, &Outcome::Holds)?;
    let sum = Operand::Fold { function: Fold::Sum, attribute, fact_type: FactType::Number, filter: either };
    same("the sum over both states", &over(&is(sum, 15)?, attribute, &states)?, &Outcome::Holds)
}

#[test]
fn deterministic_a_set_of_states_has_one_form_in_bytes_and_reads_back_whole() -> Result<(), Failure> {
    let either = Filter::all().in_states("requested", &["confirmed"])?;
    let turned = Filter::all().in_states("confirmed", &["requested", "confirmed"])?;
    same("the same states named in another order", &turned, &either)?;
    let held = bytes(&either);
    same("the bytes, the names in their order", &held, &written(&["confirmed", "requested"]))?;
    let mut rest = held.as_slice();
    same("the filter read back", &Filter::take(&mut rest)?, &either)?;
    same("nothing left after it", &rest.ended(), &true)?;
    same("one state alone is the condition of one state", &Filter::all().in_states("open", &["open"])?, &Filter::all().in_state("open")?)
}

#[test]
fn compatible_a_filter_over_one_state_keeps_its_bytes() -> Result<(), Failure> {
    let mut before = Vec::new();
    before.number(1);
    before.number(2);
    before.text("open");
    same("the bytes of a filter over one state", &bytes(&Filter::all().in_state("open")?), &before)
}

#[test]
fn enforced_bytes_no_filter_writes_are_refused() -> Result<(), Failure> {
    let malformed = Refusal::Unit(base::refusal::Refusal::BodyMalformed);
    for names in [&["open"][..], &["requested", "confirmed"][..], &["open", "open"][..], &[][..]] {
        same("names out of order, repeated, or fewer than two", &Filter::take(&mut written(names).as_slice()), &Err(malformed.clone())).map_err(|failure| failure.within(names))?;
    }
    let mut kinds = Vec::new();
    kinds.number(3);
    kinds.count(2);
    same("several kinds, which no door makes", &Filter::take(&mut kinds.as_slice()), &Err(Refusal::ConditionUnknown))?;
    same("a name with a NUL is refused as every name is", &Filter::all().in_states("open", &["a\0b"]).err(), &Some(base::refusal::Refusal::TextHoldsNul))
}
