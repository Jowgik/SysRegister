//! The time guard of an operation kind (founder, 2026-11-17, "1. yes" to "Must state rules that depend on a time also hold before
//! the timed act runs?"): a rule that compares the act's time with a time fact, by the generic operators, as a bid is refused
//! after the end time of its auction. Each good case has its refusal beside it.

use action::operation::Operation as Primitive;
use base::fact::{Fact, FactType, FactValue};
use base::id::{self, Uuid};
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Context, Holder, Member, Operand, Operator, Rule};
use operators::value::Value;
use unit::operations::{Operation, ParameterType, Bound};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

mod common;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn bid() -> Result<Operation, String> {
    // The bid states its amount as a fact of one attribute on the unit parameter `auction`, an existing auction.
    let parameters = [("amount", ParameterType::Fact(FactType::Amount)), ("auction", ParameterType::Unit(String::from("auction")))];
    Operation::declared(&parameters, Primitive::State, vec![Bound::state("auction", &[(id::issue(), "amount")]).map_err(shown)?], &[]).map_err(shown)
}

/// The act's time is before the auction's end time.
fn before_end(end: Uuid) -> Result<Rule, String> {
    Rule::declared(Operand::ActTime, Operator::LessThan, Operand::Fact { holder: Holder::Unit, attribute: end, fact_type: FactType::Time }).map_err(shown)
}

fn at(end: Uuid, act_time: i64) -> Result<Result<(), Refusal>, String> {
    let operation = bid()?.timed(before_end(end)?).map_err(shown)?;
    let facts = vec![Fact::of(end, FactValue::time(2_000_000).map_err(shown)?)];
    let context = Context::of(id::issue(), &facts, Member::Absent, act_time).map_err(shown)?;
    Ok(operation.guarded(&context))
}

#[test]
fn enforced_time_guard_a_bid_at_or_after_the_end_time_is_refused_before_the_act_runs() -> Result<(), String> {
    let end = id::issue();
    let results = (at(end, 1_999_999)?, at(end, 2_000_000)?, at(end, 3_000_000)?);
    let refused = Err(Refusal::Operator(OperatorRefusal::MustBeLess));
    if results == (Ok(()), refused.clone(), refused) { Ok(()) } else { Err(format!("before the end held, at it and after it refused: got {results:?}")) }
}

#[test]
fn correct_time_guard_a_rule_that_reads_no_act_time_is_refused_jg1238() -> Result<(), String> {
    let end = id::issue();
    let untimed = Rule::declared(
        Operand::Fact { holder: Holder::Unit, attribute: end, fact_type: FactType::Time },
        Operator::GreaterThan,
        Operand::Constant(FactValue::time(5).map(Value::fact).map_err(shown)?),
    )
    .map_err(shown)?;
    let results = (bid()?.timed(untimed).map(|_operation| ()), bid()?.timed(before_end(end)?).map(|_operation| ()));
    if results == (Err(Refusal::GuardNotTimed), Ok(())) { Ok(()) } else { Err(format!("got {results:?}")) }
}

#[test]
fn correct_time_guard_a_guard_declared_twice_is_refused_jg1239() -> Result<(), String> {
    let end = id::issue();
    let once = bid()?.timed(before_end(end)?).map_err(shown)?;
    let twice = once.timed(before_end(end)?).map(|_operation| ());
    if twice == Err(Refusal::RuleRepeated) { Ok(()) } else { Err(format!("got {twice:?}")) }
}

#[test]
fn enforced_time_guard_a_guard_whose_fact_is_missing_refuses_the_act_and_none_declared_holds() -> Result<(), String> {
    let end = id::issue();
    let guarded = bid()?.timed(before_end(end)?).map_err(shown)?;
    let none: Vec<Fact> = Vec::new();
    let context = Context::of(id::issue(), &none, Member::Absent, 1).map_err(shown)?;
    let results = (guarded.guarded(&context), bid()?.guarded(&context));
    if results == (Err(Refusal::Operator(OperatorRefusal::FactMissing)), Ok(())) { Ok(()) } else { Err(format!("got {results:?}")) }
}

#[test]
fn ssot_time_guard_the_guard_read_back_is_the_declared_one_and_a_kind_with_none_is_written_as_it_was() -> Result<(), String> {
    let end = id::issue();
    let guarded = bid()?.timed(before_end(end)?).map_err(shown)?;
    let shelf = Shelf::<Operation>::of(id::issue());
    let (_shelf, with) = shelf.declared("bid", guarded.clone()).map_err(shown)?;
    let (_shelf, without) = shelf.declared("bid", bid()?).map_err(shown)?;
    let back = common::read::<Operation>(Class::Operation.number(), "bid", 1, &with.encoded()).map_err(shown)?;
    let plain = common::read::<Operation>(Class::Operation.number(), "bid", 1, &without.encoded()).map_err(shown)?;
    if *back.body() == guarded && back.body().guards().each().count() == 1 && plain.body().guards().each().next().is_none() { Ok(()) } else { Err(format!("got {:?}", back.body().guards())) }
}

#[test]
fn deterministic_time_guard_the_same_call_at_the_same_time_gives_the_same_judgement() -> Result<(), String> {
    let end = id::issue();
    let first = at(end, 2_500_000)?;
    for _each in 0..50 {
        if at(end, 2_500_000)? != first {
            return Err("a guard judged one act two ways".to_owned());
        }
    }
    Ok(())
}
