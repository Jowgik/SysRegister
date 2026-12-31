//! The sensitive mark of every fact of an entity kind (founder, 2026-11-16: "yes, sensitive. sensitive can work for any unit,
//! block, module"; design.md section 10, E6). Declared with every fact, never assumed; stored in the kind's body and version and
//! read back by the one codec; a new version that changes a mark changes later acts only. No key and no ciphertext here: those
//! wait on the founder.

use unit::records::{Describes, Stateful};
use base::id::{self, Uuid};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

use support::failure::Failure;

mod common;
mod tamper;

fn entity(state: Uuid, note: Uuid, note_mark: Sensitivity) -> Result<Entity, Refusal> {
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)?.with(note, note_mark)
}

#[test]
fn correct_entity_every_fact_is_declared_sensitive_or_not_and_the_kind_reports_each() -> Result<(), Failure> {
    let (state, note, other) = (id::issue(), id::issue(), id::issue());
    let kind = entity(state, note, Sensitivity::Sensitive)?.with(other, Sensitivity::NotSensitive)?;
    let results = (kind.mark(state), kind.mark(note), kind.mark(other), kind.mark(id::issue()));
    let want = (Some(Sensitivity::NotSensitive), Some(Sensitivity::Sensitive), Some(Sensitivity::NotSensitive), None);
    if results == want {
        Ok(())
    } else {
        Err(Failure::unequal("the marks of a state, a note, a fact and an attribute the kind never described", &want, &results))
    }
}

#[test]
fn correct_entity_a_stored_body_with_a_mark_that_is_neither_is_refused_jg1237() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let kind = entity(state, note, Sensitivity::Sensitive)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("person", kind)?;
    let body = version.encoded();
    let marked = [note.as_bytes().as_slice(), &Sensitivity::Sensitive.number().to_be_bytes()].concat();
    let broken = tamper::replaced(&body, &marked, &[note.as_bytes().as_slice(), &9_i64.to_be_bytes()].concat());
    let results = (
        common::read::<Entity>(Class::Entity.number(), "person", 1, &body).map(|_read| ()),
        common::read::<Entity>(Class::Entity.number(), "person", 1, &broken).map(|_read| ()),
    );
    if broken != body && results == (Ok(()), Err(Refusal::MarkUnknown)) { Ok(()) } else { Err(Failure::unequal("a good body read, a body with mark 9 refused", &Refusal::MarkUnknown, &results)) }
}

#[test]
fn ssot_entity_the_mark_read_back_is_the_declared_one() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let declared = entity(state, note, Sensitivity::Sensitive)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("person", declared.clone())?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded())?;
    if *back.body() == declared && back.body().mark(note) == Some(Sensitivity::Sensitive) && back.body().mark(state) == Some(Sensitivity::NotSensitive) {
        Ok(())
    } else {
        Err(Failure::unequal("the kind read back with its marks", &declared, back.body()))
    }
}

#[test]
fn compatibility_entity_a_new_version_that_changes_a_mark_changes_later_acts_only() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let shelf = Shelf::<Entity>::of(id::issue());
    let (shelf, one) = shelf.declared("person", entity(state, note, Sensitivity::NotSensitive)?)?;
    let kept = one.clone();
    let before = one.realize("a unit made under version 1");
    let (shelf, two) = shelf.declared("person", entity(state, note, Sensitivity::Sensitive)?)?;
    let after = two.realize("a unit made under version 2");
    let results = (
        kept == one,
        one.body().mark(note),
        two.body().mark(note),
        before.version(),
        after.version(),
        shelf.in_force("person").map(unit::shelf::Version::version),
    );
    let want = (true, Some(Sensitivity::NotSensitive), Some(Sensitivity::Sensitive), 1, 2, Some(2));
    if results == want {
        Ok(())
    } else {
        Err(Failure::unequal("version 1 untouched and not sensitive, version 2 sensitive, in force 2", &want, &results))
    }
}
