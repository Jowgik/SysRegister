//! Count rules per state of the node membership kind (founder-rulings.md, 2026-11-17: "1. yes", count rules per state; "4. yes",
//! a count rule may read the member's own state; 2026-11-18: "count can be on both."). Each good case sits beside its refusal,
//! so a refusal cannot pass for the wrong reason.

use base::id::{self, Uuid};
use std::collections::BTreeMap;
use unit::membership::{Count, Direction, Membership, Node};
use unit::refusal::Refusal;
use unit::shelf::{Class, Shelf};

use support::failure::Failure;

mod common;

/// The kind of every member these nodes hold: a unit kind, none of them a node.
const MEMBER: &str = "Item";

/// Nodes `open` and `closed`, members `active` and `idle`. An open node holds at most two active members and any idle; a
/// closed node holds at least one and at most two active members and at most one idle. An active member is in any number of
/// open nodes and at most one closed; an idle member is in at most one open node and at most one closed.
fn kind() -> Result<Membership, Refusal> {
    Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open", "closed"], &["active", "idle"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::at_most(2), Count::any()))
        .and_then(|stating| stating.rule("open", "idle", Count::any(), Count::at_most(1)))
        .and_then(|stating| stating.rule("closed", "active", Count::between(1, 2)?, Count::at_most(1)))
        .and_then(|stating| stating.rule("closed", "idle", Count::at_most(1), Count::at_most(1)))
        .and_then(unit::membership::Stating::declared)
}

fn nodes(held: Vec<(Uuid, Node)>) -> BTreeMap<Uuid, Node> {
    held.into_iter().collect()
}

#[test]
fn correct_count_is_at_least_at_most_between_or_any_and_between_with_its_bounds_reversed_is_refused_jg1240() -> Result<(), Failure> {
    let between = Count::between(2, 4)?;
    let rows = [
        (Count::any().holds(0) && Count::any().holds(usize::MAX), true),
        (Count::at_least(2).holds(1), false),
        (Count::at_least(2).holds(2) && Count::at_least(2).holds(900), true),
        (Count::at_most(2).holds(2), true),
        (Count::at_most(2).holds(3), false),
        (between.holds(1), false),
        (between.holds(2) && between.holds(4), true),
        (between.holds(5), false),
        (Count::between(2, 4)?.inside(&Count::any()), true),
        (Count::any().inside(&between), false),
    ];
    let reversed = Count::between(5, 4);
    if rows.iter().all(|(got, want)| got == want) && reversed == Err(Refusal::CountImpossible) {
        Ok(())
    } else {
        Err(Failure::unequal("each count's rows as (got, want), and bounds reversed", &Refusal::CountImpossible, &(rows, reversed)))
    }
}

#[test]
fn correct_membership_every_pair_of_states_has_its_rule_declared_a_missing_one_is_refused_jg1241() -> Result<(), Failure> {
    let all = kind().is_ok();
    let missing = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active", "idle"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(unit::membership::Stating::declared);
    let repeated = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()));
    let unknown = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active"], Direction::Flat).and_then(|stating| stating.rule("shut", "active", Count::any(), Count::any()));
    let twice = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open", "open"], &["active"], Direction::Flat);
    let none = Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &[], &["active"], Direction::Flat);
    let got = (all, missing.err(), repeated.err(), unknown.err(), twice.err(), none.err());
    let want = (true, Some(Refusal::RuleMissing), Some(Refusal::RuleRepeated), Some(Refusal::StateUnknown), Some(Refusal::StateRepeated), Some(Refusal::StatesNone));
    if got == want { Ok(()) } else { Err(Failure::unequal("all rules, one missing, one repeated, a state unknown, one twice, none", &want, &got)) }
}

#[test]
fn correct_membership_a_join_is_judged_by_upper_bounds_and_a_third_active_member_in_an_open_node_is_refused_jg1216() -> Result<(), Failure> {
    let kind = kind()?;
    let node = id::issue();
    let (first, second, third) = (id::issue(), id::issue(), id::issue());
    let held = nodes(vec![(node, Node::in_state("open").with(first, MEMBER, "active").with(second, MEMBER, "active"))]);
    let one_more_idle = kind.joined(&held, node, third, MEMBER, "idle");
    let one_more_active = kind.joined(&held, node, third, MEMBER, "active");
    let empty = held_empty(node);
    let first_of_closed = kind.joined(&empty, node, first, MEMBER, "active");
    let got = (one_more_idle, one_more_active, first_of_closed);
    let want = (Ok(()), Err(Refusal::NodeSizeWrong), Ok(()));
    if got == want { Ok(()) } else { Err(Failure::unequal("one more idle, one more active, the first of a closed node", &want, &got)) }
}

fn held_empty(node: Uuid) -> BTreeMap<Uuid, Node> {
    nodes(vec![(node, Node::in_state("closed"))])
}

#[test]
fn correct_membership_a_count_rule_reads_the_members_own_state_jg1217() -> Result<(), Failure> {
    let kind = kind()?;
    let (first, second, idle, active) = (id::issue(), id::issue(), id::issue(), id::issue());
    let held = nodes(vec![(first, Node::in_state("open").with(idle, MEMBER, "idle").with(active, MEMBER, "active")), (second, Node::in_state("open"))]);
    let idle_in_a_second_open_node = kind.joined(&held, second, idle, MEMBER, "idle");
    let active_in_a_second_open_node = kind.joined(&held, second, active, MEMBER, "active");
    let got = (idle_in_a_second_open_node, active_in_a_second_open_node);
    let want = (Err(Refusal::MemberDegreeWrong), Ok(()));
    if got == want { Ok(()) } else { Err(Failure::unequal("an idle member is in at most one open node and an active one in any", &want, &got)) }
}

#[test]
fn correct_membership_a_leave_below_a_lower_bound_is_refused_and_one_above_it_is_not_jg1216() -> Result<(), Failure> {
    let kind = kind()?;
    let node = id::issue();
    let (first, second) = (id::issue(), id::issue());
    let held = nodes(vec![(node, Node::in_state("closed").with(first, MEMBER, "active").with(second, MEMBER, "active"))]);
    let from_two = kind.left(&held, node, first);
    let one_left = nodes(vec![(node, Node::in_state("closed").with(first, MEMBER, "active"))]);
    let from_one = kind.left(&one_left, node, first);
    let absent = kind.left(&held, node, id::issue());
    let got = (from_two, from_one, absent);
    let want = (Ok(()), Err(Refusal::NodeSizeWrong), Err(Refusal::MemberAbsent));
    if got == want { Ok(()) } else { Err(Failure::unequal("a leave from two, from one, and of a member absent", &want, &got)) }
}

#[test]
fn correct_membership_a_node_moves_to_a_state_only_when_its_members_meet_that_states_lower_bound_jg1216() -> Result<(), Failure> {
    let kind = kind()?;
    let (empty, one) = (id::issue(), id::issue());
    let (member, other) = (id::issue(), id::issue());
    let held = nodes(vec![(empty, Node::in_state("open")), (one, Node::in_state("open").with(member, MEMBER, "active")), (id::issue(), Node::in_state("open").with(other, MEMBER, "active"))]);
    let got = (kind.node_moved(&held, empty, "closed"), kind.node_moved(&held, one, "closed"), kind.node_moved(&held, one, "shut"));
    let want = (Err(Refusal::NodeSizeWrong), Ok(()), Err(Refusal::StateUnknown));
    if got == want { Ok(()) } else { Err(Failure::unequal("a closed node holds one active member at least", &want, &got)) }
}

#[test]
fn correct_membership_a_member_moves_to_a_state_only_when_the_rules_of_that_state_hold_for_it_jg1217() -> Result<(), Failure> {
    let kind = kind()?;
    let (one, two) = (id::issue(), id::issue());
    let (mover, other) = (id::issue(), id::issue());
    let held_two = nodes(vec![(one, Node::in_state("open").with(mover, MEMBER, "active").with(other, MEMBER, "active")), (two, Node::in_state("open").with(mover, MEMBER, "active"))]);
    let to_idle = kind.member_moved(&held_two, mover, "idle");
    let single = nodes(vec![(one, Node::in_state("open").with(mover, MEMBER, "active"))]);
    let to_idle_in_one = kind.member_moved(&single, mover, "idle");
    let got = (to_idle, to_idle_in_one);
    let want = (Err(Refusal::MemberDegreeWrong), Ok(()));
    if got == want { Ok(()) } else { Err(Failure::unequal("an idle member is in at most one open node", &want, &got)) }
}

#[test]
fn correct_membership_the_held_design_settles_under_every_rule_jg1216() -> Result<(), Failure> {
    let kind = kind()?;
    let (a, b) = (id::issue(), id::issue());
    let good = nodes(vec![(a, Node::in_state("closed").with(b, MEMBER, "active"))]);
    let too_few = nodes(vec![(a, Node::in_state("closed").with(b, MEMBER, "idle"))]);
    let unknown_state = nodes(vec![(a, Node::in_state("closed").with(b, MEMBER, "gone"))]);
    let got = (kind.admits(&good), kind.admits(&too_few), kind.admits(&unknown_state));
    let want = (Ok(()), Err(Refusal::NodeSizeWrong), Err(Refusal::StateUnknown));
    if got == want { Ok(()) } else { Err(Failure::unequal("a design that settles, one with too few, one in an unknown state", &want, &got)) }
}

#[test]
fn correct_membership_pair_uniqueness_is_off_until_declared_and_a_pair_in_two_nodes_is_refused_when_it_is_jg1233() -> Result<(), Failure> {
    let any = kind()?;
    let paired = kind()?.pairs_once();
    let (one, two) = (id::issue(), id::issue());
    let (x, y) = (id::issue(), id::issue());
    let held = nodes(vec![(one, Node::in_state("open").with(x, MEMBER, "active").with(y, MEMBER, "active")), (two, Node::in_state("open").with(x, MEMBER, "active"))]);
    let join_second = |kind: &Membership| kind.joined(&held, two, y, MEMBER, "active");
    let got = (join_second(&any), join_second(&paired));
    let want = (Ok(()), Err(Refusal::PairRepeated));
    if got == want { Ok(()) } else { Err(Failure::unequal("a pair in two nodes, without the rule and with", &want, &got)) }
}

#[test]
fn ssot_membership_the_rules_are_read_back_from_what_the_act_declared() -> Result<(), Failure> {
    let kind = kind()?.pairs_once();
    let (_shelf, version) = Shelf::<Membership>::of(id::issue()).declared("groups", kind.clone())?;
    let back = common::read::<Membership>(Class::Membership.number(), version.name(), version.version(), &version.encoded())?;
    let rule = back.body().rule("closed", "active");
    if *back.body() == kind && rule == Some((Count::between(1, 2)?, Count::at_most(1))) { Ok(()) } else { Err(Failure::unequal("the kind read back with its rules", &kind, back.body())) }
}

#[test]
fn deterministic_membership_the_same_declaration_encodes_to_the_same_body() -> Result<(), Failure> {
    let (first, second) = (kind()?, kind()?);
    let (a, b) = (Shelf::<Membership>::of(id::issue()).declared("g", first)?.1, Shelf::<Membership>::of(id::issue()).declared("g", second)?.1);
    if a.encoded() == b.encoded() { Ok(()) } else { Err(Failure::unequal("the bytes of two equal kinds", &a.encoded(), &b.encoded())) }
}

#[test]
fn enforced_membership_a_body_missing_a_rule_is_refused_when_read_back_jg1200() -> Result<(), Failure> {
    let kind = kind()?;
    let (_shelf, version) = Shelf::<Membership>::of(id::issue()).declared("groups", kind)?;
    let body = version.encoded();
    let cut_at = body.len().checked_sub(12).ok_or_else(|| Failure::missing("twelve bytes to cut", &body))?;
    let cut = body.get(..cut_at).ok_or_else(|| Failure::missing("body before the cut", &body))?;
    let result = common::read::<Membership>(Class::Membership.number(), "groups", 1, cut);
    let want = Refusal::Unit(base::refusal::Refusal::BodyMalformed);
    if result.as_ref().err() == Some(&want) { Ok(()) } else { Err(Failure::unrefused(&want, &result)) }
}
