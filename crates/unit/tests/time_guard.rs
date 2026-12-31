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

use support::failure::Failure;

mod common;

fn bid() -> Result<Operation, Refusal> {
    // The bid states its amount as a fact of one attribute on the unit parameter `auction`, an existing auction.
    let parameters = [("amount", ParameterType::Fact(FactType::Amount)), ("auction", ParameterType::Unit(String::from("auction")))];
    Operation::declared(&parameters, Primitive::State, vec![Bound::state("auction", &[(id::issue(), "amount")])?], &[])
}

/// The act's time is before the auction's end time.
fn before_end(end: Uuid) -> Result<Rule, Refusal> {
    Ok(Rule::declared(Operand::ActTime, Operator::LessThan, Operand::Fact { holder: Holder::Unit, attribute: end, fact_type: FactType::Time })?)
}

fn at(end: Uuid, act_time: i64) -> Result<Result<(), Refusal>, Refusal> {
    let operation = bid()?.timed(before_end(end)?)?;
    let facts = vec![Fact::of(end, FactValue::time(2_000_000)?)];
    let context = Context::of(id::issue(), &facts, &Member::Absent, act_time)?;
    Ok(operation.guarded(&context))
}

#[test]
fn enforced_time_guard_a_bid_at_or_after_the_end_time_is_refused_before_the_act_runs() -> Result<(), Failure> {
    let end = id::issue();
    let results = (at(end, 1_999_999)?, at(end, 2_000_000)?, at(end, 3_000_000)?);
    let refused = Err(Refusal::Operator(OperatorRefusal::MustBeLess));
    let want = (Ok(()), refused.clone(), refused);
    if results == want { Ok(()) } else { Err(Failure::unequal("before the end held, at it and after it refused", &want, &results)) }
}

#[test]
fn correct_time_guard_a_rule_that_reads_no_act_time_is_refused_jg1238() -> Result<(), Failure> {
    let end = id::issue();
    let untimed = Rule::declared(
        Operand::Fact { holder: Holder::Unit, attribute: end, fact_type: FactType::Time },
        Operator::GreaterThan,
        Operand::Constant(FactValue::time(5).map(Value::fact)?),
    )
    .map_err(Refusal::from)?;
    let results = (bid()?.timed(untimed).map(|_operation| ()), bid()?.timed(before_end(end)?).map(|_operation| ()));
    let want = (Err(Refusal::GuardNotTimed), Ok(()));
    if results == want { Ok(()) } else { Err(Failure::unequal("a guard that reads no act time, and one that does", &want, &results)) }
}

#[test]
fn correct_time_guard_a_guard_declared_twice_is_refused_jg1239() -> Result<(), Failure> {
    let end = id::issue();
    let once = bid()?.timed(before_end(end)?)?;
    let twice = once.timed(before_end(end)?).map(|_operation| ());
    if twice == Err(Refusal::RuleRepeated) { Ok(()) } else { Err(Failure::unrefused(&Refusal::RuleRepeated, &twice)) }
}

#[test]
fn enforced_time_guard_a_guard_whose_fact_is_missing_refuses_the_act_and_none_declared_holds() -> Result<(), Failure> {
    let end = id::issue();
    let guarded = bid()?.timed(before_end(end)?)?;
    let none: Vec<Fact> = Vec::new();
    let context = Context::of(id::issue(), &none, &Member::Absent, 1).map_err(Refusal::from)?;
    let results = (guarded.guarded(&context), bid()?.guarded(&context));
    let want = (Err(Refusal::Operator(OperatorRefusal::FactMissing)), Ok(()));
    if results == want { Ok(()) } else { Err(Failure::unequal("a guard whose fact is missing, and no guard", &want, &results)) }
}

#[test]
fn ssot_time_guard_the_guard_read_back_is_the_declared_one_and_a_kind_with_none_is_written_as_it_was() -> Result<(), Failure> {
    let end = id::issue();
    let guarded = bid()?.timed(before_end(end)?)?;
    let shelf = Shelf::<Operation>::of(id::issue());
    let (_shelf, with) = shelf.declared("bid", guarded.clone())?;
    let (_shelf, without) = shelf.declared("bid", bid()?)?;
    let back = common::read::<Operation>(Class::Operation.number(), "bid", 1, &with.encoded())?;
    let plain = common::read::<Operation>(Class::Operation.number(), "bid", 1, &without.encoded())?;
    if *back.body() == guarded && back.body().guards().each().count() == 1 && plain.body().guards().each().next().is_none() { Ok(()) } else { Err(Failure::unequal("the guarded kind read back with one guard, the plain one with none", &guarded, &(back.body(), plain.body()))) }
}

#[test]
fn deterministic_time_guard_the_same_call_at_the_same_time_gives_the_same_judgement() -> Result<(), Failure> {
    let end = id::issue();
    let first = at(end, 2_500_000)?;
    for _each in 0_i32..50_i32 {
        let again = at(end, 2_500_000)?;
        if again != first {
            return Err(Failure::unequal("the judgement of one act, made again", &first, &again));
        }
    }
    Ok(())
}

#[test]
fn enforced_a_posting_time_guard_holds_the_business_date_at_or_before_the_acts_time() -> Result<(), Failure> {
    let date = id::issue();
    let guard = Rule::declared(
        Operand::Fact { holder: Holder::Unit, attribute: date, fact_type: FactType::Time },
        Operator::LessThanOrEqual,
        Operand::ActTime,
    )?;
    let posting = bid()?.timed(guard)?;
    let at = |business: i64, act_time: i64| -> Result<Result<(), Refusal>, Refusal> {
        let facts = vec![Fact::of(date, FactValue::time(business)?)];
        let context = Context::of(id::issue(), &facts, &Member::Absent, act_time)?;
        Ok(posting.guarded(&context))
    };
    let refused: Result<(), Refusal> = Err(Refusal::Operator(OperatorRefusal::MustBeLessOrEqual));
    let want: (Result<(), Refusal>, Result<(), Refusal>, Result<(), Refusal>) = (Ok(()), Ok(()), refused);
    let got = (at(1_000, 1_000)?, at(1_000, 2_000)?, at(2_000, 1_000)?);
    if got == want { Ok(()) } else { Err(Failure::unequal("a date at and before the act's time holds, and one after it is refused", &want, &got)) }
}
