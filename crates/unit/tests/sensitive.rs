//! The sensitive mark of every fact of an entity kind (founder, 2026-11-16: "yes, sensitive. sensitive can work for any unit,
//! block, module"; design.md section 10, E6). Declared with every fact, never assumed; stored in the kind's body and version and
//! read back by the one codec; a new version that changes a mark changes later acts only. No key and no ciphertext here: those
//! wait on the founder.

use unit::records::{Describes, Stateful};
use base::id::{self, Uuid};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

mod common;
mod tamper;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn entity(state: Uuid, note: Uuid, note_mark: Sensitivity) -> Result<Entity, String> {
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(note, note_mark).map_err(shown)
}

#[test]
fn correct_entity_every_fact_is_declared_sensitive_or_not_and_the_kind_reports_each() -> Result<(), String> {
    let (state, note, other) = (id::issue(), id::issue(), id::issue());
    let kind = entity(state, note, Sensitivity::Sensitive)?.with(other, Sensitivity::NotSensitive).map_err(shown)?;
    let results = (kind.mark(state), kind.mark(note), kind.mark(other), kind.mark(id::issue()));
    if results == (Some(Sensitivity::NotSensitive), Some(Sensitivity::Sensitive), Some(Sensitivity::NotSensitive), None) {
        Ok(())
    } else {
        Err(format!("a state not sensitive, a note sensitive, a fact not sensitive, an attribute the kind never described: got {results:?}"))
    }
}

#[test]
fn correct_entity_a_stored_body_with_a_mark_that_is_neither_is_refused_jg1237() -> Result<(), String> {
    let (state, note) = (id::issue(), id::issue());
    let kind = entity(state, note, Sensitivity::Sensitive)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("person", kind).map_err(shown)?;
    let body = version.encoded();
    let marked = [note.as_bytes().as_slice(), &Sensitivity::Sensitive.number().to_be_bytes()].concat();
    let broken = tamper::replaced(&body, &marked, &[note.as_bytes().as_slice(), &9_i64.to_be_bytes()].concat());
    let results = (
        common::read::<Entity>(Class::Entity.number(), "person", 1, &body).map(|_read| ()),
        common::read::<Entity>(Class::Entity.number(), "person", 1, &broken).map(|_read| ()),
    );
    if broken != body && results == (Ok(()), Err(Refusal::MarkUnknown)) { Ok(()) } else { Err(format!("a good body read, a body with mark 9 refused: got {results:?}")) }
}

#[test]
fn ssot_entity_the_mark_read_back_is_the_declared_one() -> Result<(), String> {
    let (state, note) = (id::issue(), id::issue());
    let declared = entity(state, note, Sensitivity::Sensitive)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("person", declared.clone()).map_err(shown)?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    if *back.body() == declared && back.body().mark(note) == Some(Sensitivity::Sensitive) && back.body().mark(state) == Some(Sensitivity::NotSensitive) {
        Ok(())
    } else {
        Err(format!("read back {:?}", back.body()))
    }
}

#[test]
fn compatibility_entity_a_new_version_that_changes_a_mark_changes_later_acts_only() -> Result<(), String> {
    let (state, note) = (id::issue(), id::issue());
    let shelf = Shelf::<Entity>::of(id::issue());
    let (shelf, one) = shelf.declared("person", entity(state, note, Sensitivity::NotSensitive)?).map_err(shown)?;
    let kept = one.clone();
    let before = one.realize("a unit made under version 1");
    let (shelf, two) = shelf.declared("person", entity(state, note, Sensitivity::Sensitive)?).map_err(shown)?;
    let after = two.realize("a unit made under version 2");
    let results = (
        kept == one,
        one.body().mark(note),
        two.body().mark(note),
        before.version(),
        after.version(),
        shelf.in_force("person").map(|in_force| in_force.version()),
    );
    if results == (true, Some(Sensitivity::NotSensitive), Some(Sensitivity::Sensitive), 1, 2, Some(2)) {
        Ok(())
    } else {
        Err(format!("version 1 untouched and not sensitive, version 2 sensitive, in force 2: got {results:?}"))
    }
}
