//! A kind is declared only when an act could realize it (docs/design-gates.md gate 2: "Requirements are checked for
//! satisfiability when declared"). Each kind has its good case beside its refusal, so a refusal cannot pass for the wrong
//! reason, and each is refused by `Shelf::declared`, the one door a version of a kind is made through.

use unit::records::Stateful;
use action::operation::Operation;
use base::fact::FactType;
use base::id::{self, Uuid};
use record::value::{Permit, Sides};
use unit::membership::{Count, Direction, Membership};
use unit::operations::{self, Bound};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Body, Shelf};
use unit::transactions::{Effect, Transaction};

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

/// The refusal `Shelf::declared` gives `body`, or none when it declares it.
fn declared<B: Body>(body: B) -> Option<Refusal> {
    Shelf::<B>::of(id::issue()).declared("a kind", body).err()
}

fn record_of(attributes: usize) -> Result<Entity, String> {
    let mut record = Entity::new(id::issue(), "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
    for _each in 1..attributes {
        record = record.with(id::issue(), Sensitivity::NotSensitive).map_err(shown)?;
    }
    Ok(record)
}

#[test]
fn correct_entity_a_kind_of_more_attributes_than_one_act_states_is_declared_its_facts_come_across_acts() -> Result<(), String> {
    let results = (declared(record_of(200)?), declared(record_of(201)?));
    if results == (None, None) { Ok(()) } else { Err(format!("200 and 201 attributes are both declared across acts, got {results:?}")) }
}

#[test]
fn correct_entity_with_measures_a_kind_that_cannot_hold_the_value_it_names_is_refused_at_declaration_jg1235() -> Result<(), String> {
    let measure: Uuid = id::issue();
    let allowing = Sides::declare(Permit::Allowed, Permit::Allowed);
    let neither = Sides::declare(Permit::Refused, Permit::Refused);
    let holds = record_of(1)?.valued(allowing.clone()).measuring(measure).map_err(shown)?;
    let measures_no_side = record_of(1)?.valued(neither.clone()).measuring(measure).map_err(shown)?;
    let sides_no_measure = record_of(1)?.valued(allowing);
    let none = record_of(1)?.valued(neither);
    let results = (declared(holds), declared(measures_no_side), declared(sides_no_measure), declared(none));
    if results == (None, Some(Refusal::Unsatisfiable), Some(Refusal::Unsatisfiable), None) {
        Ok(())
    } else {
        Err(format!("a measure with a side held, a measure with no side, a side with no measure, neither: got {results:?}"))
    }
}

#[test]
fn correct_membership_a_node_of_more_members_than_one_act_joins_is_declared_its_members_join_across_acts() -> Result<(), String> {
    let fits = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat).map_err(shown)?.rule("open", "member", Count::between(200, 200).map_err(shown)?, Count::between(200, 200).map_err(shown)?).map_err(shown)?.declared().map_err(shown)?;
    let too_big = Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat).map_err(shown)?.rule("open", "member", Count::between(201, 201).map_err(shown)?, Count::between(201, 201).map_err(shown)?).map_err(shown)?.declared().map_err(shown)?;
    let results = (declared(fits), declared(too_big));
    if results == (None, None) { Ok(()) } else { Err(format!("nodes of 200 and 201 members are both declared across acts: got {results:?}")) }
}

#[test]
fn correct_operation_an_expansion_no_act_could_carry_is_refused_at_declaration_by_the_transaction_ceiling() -> Result<(), String> {
    // `count` steps of the primitive `operation`, each with the parts that primitive needs named: a start makes a unit of its own with the
    // parameter `name` as a fact, a state states it on the unit parameter `target`, a path moves the amount parameter from the unit
    // parameter `from` to the unit parameter `to`, a join begins a node with the unit parameter `target`, stating the parameter `name` as
    // the node's fact (a join that states none is refused JoinHoldsNoState, JG1293).
    let attribute = id::issue();
    let measure = id::issue();
    let one = |operation: Operation, count: usize| -> Result<operations::Operation, String> {
        let steps = (0..count)
            .map(|each| match operation {
                Operation::Start => Bound::start(&format!("unit {each}"), "account", &[(attribute, "name")]),
                Operation::Move => Bound::path(measure, "amount", "from", "to"),
                Operation::Join => Bound::join("group", "target", &[], &[(attribute, "name")]),
                Operation::Grant | Operation::Read => Bound::state("target", &[(attribute, "name")]),
                Operation::State | Operation::Retract | Operation::Leave | Operation::Declare | Operation::BeginKey | Operation::EndKey | Operation::Found | Operation::End | Operation::Erase => {
                    Bound::state("target", &[(attribute, "name")])
                }
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(shown)?;
        let name = ("name", operations::ParameterType::Fact(FactType::Text));
        let unit = |parameter: &'static str| (parameter, operations::ParameterType::Unit(String::from("account")));
        let parameters = match operation {
            Operation::Start => vec![name],
            Operation::Move => vec![("amount", operations::ParameterType::Fact(FactType::Amount)), unit("from"), unit("to")],
            Operation::Join => vec![name, unit("target")],
            Operation::Grant | Operation::Read => vec![name, unit("target")],
            Operation::State | Operation::Retract | Operation::Leave | Operation::Declare | Operation::BeginKey | Operation::EndKey | Operation::Found | Operation::End | Operation::Erase => vec![name, unit("target")],
        };
        operations::Operation::declared(&parameters, operation, steps, &[]).map_err(shown)
    };
    let results = (
        declared(one(Operation::State, 500)?),
        declared(one(Operation::State, 501)?),
        declared(one(Operation::Move, 201)?),
        declared(one(Operation::Join, 201)?),
        declared(one(Operation::Start, 501)?),
    );
    let refused_facts = Some(Refusal::Transaction(transaction::refusal::Refusal::FactsOverCeiling));
    let refused_paths = Some(Refusal::Transaction(transaction::refusal::Refusal::PathsOverCeiling));
    let refused_memberships = Some(Refusal::Transaction(transaction::refusal::Refusal::MembershipsOverCeiling));
    if results == (None, refused_facts.clone(), refused_paths, refused_memberships, refused_facts) {
        Ok(())
    } else {
        Err(format!("500 facts fit one act; 501 facts, 201 paths, 201 memberships and 501 starts do not: got {results:?}"))
    }
}

#[test]
fn correct_transaction_a_kind_that_allows_no_effect_is_refused_at_declaration_jg1232() -> Result<(), String> {
    let results = (Transaction::allowing(&[Effect::Value], &[]).map(declared), Transaction::allowing(&[], &[]).map(declared));
    if results == (Ok(None), Err(Refusal::EffectsNone)) { Ok(()) } else { Err(format!("an effect allowed, none allowed: got {results:?}")) }
}
