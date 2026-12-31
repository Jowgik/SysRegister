//! No duplicate sets, the optional connection rule of the node membership kind (founder-rulings.md, 2026-11-18: "yes. these makes
//! sense"; "we do have an option to declare all. but we must enforce what developer declares. for example, we give the duplicate
//! rule and set rule. but they are optional."). Off until a developer sets it.

use base::id::{self, Uuid};
use std::collections::BTreeMap;
use unit::membership::{Count, Direction, Duplicates, Membership, Node};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

use support::failure::Failure;

mod common;

/// The kind of every member these nodes hold: a unit kind, none of them a node.
const MEMBER: &str = "Item";

fn kind() -> Result<Membership, Refusal> {
    Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["item"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "item", Count::any(), Count::any()))
        .and_then(unit::membership::Stating::declared)
}

fn nodes(held: Vec<(Uuid, Node)>) -> BTreeMap<Uuid, Node> {
    held.into_iter().collect()
}

#[test]
fn correct_membership_a_join_that_makes_two_nodes_hold_the_same_members_is_refused_only_when_the_rule_is_declared_jg1248() -> Result<(), Failure> {
    let allowed = kind()?;
    let refused = kind()?.no_duplicate_nodes();
    let (one, two) = (id::issue(), id::issue());
    let (x, y, z) = (id::issue(), id::issue(), id::issue());
    let held = nodes(vec![(one, Node::in_state("open").with(x, MEMBER, "item").with(y, MEMBER, "item")), (two, Node::in_state("open").with(x, MEMBER, "item"))]);
    let makes_same = |kind: &Membership| kind.joined(&held, two, y, MEMBER, "item");
    let makes_different = |kind: &Membership| kind.joined(&held, two, z, MEMBER, "item");
    let got = (makes_same(&allowed), makes_same(&refused), makes_different(&refused), allowed.duplicates(), refused.duplicates());
    let want = (Ok(()), Err(Refusal::NodeDuplicated), Ok(()), Duplicates::Allowed, Duplicates::Refused);
    if got == want { Ok(()) } else { Err(Failure::unequal("a join that makes two nodes the same, with the rule and without", &want, &got)) }
}

#[test]
fn correct_membership_a_leave_that_makes_two_nodes_hold_the_same_members_and_the_held_design_are_judged_jg1248() -> Result<(), Failure> {
    let refused = kind()?.no_duplicate_nodes();
    let (one, two) = (id::issue(), id::issue());
    let (x, y) = (id::issue(), id::issue());
    let held = nodes(vec![(one, Node::in_state("open").with(x, MEMBER, "item")), (two, Node::in_state("open").with(x, MEMBER, "item").with(y, MEMBER, "item"))]);
    let apart = nodes(vec![(one, Node::in_state("open").with(x, MEMBER, "item")), (two, Node::in_state("open").with(y, MEMBER, "item"))]);
    let empties = nodes(vec![(one, Node::in_state("open")), (two, Node::in_state("open"))]);
    let got = (refused.left(&held, two, y), refused.admits(&held), refused.admits(&apart), refused.admits(&empties));
    let want = (Err(Refusal::NodeDuplicated), Ok(()), Ok(()), Ok(()));
    if got == want { Ok(()) } else { Err(Failure::unequal("a leave that makes two nodes the same, then three designs held", &want, &got)) }
}

#[test]
fn correct_membership_two_nodes_holding_the_same_members_in_the_design_held_are_refused_jg1248() -> Result<(), Failure> {
    let refused = kind()?.no_duplicate_nodes();
    let allowed = kind()?;
    let x = id::issue();
    let held = nodes(vec![(id::issue(), Node::in_state("open").with(x, MEMBER, "item")), (id::issue(), Node::in_state("open").with(x, MEMBER, "item"))]);
    let got = (allowed.admits(&held), refused.admits(&held));
    let want = (Ok(()), Err(Refusal::NodeDuplicated));
    if got == want { Ok(()) } else { Err(Failure::unequal("two nodes the same in the design held, without the rule and with", &want, &got)) }
}

#[test]
fn ssot_membership_the_duplicate_rule_is_read_back_from_what_the_act_declared() -> Result<(), Failure> {
    let kind = kind()?.no_duplicate_nodes().pairs_once();
    let (_shelf, version) = Shelf::<Membership>::of(id::issue()).declared("sets", kind.clone())?;
    let back = common::read::<Membership>(Class::Membership.number(), version.name(), version.version(), &version.encoded())?;
    if *back.body() == kind && back.body().duplicates() == Duplicates::Refused { Ok(()) } else { Err(Failure::unequal("the kind read back with its duplicate rule", &kind, back.body())) }
}
