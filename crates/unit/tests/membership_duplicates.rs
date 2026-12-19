//! No duplicate sets, the optional connection rule of the node membership kind (founder-rulings.md, 2026-11-18: "yes. these makes
//! sense"; "we do have an option to declare all. but we must enforce what developer declares. for example, we give the duplicate
//! rule and set rule. but they are optional."). Off until a developer sets it.

use base::id::{self, Uuid};
use std::collections::BTreeMap;
use unit::membership::{Count, Direction, Duplicates, Membership, Node};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

mod common;

fn shown<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

fn kind() -> Result<Membership, String> {
    Membership::stating(base::id::Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["item"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "item", Count::any(), Count::any()))
        .and_then(unit::membership::Stating::declared)
        .map_err(shown)
}

fn nodes(held: Vec<(Uuid, Node)>) -> BTreeMap<Uuid, Node> {
    held.into_iter().collect()
}

#[test]
fn correct_membership_a_join_that_makes_two_nodes_hold_the_same_members_is_refused_only_when_the_rule_is_declared_jg1248() -> Result<(), String> {
    let allowed = kind()?;
    let refused = kind()?.no_duplicate_nodes();
    let (one, two) = (id::issue(), id::issue());
    let (x, y, z) = (id::issue(), id::issue(), id::issue());
    let held = nodes(vec![(one, Node::in_state("open").with(x, "item").with(y, "item")), (two, Node::in_state("open").with(x, "item"))]);
    let makes_same = |kind: &Membership| kind.joined(&held, two, y, "item");
    let makes_different = |kind: &Membership| kind.joined(&held, two, z, "item");
    let got = (makes_same(&allowed), makes_same(&refused), makes_different(&refused), allowed.duplicates(), refused.duplicates());
    if got == (Ok(()), Err(Refusal::NodeDuplicated), Ok(()), Duplicates::Allowed, Duplicates::Refused) { Ok(()) } else { Err(format!("got {got:?}")) }
}

#[test]
fn correct_membership_a_leave_that_makes_two_nodes_hold_the_same_members_and_the_held_design_are_judged_jg1248() -> Result<(), String> {
    let refused = kind()?.no_duplicate_nodes();
    let (one, two) = (id::issue(), id::issue());
    let (x, y) = (id::issue(), id::issue());
    let held = nodes(vec![(one, Node::in_state("open").with(x, "item")), (two, Node::in_state("open").with(x, "item").with(y, "item"))]);
    let apart = nodes(vec![(one, Node::in_state("open").with(x, "item")), (two, Node::in_state("open").with(y, "item"))]);
    let empties = nodes(vec![(one, Node::in_state("open")), (two, Node::in_state("open"))]);
    let got = (refused.left(&held, two, y), refused.admits(&held), refused.admits(&apart), refused.admits(&empties));
    if got == (Err(Refusal::NodeDuplicated), Ok(()), Ok(()), Ok(())) { Ok(()) } else { Err(format!("got {got:?}")) }
}

#[test]
fn correct_membership_two_nodes_holding_the_same_members_in_the_design_held_are_refused_jg1248() -> Result<(), String> {
    let refused = kind()?.no_duplicate_nodes();
    let allowed = kind()?;
    let x = id::issue();
    let held = nodes(vec![(id::issue(), Node::in_state("open").with(x, "item")), (id::issue(), Node::in_state("open").with(x, "item"))]);
    let got = (allowed.admits(&held), refused.admits(&held));
    if got == (Ok(()), Err(Refusal::NodeDuplicated)) { Ok(()) } else { Err(format!("got {got:?}")) }
}

#[test]
fn ssot_membership_the_duplicate_rule_is_read_back_from_what_the_act_declared() -> Result<(), String> {
    let kind = kind()?.no_duplicate_nodes().pairs_once();
    let (_shelf, version) = Shelf::<Membership>::of(id::issue()).declared("sets", kind.clone()).map_err(shown)?;
    let back = common::read::<Membership>(Class::Membership.number(), version.name(), version.version(), &version.encoded()).map_err(shown)?;
    if *back.body() == kind && back.body().duplicates() == Duplicates::Refused { Ok(()) } else { Err(format!("read back {:?}", back.body())) }
}
