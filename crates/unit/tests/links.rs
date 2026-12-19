//! A link an entity kind declares (ADR 0004; founder-rulings.md#place, 2026-12-01, "yes. put an agent on it"): a named field with the
//! kind of the unit a start names for it, the kind of node that joins the two and whether a start must name one. The links are the
//! last part of the body and are written only when declared, so a kind with none keeps its bytes. Each good case has its refusal
//! beside it.

use base::fact::Need;
use base::id::{self, Uuid};
use unit::mods::{Change, Shifts};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal;
use unit::shelf::{Body, Class, Shelf, Stored};

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn sale(state: Uuid) -> Result<Entity, String> {
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)
}

fn bytes(kind: &Entity) -> Vec<u8> {
    let mut out = Vec::new();
    kind.put(&mut out);
    out
}

fn stored(kind: &Entity) -> Result<Entity, String> {
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("Sale", kind.clone()).map_err(shown)?;
    match Stored::of(Class::Entity.number(), "Sale", 1, &version.encoded()).map_err(shown)? {
        Stored::Entity(back) => Ok(back.body().clone()),
        Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_) => Err(String::from("the stored kind is no entity")),
    }
}

#[test]
fn correct_a_declared_link_is_sealed_and_read_back_by_its_field() -> Result<(), String> {
    let kind = sale(id::issue())?.linked("vehicle", "Vehicle", "Deal", Need::Required).map_err(shown)?.linked("buyer", "Buyer", "Deal", Need::Optional).map_err(shown)?;
    let back = stored(&kind)?;
    let vehicle = back.links().of("vehicle").map(|link| (link.target().to_owned(), link.through().to_owned(), link.need()));
    let buyer = back.links().of("buyer").map(|link| (link.target().to_owned(), link.through().to_owned(), link.need()));
    let unknown = back.links().of("seller");
    let got = (back == kind, vehicle, buyer, unknown.is_none());
    let want = (true, Some((String::from("Vehicle"), String::from("Deal"), Need::Required)), Some((String::from("Buyer"), String::from("Deal"), Need::Optional)), true);
    if got == want { Ok(()) } else { Err(format!("the sealed links read back: got {got:?}")) }
}

#[test]
fn correct_a_field_declared_twice_is_refused_jg1351() -> Result<(), String> {
    let twice = sale(id::issue())?.linked("vehicle", "Vehicle", "Deal", Need::Required).and_then(|kind| kind.linked("vehicle", "Buyer", "Deal", Need::Optional));
    if twice == Err(Refusal::LinkRepeated) && Refusal::LinkRepeated.code() == "JG1351" { Ok(()) } else { Err(format!("a link field twice want LinkRepeated JG1351, got {twice:?}")) }
}

#[test]
fn compatible_a_kind_with_no_link_writes_the_bytes_it_always_wrote() -> Result<(), String> {
    let state = id::issue();
    let plain = sale(state)?;
    let linked = sale(state)?.linked("vehicle", "Vehicle", "Deal", Need::Required).map_err(shown)?;
    let (old, longer) = (bytes(&plain), bytes(&linked));
    let back = stored(&plain)?;
    if longer.starts_with(&old) && longer.len() > old.len() && back.links().is_empty() && back == plain { Ok(()) } else { Err(String::from("a kind with no link did not keep its bytes, or the linked body does not extend them")) }
}

#[test]
fn deterministic_the_links_of_one_kind_are_one_set_of_bytes_whatever_the_order_declared() -> Result<(), String> {
    let state = id::issue();
    let one = sale(state)?.linked("vehicle", "Vehicle", "Deal", Need::Required).and_then(|kind| kind.linked("buyer", "Buyer", "Deal", Need::Optional)).map_err(shown)?;
    let other = sale(state)?.linked("buyer", "Buyer", "Deal", Need::Optional).and_then(|kind| kind.linked("vehicle", "Vehicle", "Deal", Need::Required)).map_err(shown)?;
    if bytes(&one) == bytes(&other) { Ok(()) } else { Err(String::from("one set of links wrote two sets of bytes")) }
}

#[test]
fn correct_a_trailer_that_states_no_link_is_no_body() -> Result<(), String> {
    let mut body = bytes(&sale(id::issue())?);
    body.extend_from_slice(&0_usize.to_be_bytes());
    let mut input: &[u8] = &body;
    let read = <Entity as Body>::get(&mut input);
    if read.is_err() { Ok(()) } else { Err(String::from("a trailer of no link read back as a body")) }
}

#[test]
fn compatible_a_new_link_adds_and_a_required_one_tightens_and_a_dropped_one_tightens() -> Result<(), String> {
    let state = id::issue();
    let (_shelf, base) = Shelf::<Entity>::of(id::issue()).declared("Sale", sale(state)?).map_err(shown)?;
    let optional = sale(state)?.linked("buyer", "Buyer", "Deal", Need::Optional).map_err(shown)?;
    let required = sale(state)?.linked("vehicle", "Vehicle", "Deal", Need::Required).map_err(shown)?;
    let (_shelf_two, with_buyer) = Shelf::<Entity>::of(id::issue()).declared("Sale", optional.clone()).map_err(shown)?;
    let added = optional.shift(base.body());
    let tighter = required.shift(base.body());
    let dropped = sale(state)?.shift(with_buyer.body());
    let got = (added.contains(&Change::Adds), added.contains(&Change::Tightens), tighter.contains(&Change::Tightens), dropped.contains(&Change::Tightens));
    if got == (true, false, true, true) { Ok(()) } else { Err(format!("the shift of a link added, required or dropped: got {got:?}")) }
}
