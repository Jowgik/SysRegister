//! The state a link's node begins in (ADR 0004; founder-rulings.md#place, 2026-12-01, his "yes" to "may the link lane build points 1 to
//! 6 as proposed above"): the link declaration names it, it is sealed with the kind, and a changed one tightens and loosens. A link that
//! names none reads back as naming none. Each good case has its refusal beside it.

use base::fact::Need;
use base::id::{self, Uuid};
use support::failure::Failure;
use unit::links::Begins;
use unit::mods::{Change, Shifts};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf, Stored};

fn sale(state: Uuid) -> Result<Entity, Refusal> {
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
}

fn stored(kind: &Entity) -> Result<Entity, Failure> {
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("Sale", kind.clone())?;
    match Stored::of(Class::Entity.number(), "Sale", 1, &version.encoded())? {
        Stored::Entity(back) => Ok(back.body().clone()),
        other @ (Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_)) => Err(Failure::missing("stored entity", &other)),
    }
}

fn begins(kind: &Entity, field: &str) -> Option<Begins> {
    kind.links().of(field).map(|link| link.begins().clone())
}

#[test]
fn correct_the_node_state_a_link_names_is_sealed_and_read_back() -> Result<(), Failure> {
    let kind = sale(id::issue())?.linked_in("vehicle", "Vehicle", "Deal", "open", Need::Required)?.linked("buyer", "Buyer", "Deal", Need::Optional)?;
    let back = stored(&kind)?;
    let got = (back == kind, begins(&back, "vehicle"), begins(&back, "buyer"));
    let want = (true, Some(Begins::In(String::from("open"))), Some(Begins::Unnamed));
    if got == want { Ok(()) } else { Err(Failure::unequal("the node states of the links read back", &want, &got)) }
}

#[test]
fn compatible_a_changed_node_state_tightens_and_loosens_and_the_same_state_changes_nothing() -> Result<(), Failure> {
    let state = id::issue();
    let open = sale(state)?.linked_in("vehicle", "Vehicle", "Deal", "open", Need::Required)?;
    let held = sale(state)?.linked_in("vehicle", "Vehicle", "Deal", "held", Need::Required)?;
    let (_shelf, base) = Shelf::<Entity>::of(id::issue()).declared("Sale", open.clone())?;
    let (changed, same) = (held.shift(base.body()), open.shift(base.body()));
    let got = (changed.contains(&Change::Tightens), changed.contains(&Change::Loosens), same.is_empty());
    if got == (true, true, true) { Ok(()) } else { Err(Failure::unequal("the shift of a changed node state", &(true, true, true), &got)) }
}

#[test]
fn deterministic_a_name_no_column_holds_is_refused_at_the_link() -> Result<(), Failure> {
    let nul = sale(id::issue())?.linked_in("vehicle", "Vehicle", "Deal", "op\0en", Need::Required);
    let want = Refusal::Unit(base::refusal::Refusal::TextHoldsNul);
    if nul.as_ref() == Err(&want) { Ok(()) } else { Err(Failure::unrefused(&want, &nul)) }
}
