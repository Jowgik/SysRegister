//! The state a link's node begins in (ADR 0004; founder-rulings.md#place, 2026-12-01, his "yes" to "may the link lane build points 1 to
//! 6 as proposed above"): the link declaration names it, it is sealed with the kind, and a changed one tightens and loosens. A link that
//! names none reads back as naming none. Each good case has its refusal beside it.

use base::fact::Need;
use base::id::{self, Uuid};
use unit::links::Begins;
use unit::mods::{Change, Shifts};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Class, Shelf, Stored};

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn sale(state: Uuid) -> Result<Entity, String> {
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)
}

fn stored(kind: &Entity) -> Result<Entity, String> {
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("Sale", kind.clone()).map_err(shown)?;
    match Stored::of(Class::Entity.number(), "Sale", 1, &version.encoded()).map_err(shown)? {
        Stored::Entity(back) => Ok(back.body().clone()),
        Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_) => Err(String::from("the stored kind is no entity")),
    }
}

fn begins(kind: &Entity, field: &str) -> Option<Begins> {
    kind.links().of(field).map(|link| link.begins().clone())
}

#[test]
fn correct_the_node_state_a_link_names_is_sealed_and_read_back() -> Result<(), String> {
    let kind = sale(id::issue())?.linked_in("vehicle", "Vehicle", "Deal", "open", Need::Required).map_err(shown)?.linked("buyer", "Buyer", "Deal", Need::Optional).map_err(shown)?;
    let back = stored(&kind)?;
    let got = (back == kind, begins(&back, "vehicle"), begins(&back, "buyer"));
    if got == (true, Some(Begins::In(String::from("open"))), Some(Begins::Unnamed)) { Ok(()) } else { Err(format!("the node states of the links read back: got {got:?}")) }
}

#[test]
fn compatible_a_changed_node_state_tightens_and_loosens_and_the_same_state_changes_nothing() -> Result<(), String> {
    let state = id::issue();
    let open = sale(state)?.linked_in("vehicle", "Vehicle", "Deal", "open", Need::Required).map_err(shown)?;
    let held = sale(state)?.linked_in("vehicle", "Vehicle", "Deal", "held", Need::Required).map_err(shown)?;
    let (_shelf, base) = Shelf::<Entity>::of(id::issue()).declared("Sale", open.clone()).map_err(shown)?;
    let (changed, same) = (held.shift(base.body()), open.shift(base.body()));
    let got = (changed.contains(&Change::Tightens), changed.contains(&Change::Loosens), same.is_empty());
    if got == (true, true, true) { Ok(()) } else { Err(format!("the shift of a changed node state: got {got:?}")) }
}

#[test]
fn deterministic_a_name_no_column_holds_is_refused_at_the_link() -> Result<(), String> {
    let nul = sale(id::issue())?.linked_in("vehicle", "Vehicle", "Deal", "op\0en", Need::Required);
    if nul.is_err() { Ok(()) } else { Err(String::from("a node state with a NUL was declared")) }
}
