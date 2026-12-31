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

use support::failure::Failure;

mod common;

fn entity(state: Uuid, note: Uuid) -> Result<Entity, Refusal> {
    Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.with(note, Sensitivity::NotSensitive)
}

#[test]
fn correct_entity_a_unique_fact_is_declared_once_and_read_back() -> Result<(), Failure> {
    let (state, note, other) = (id::issue(), id::issue(), id::issue());
    let kind = entity(state, note)?.with(other, Sensitivity::NotSensitive)?.unique(note)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("account", kind.clone())?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded())?;
    let results = (kind.is_unique(note), kind.is_unique(other), back.body().is_unique(note), *back.body() == kind);
    if results == (true, false, true, true) {
        Ok(())
    } else {
        Err(Failure::unequal("the unique fact declared, another fact free, both read back", &(true, false, true, true), &results))
    }
}

#[test]
fn correct_entity_a_unique_fact_the_kind_does_not_describe_is_refused_jg1205() -> Result<(), Failure> {
    let (state, note, outside) = (id::issue(), id::issue(), id::issue());
    let refused = entity(state, note)?.unique(outside);
    if refused == Err(Refusal::AttributeNotInKind) { Ok(()) } else { Err(Failure::unrefused(&Refusal::AttributeNotInKind, &refused)) }
}

#[test]
fn correct_entity_two_kinds_that_name_one_attribute_declare_it_unique_apart() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let first = entity(state, note)?.unique(note)?;
    let second = entity(state, note)?;
    let results = (first.is_unique(note), second.is_unique(note));
    if results == (true, false) { Ok(()) } else { Err(Failure::unequal("the rule is the kind's", &(true, false), &results)) }
}

/// The comparison a unique fact is held by is sealed in the kind version and read back by the one codec (design.md 4.3;
/// founder-rulings.md, 2026-11-29, "B"): a fact declared unique ignoring case reads back so, table and all.
#[test]
fn correct_entity_a_unique_facts_comparison_is_sealed_and_read_back() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let kind = entity(state, note)?.unique_by(note, unit::unique::Comparison::ignoring_case())?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("account", kind.clone())?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded())?;
    let results = (kind.unique_comparison(note), back.body().unique_comparison(note), *back.body() == kind);
    if results == (Some(unit::unique::Comparison::ignoring_case()), Some(unit::unique::Comparison::ignoring_case()), true) {
        Ok(())
    } else {
        Err(Failure::unequal("the comparison sealed and read back", &unit::unique::Comparison::ignoring_case(), &results))
    }
}

/// An ordered list of facts is one key, read back in the order declared, beside a key of one fact; its attributes are all unique
/// among the kind's units.
#[test]
fn correct_entity_an_ordered_unique_key_is_declared_in_declared_order_and_reads_back() -> Result<(), Failure> {
    let (state, first, second, third) = (id::issue(), id::issue(), id::issue(), id::issue());
    let kind = entity(state, first)?
        .with(second, Sensitivity::NotSensitive)?
        .with(third, Sensitivity::NotSensitive)?
        .unique([second, first])?
        .unique_key([third])?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("ordered", kind.clone())?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded())?;
    let keys = |body: &Entity| -> Vec<Vec<Uuid>> { body.unique_keys().iter().map(|key| key.attributes().collect()).collect() };
    let want = vec![vec![second, first], vec![third]];
    let results = (keys(&kind), keys(back.body()), *back.body() == kind, kind.is_unique(second), kind.is_unique(third));
    if results == (want.clone(), want, true, true, true) {
        Ok(())
    } else {
        Err(Failure::unequal("the ordered unique keys and their readback", &(vec![vec![second, first], vec![third]], true, true, true), &results))
    }
}

/// A key names at least one fact, no fact twice, and only facts the kind describes.
#[test]
fn correct_entity_a_unique_key_empty_repeated_or_unknown_is_refused() -> Result<(), Failure> {
    let (state, note, outside) = (id::issue(), id::issue(), id::issue());
    let empty = unit::unique::UniqueKey::of(&[]);
    let repeated = unit::unique::UniqueKey::of(&[note, note]);
    let unknown = entity(state, note)?.unique([note, outside]);
    let right = empty == Err(Refusal::UniqueKeyEmpty)
        && repeated == Err(Refusal::AttributeRepeated)
        && unknown == Err(Refusal::AttributeNotInKind);
    if right {
        Ok(())
    } else {
        Err(Failure::unequal("the refusals of an empty, repeated and unknown unique key", &(true, true, true), &(empty.is_err(), repeated.is_err(), unknown.is_err())))
    }
}
