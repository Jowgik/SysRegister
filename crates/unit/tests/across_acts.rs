//! A kind is checked act by act, not as one act (ADR 0004; founder-rulings.md#atoms-and-units: a unit's facts and a node's
//! members come "across acts"). Each good case has its refusal beside it, so a refusal cannot pass for the wrong reason.

use unit::records::Stateful;
use action::operation::Operation;
use base::fact::FactType;
use base::id;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{self, Bound};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Body, Shelf};

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn declared<B: Body>(body: B) -> Option<Refusal> {
    Shelf::<B>::of(id::issue()).declared("a kind", body).err()
}

#[test]
fn correct_entity_with_more_attributes_than_one_act_states_is_declared_jg1235() -> Result<(), String> {
    let mut record = Entity::new(id::issue(), "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
    for _each in 1..450 {
        record = record.with(id::issue(), Sensitivity::NotSensitive).map_err(shown)?;
    }
    let record = record.then("open", "closed").map_err(shown)?;
    let result = declared(record);
    if result.is_none() { Ok(()) } else { Err(format!("450 attributes are stated across acts and the kind is declared, got {result:?}")) }
}

#[test]
fn correct_membership_with_a_node_larger_than_one_act_joins_is_declared_jg1235() -> Result<(), String> {
    let large = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat).map_err(shown)?.rule("open", "member", Count::between(450, 450).map_err(shown)?, Count::between(450, 450).map_err(shown)?).map_err(shown)?.declared().map_err(shown)?;
    let result = declared(large);
    if result.is_none() { Ok(()) } else { Err(format!("a node of 450 members joins across acts and the kind is declared, got {result:?}")) }
}

#[test]
fn correct_operation_one_call_is_one_act_so_501_facts_over_two_primitives_are_refused_jg520() -> Result<(), String> {
    // Each step states or takes back the parameter `name` as the fact of one attribute on the unit parameter `target`.
    let attribute = id::issue();
    let steps = |states: usize, retracts: usize| -> Result<Vec<Bound>, String> {
        let mut all = Vec::new();
        for _each in 0..states {
            all.push(Bound::state("target", &[(attribute, "name")]).map_err(shown)?);
        }
        for _each in 0..retracts {
            all.push(Bound::retract("target", &[(attribute, "name")]).map_err(shown)?);
        }
        Ok(all)
    };
    let parameters = [("name", operations::ParameterType::Fact(FactType::Text)), ("target", operations::ParameterType::Unit(String::from("account")))];
    let one = |states, retracts| operations::Operation::declared(&parameters, Operation::State, steps(states, retracts)?, &[]).map_err(shown);
    let results = (declared(one(400, 100)?), declared(one(400, 101)?));
    if results == (None, Some(Refusal::Transaction(transaction::refusal::Refusal::FactsOverCeiling))) {
        Ok(())
    } else {
        Err(format!("500 facts of two primitives fit one act and 501 do not, got {results:?}"))
    }
}
