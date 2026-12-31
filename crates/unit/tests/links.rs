//! A link an entity kind declares (ADR 0004; founder-rulings.md#place, 2026-12-01, "yes. put an agent on it"): a named field with the
//! kind of the unit a start names for it, the kind of node that joins the two and whether a start must name one. The links are the
//! last part of the body and are written only when declared, so a kind with none keeps its bytes. Each good case has its refusal
//! beside it.

use base::fact::Need;
use base::id::{self, Uuid};
use support::failure::Failure;
use unit::mods::{Change, Shifts};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Body, Class, Shelf, Stored};

fn sale(state: Uuid) -> Result<Entity, Refusal> {
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
}

fn bytes(kind: &Entity) -> Vec<u8> {
    let mut out = Vec::new();
    kind.put(&mut out);
    out
}

fn stored(kind: &Entity) -> Result<Entity, Failure> {
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("Sale", kind.clone())?;
    match Stored::of(Class::Entity.number(), "Sale", 1, &version.encoded())? {
        Stored::Entity(back) => Ok(back.body().clone()),
        other @ (Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_)) => Err(Failure::missing("stored entity", &other)),
    }
}

#[test]
fn correct_a_declared_link_is_sealed_and_read_back_by_its_field() -> Result<(), Failure> {
    let kind = sale(id::issue())?.linked("vehicle", "Vehicle", "Deal", Need::Required)?.linked("buyer", "Buyer", "Deal", Need::Optional)?;
    let back = stored(&kind)?;
    let vehicle = back.links().of("vehicle").map(|link| (link.target().to_owned(), link.through().to_owned(), link.need()));
    let buyer = back.links().of("buyer").map(|link| (link.target().to_owned(), link.through().to_owned(), link.need()));
    let unknown = back.links().of("seller");
    let got = (back == kind, vehicle, buyer, unknown.is_none());
    let want = (true, Some((String::from("Vehicle"), String::from("Deal"), Need::Required)), Some((String::from("Buyer"), String::from("Deal"), Need::Optional)), true);
    if got == want { Ok(()) } else { Err(Failure::unequal("the sealed links read back", &want, &got)) }
}

#[test]
fn correct_a_field_declared_twice_is_refused_jg1351() -> Result<(), Failure> {
    let twice = sale(id::issue())?.linked("vehicle", "Vehicle", "Deal", Need::Required).and_then(|kind| kind.linked("vehicle", "Buyer", "Deal", Need::Optional));
    if twice == Err(Refusal::LinkRepeated) && Refusal::LinkRepeated.code() == "JG1351" { Ok(()) } else { Err(Failure::unrefused(&Refusal::LinkRepeated, &twice).within("a link field twice, JG1351")) }
}

#[test]
fn compatible_a_kind_with_no_link_writes_the_bytes_it_always_wrote() -> Result<(), Failure> {
    let state = id::issue();
    let plain = sale(state)?;
    let linked = sale(state)?.linked("vehicle", "Vehicle", "Deal", Need::Required)?;
    let (old, longer) = (bytes(&plain), bytes(&linked));
    let back = stored(&plain)?;
    if longer.starts_with(&old) && longer.len() > old.len() && back.links().is_empty() && back == plain { Ok(()) } else { Err(Failure::unequal("a kind with no link keeps its bytes and the linked body extends them", &(plain, old), &(back, longer))) }
}

#[test]
fn deterministic_the_links_of_one_kind_are_one_set_of_bytes_whatever_the_order_declared() -> Result<(), Failure> {
    let state = id::issue();
    let one = sale(state)?.linked("vehicle", "Vehicle", "Deal", Need::Required).and_then(|kind| kind.linked("buyer", "Buyer", "Deal", Need::Optional))?;
    let other = sale(state)?.linked("buyer", "Buyer", "Deal", Need::Optional).and_then(|kind| kind.linked("vehicle", "Vehicle", "Deal", Need::Required))?;
    if bytes(&one) == bytes(&other) { Ok(()) } else { Err(Failure::unequal("the bytes of one set of links in two orders", &bytes(&one), &bytes(&other))) }
}

#[test]
fn correct_a_trailer_that_states_no_link_is_no_body() -> Result<(), Failure> {
    let mut body = bytes(&sale(id::issue())?);
    body.extend_from_slice(&0_usize.to_be_bytes());
    let mut input: &[u8] = &body;
    let read = <Entity as Body>::get(&mut input);
    let want = Refusal::Unit(base::refusal::Refusal::BodyMalformed);
    if read.as_ref() == Err(&want) { Ok(()) } else { Err(Failure::unrefused(&want, &read)) }
}

#[test]
fn compatible_a_new_link_adds_and_a_required_one_tightens_and_a_dropped_one_tightens() -> Result<(), Failure> {
    let state = id::issue();
    let (_shelf, base) = Shelf::<Entity>::of(id::issue()).declared("Sale", sale(state)?)?;
    let optional = sale(state)?.linked("buyer", "Buyer", "Deal", Need::Optional)?;
    let required = sale(state)?.linked("vehicle", "Vehicle", "Deal", Need::Required)?;
    let (_shelf_two, with_buyer) = Shelf::<Entity>::of(id::issue()).declared("Sale", optional.clone())?;
    let added = optional.shift(base.body());
    let tighter = required.shift(base.body());
    let dropped = sale(state)?.shift(with_buyer.body());
    let got = (added.contains(&Change::Adds), added.contains(&Change::Tightens), tighter.contains(&Change::Tightens), dropped.contains(&Change::Tightens));
    let want = (true, false, true, true);
    if got == want { Ok(()) } else { Err(Failure::unequal("the shift of a link added, required or dropped", &want, &got)) }
}
