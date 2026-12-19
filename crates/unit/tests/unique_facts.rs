//! A kind's declaration of a unique fact (founder, 2026-11-26: "fact is also kind property"): off until the developer sets it,
//! declared on a fact the kind describes, stored in the kind's body and read back by the one codec, and the kind's own, so two
//! kinds that name one attribute never share it. The writer enforces it over the kind's units (JG1213); this file holds the
//! declaration's side.

use base::id;
use base::id::Uuid;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

mod common;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn entity(state: Uuid, note: Uuid) -> Result<Entity, String> {
    Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(note, Sensitivity::NotSensitive).map_err(shown)
}

#[test]
fn correct_entity_a_unique_fact_is_declared_once_and_read_back() -> Result<(), String> {
    let (state, note, other) = (id::issue(), id::issue(), id::issue());
    let kind = entity(state, note)?.with(other, Sensitivity::NotSensitive).map_err(shown)?.unique(note).map_err(shown)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("account", kind.clone()).map_err(shown)?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    let results = (kind.is_unique(note), kind.is_unique(other), back.body().is_unique(note), *back.body() == kind);
    if results == (true, false, true, true) {
        Ok(())
    } else {
        Err(format!("the unique fact declared, another fact free, both read back: got {results:?}"))
    }
}

#[test]
fn correct_entity_a_unique_fact_the_kind_does_not_describe_is_refused_jg1205() -> Result<(), String> {
    let (state, note, outside) = (id::issue(), id::issue(), id::issue());
    let refused = entity(state, note)?.unique(outside);
    if refused == Err(Refusal::AttributeNotInKind) { Ok(()) } else { Err(format!("an undescribed fact made unique: got {refused:?}")) }
}

#[test]
fn correct_entity_two_kinds_that_name_one_attribute_declare_it_unique_apart() -> Result<(), String> {
    let (state, note) = (id::issue(), id::issue());
    let first = entity(state, note)?.unique(note).map_err(shown)?;
    let second = entity(state, note)?;
    let results = (first.is_unique(note), second.is_unique(note));
    if results == (true, false) { Ok(()) } else { Err(format!("the rule is the kind's: got {results:?}")) }
}

/// The comparison a unique fact is held by is sealed in the kind version and read back by the one codec (design.md 4.3;
/// founder-rulings.md, 2026-11-29, "B"): a fact declared unique ignoring case reads back so, table and all.
#[test]
fn correct_entity_a_unique_facts_comparison_is_sealed_and_read_back() -> Result<(), String> {
    let (state, note) = (id::issue(), id::issue());
    let kind = entity(state, note)?.unique_by(note, unit::unique::Comparison::ignoring_case()).map_err(shown)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("account", kind.clone()).map_err(shown)?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    let results = (kind.unique_comparison(note), back.body().unique_comparison(note), *back.body() == kind);
    if results == (Some(unit::unique::Comparison::ignoring_case()), Some(unit::unique::Comparison::ignoring_case()), true) {
        Ok(())
    } else {
        Err(format!("the comparison sealed and read back: got {results:?}"))
    }
}
