//! The access of every unit kind (design.md 4.4, extended to unit kinds; founder, 2026-11-18: "similar to others, we define them,
//! devs decide which to use or both to use."): open or closed, stated with the kind, held in its version by the one codec, and read
//! back whole. An entity, an agent and a membership kind each state it; one that states a number that is neither is refused.

use base::id::{self, Uuid};
use unit::access::Access;
use unit::agent::Agent;
use unit::membership::{Direction, Membership};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Body, Class, Shelf, Version};

mod common;
mod tamper;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

/// A body read back from the bytes it was declared with, as a wall's history rebuilds it.
fn back<B: Body>(name: &str, class: Class, body: &B) -> Result<Version<B>, String> {
    let (_shelf, version) = Shelf::<B>::of(id::issue()).declared(name, body.clone()).map_err(shown)?;
    common::read::<B>(class.number(), name, 1, &version.encoded()).map_err(shown)
}

fn entity(state: Uuid, access: Access) -> Result<Entity, String> {
    Entity::new(state, "open", Sensitivity::NotSensitive, access).map_err(shown)
}

fn agent(state: Uuid, access: Access) -> Result<Agent, String> {
    Agent::new(state, "active", Sensitivity::NotSensitive, access).map_err(shown)
}

fn nodes(state: Uuid, access: Access) -> Result<Membership, String> {
    let stating = Membership::stating(state, Sensitivity::NotSensitive, access, &["open"], &["member"], Direction::Flat).map_err(shown)?;
    stating.rule("open", "member", unit::membership::Count::any(), unit::membership::Count::any()).and_then(unit::membership::Stating::declared).map_err(shown)
}

#[test]
fn correct_each_unit_kind_reports_the_access_it_was_stated_with_and_reads_it_back_whole() -> Result<(), String> {
    let state = id::issue();
    let entities = (back("e", Class::Entity, &entity(state, Access::Open)?)?.body().access(), back("e", Class::Entity, &entity(state, Access::Closed)?)?.body().access());
    let agents = (back("a", Class::Agent, &agent(state, Access::Open)?)?.body().access(), back("a", Class::Agent, &agent(state, Access::Closed)?)?.body().access());
    let members = (back("m", Class::Membership, &nodes(state, Access::Open)?)?.body().access(), back("m", Class::Membership, &nodes(state, Access::Closed)?)?.body().access());
    let want = (Access::Open, Access::Closed);
    if (entities.clone(), agents.clone(), members.clone()) == (want.clone(), want.clone(), want) { Ok(()) } else { Err(format!("entity {entities:?}, agent {agents:?}, membership {members:?}")) }
}

#[test]
fn correct_the_access_is_part_of_the_version_so_open_and_closed_are_two_bodies() -> Result<(), String> {
    let state = id::issue();
    let (open, closed) = (entity(state, Access::Open)?, entity(state, Access::Closed)?);
    let (open_text, closed_text) = (back("e", Class::Entity, &open)?.encoded(), back("e", Class::Entity, &closed)?.encoded());
    if open != closed && open_text != closed_text { Ok(()) } else { Err(String::from("an open and a closed kind hold one body")) }
}

#[test]
fn correct_a_stored_body_whose_access_is_neither_open_nor_closed_is_refused_jg1268() -> Result<(), String> {
    let state = id::issue();
    let body = back("e", Class::Entity, &entity(state, Access::Open)?)?.encoded();
    let broken = tamper::replaced(&body, &Access::Open.number().to_be_bytes(), &9_i64.to_be_bytes());
    let results = (
        common::read::<Entity>(Class::Entity.number(), "e", 1, &body).map(|_read| ()),
        common::read::<Entity>(Class::Entity.number(), "e", 1, &broken).map(|_read| ()),
    );
    let code = Refusal::AccessUnknown.code();
    if results == (Ok(()), Err(Refusal::AccessUnknown)) && code == "JG1268" {
        Ok(())
    } else {
        Err(format!("a good body read, access 9 refused with JG1268: got {results:?} and {code}"))
    }
}
