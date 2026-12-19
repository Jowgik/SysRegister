//! Memberships changed at any node (founder-rulings.md#transaction, rule 1, and answer 1: "approved the recommendations.";
//! design.md section 3).
//! A round asks its joins and leaves as a typed part of its transaction, naming units it holds; the node holds no membership
//! row; the current members are a fold of the transactions' rows only. Each rule has its good case beside its refusal.

use crate::common::{Mounting as _, Lane, World, applied, count, denied, ok, one, rows, run, shown};
use action::Row as ActionRow;
use store::action::Column as ActionColumn;
use base::id::Uuid;
use node::change::{Change, Step};
use store::node::change::Column as MembershipColumn;
use node::link::Beginning;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use node::roster::{Joined, Roster};
use node::Header as NodeHeader;
use store::node::Column as NodeColumn;
use engine::cause::Cause;
use engine::command::{Command, Starting};
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use seal::publish::Publication;
use std::sync::Arc;
use transaction::Header;

fn node_cause(refusal: NodeRefusal) -> Cause {
    Cause::of_node(refusal)
}

/// The memberships stored, and the roster they fold to.
async fn standing(lane: &Lane, writer: &Writer, world: &World) -> Result<(Vec<Change<base::mark::Read>>, Roster), String> {
    let changes: Vec<Change<base::mark::Read>> = rows(&lane.walls, writer, MembershipColumn::Table).await?;
    let roster = Roster::from_latest(world.wall, &changes).map_err(shown)?;
    Ok((changes, roster))
}

async fn members_of(lane: &Lane, writer: &Writer, world: &World, node: Uuid) -> Result<Vec<Member>, String> {
    Ok(listed(standing(lane, writer, world).await?.1.members(node)))
}

/// The members a roster holds under a node as the list the checks compare: a node no row ever joined holds none.
fn listed(joined: Joined<'_, Member>) -> Vec<Member> {
    match joined {
        Joined::Ever(members) => members.iter().cloned().collect(),
        Joined::Never => Vec::new(),
    }
}

fn sorted(mut members: Vec<Member>) -> Vec<Member> {
    members.sort();
    members
}

/// A started unit the caller holds: the start applied on its own.
async fn unit(world: &World, writer: &Writer, minor: i64) -> Result<Starting, String> {
    let starting = world.valued_starting(World::sides(true, true))?;
    ok(writer.apply(world.starts(&starting)?).await, "a unit started")?;
    if minor != 0 {
        ok(writer.apply(world.change(starting.unit(), minor)?).await, "a unit given value")?;
    }
    Ok(starting)
}

fn linking(world: &World, reason: &str) -> Result<Command, String> {
    world.command(reason, Vec::new())
}

async fn verified(lane: &Lane, writer: &Writer, what: &str) -> Result<(), String> {
    let report = lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)?;
    if report.findings().is_empty() { Ok(()) } else { Err(format!("{what}: not clean: {:?}", report.findings())) }
}

/// A node begun by `first`, applied: the node the caller holds, and the transaction that made it.
async fn begun(world: &World, writer: &Writer, first: &Starting) -> Result<(Beginning, Uuid), String> {
    let begins = linking(world, "a node begun")?;
    let node = Beginning::by(world.wall, begins.transaction(), 0, first, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
    let done = applied(writer.apply(begins.beginning(node.clone())).await, "a node begun by its first member")?;
    Ok((node, done.transaction()))
}

#[test]
fn correct_a_node_is_begun_by_its_first_member_with_the_others_in_one_transaction() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (a, b) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?);
        let nodes = count(&lane.walls, &writer, NodeColumn::Table).await?;
        let begins = linking(&world, "a node begun with two members")?;
        let node = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(&b);
        let done = applied(writer.apply(begins.beginning(node.clone())).await, "a node begun")?;
        let at = node::link::Meeting::node(&node);
        if sorted(members_of(&lane, &writer, &world, at).await?) != sorted(vec![Member::Record(a.unit()), Member::Record(b.unit())]) {
            return Err(String::from("the node's members are not the two that began it"));
        }
        if Some(count(&lane.walls, &writer, NodeColumn::Table).await?) != nodes.checked_add(2) {
            return Err(String::from("a begun node writes one node row, and the act of the round its own"));
        }
        let (changes, _roster) = standing(&lane, &writer, &world).await?;
        let here: Vec<&Change<base::mark::Read>> = changes.iter().filter(|change| change.node() == at).collect();
        if here.len() != 2 || here.iter().any(|change| change.transaction() != done.transaction() || change.step() != Step::Join) {
            return Err(String::from("each membership of the node is a join, a row of the transaction that began it"));
        }
        Ok(())
    })
}

#[test]
fn correct_a_unit_joins_a_node_begun_earlier_and_a_current_member_cannot_join_again() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (a, b) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?);
        let (node, _tx) = begun(&world, &writer, &a).await?;
        ok(writer.apply(linking(&world, "b joins")?.joining(&b, &node)).await, "a join at a node begun earlier")?;
        let at = node::link::Meeting::node(&node);
        if sorted(members_of(&lane, &writer, &world, at).await?) != sorted(vec![Member::Record(a.unit()), Member::Record(b.unit())]) {
            return Err(String::from("the joined unit is not a member"));
        }
        let before = count(&lane.walls, &writer, MembershipColumn::Table).await?;
        denied(
            writer.apply(linking(&world, "b joins again")?.joining(&b, &node)).await,
            node_cause(NodeRefusal::AlreadyMember),
            "a join of a current member",
        )?;
        // A refused round writes no membership row: its act node's members are derived (design.md section 3) and none of the
        // request's are written.
        if count(&lane.walls, &writer, MembershipColumn::Table).await? != before {
            return Err(String::from("a refused join wrote a membership of the request"));
        }
        Ok(())
    })
}

#[test]
fn correct_a_leave_is_a_new_row_and_a_non_member_cannot_leave() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (a, b, c) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?, unit(&world, &writer, 3).await?);
        let begins = linking(&world, "begun")?;
        let node = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(&b);
        ok(writer.apply(begins.beginning(node.clone())).await, "a node begun")?;
        let (before, _roster) = standing(&lane, &writer, &world).await?;
        ok(writer.apply(linking(&world, "b leaves")?.leaving(&b, &node)).await, "a leave of a current member")?;
        let (after, roster) = standing(&lane, &writer, &world).await?;
        let at = node::link::Meeting::node(&node);
        if listed(roster.members(at)) != vec![Member::Record(a.unit())] {
            return Err(String::from("after the leave the node holds a alone"));
        }
        // Immutable: every row of before is still there unchanged, and the leave is a new row.
        if !before.iter().all(|row| after.contains(row)) {
            return Err(String::from("a row that stood changed or went"));
        }
        if !after.iter().any(|row| row.step() == Step::Leave && row.member() == Member::Record(b.unit()) && row.node() == at) {
            return Err(String::from("the leave is no row"));
        }
        let held = count(&lane.walls, &writer, MembershipColumn::Table).await?;
        denied(
            writer.apply(linking(&world, "c leaves")?.leaving(&c, &node)).await,
            node_cause(NodeRefusal::NotMember),
            "a leave of a unit that is no member",
        )?;
        denied(
            writer.apply(linking(&world, "b leaves again")?.leaving(&b, &node)).await,
            node_cause(NodeRefusal::NotMember),
            "a leave of a unit that already left",
        )?;
        if count(&lane.walls, &writer, MembershipColumn::Table).await? != held {
            return Err(String::from("a refused leave wrote a membership of the request"));
        }
        Ok(())
    })
}

#[test]
fn correct_a_move_is_a_leave_and_a_join_in_two_acts_and_a_join_again_is_a_new_row() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (a, b, c) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?, unit(&world, &writer, 3).await?);
        let (one_node, _tx) = begun(&world, &writer, &a).await?;
        let (other, _tx) = begun(&world, &writer, &b).await?;
        ok(writer.apply(linking(&world, "c joins")?.joining(&c, &one_node)).await, "c joins the first node")?;
        // A move is a leave and a join, two operations and so two acts (design.md 4.2).
        let left = applied(writer.apply(linking(&world, "c leaves")?.leaving(&c, &one_node)).await, "a leave")?;
        let joined = applied(writer.apply(linking(&world, "c joins the other node")?.joining(&c, &other)).await, "a join")?;
        let (changes, roster) = standing(&lane, &writer, &world).await?;
        let (first, second) = (node::link::Meeting::node(&one_node), node::link::Meeting::node(&other));
        if listed(roster.members(first)) != vec![Member::Record(a.unit())] || sorted(listed(roster.members(second))) != sorted(vec![Member::Record(b.unit()), Member::Record(c.unit())]) {
            return Err(String::from("after the move c is at the second node only"));
        }
        let of_move: Vec<&Change<base::mark::Read>> = changes
            .iter()
            .filter(|change| (change.transaction() == left.transaction() && change.node() == first) || (change.transaction() == joined.transaction() && change.node() == second))
            .collect();
        if of_move.len() != 2 {
            return Err(String::from("a move is two rows, one of each of its two acts"));
        }
        // c joins the first node again: a new row; the earlier join and leave stay.
        let before = changes.len();
        ok(writer.apply(linking(&world, "c returns")?.joining(&c, &one_node)).await, "a join again after a leave")?;
        let (after, roster) = standing(&lane, &writer, &world).await?;
        if !listed(roster.members(first)).contains(&Member::Record(c.unit())) {
            return Err(String::from("c is not back"));
        }
        let rows_of_c = after.iter().filter(|row| row.node() == first && row.member() == Member::Record(c.unit())).count();
        if rows_of_c != 3 || Some(after.len()) != before.checked_add(1) {
            return Err(format!("join, leave and join again are three rows of c at the node, got {rows_of_c}"));
        }
        Ok(())
    })
}

#[test]
fn correct_a_node_is_a_member_of_a_node_and_a_node_inside_itself_or_a_loop_of_nodes_is_refused() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (a, b, c) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?, unit(&world, &writer, 3).await?);
        let (inner, _tx) = begun(&world, &writer, &a).await?;
        let begins = linking(&world, "an outer node begun by the inner")?;
        let outer = Beginning::by(world.wall, begins.transaction(), 0, &inner, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(&b);
        ok(writer.apply(begins.beginning(outer.clone())).await, "a node inside a node")?;
        let (outer_at, inner_at) = (node::link::Meeting::node(&outer), node::link::Meeting::node(&inner));
        if !members_of(&lane, &writer, &world, outer_at).await?.contains(&Member::Node(inner_at)) {
            return Err(String::from("the inner node is no member of the outer"));
        }
        // A node inside itself, and the outer node inside the inner one it holds: loops, refused with their own code
        // (founder-rulings.md#place, "A": "a join that would make a node a member of itself, or close a loop of nodes, is refused").
        denied(writer.apply(linking(&world, "a node inside itself")?.joining(&inner, &inner)).await, node_cause(NodeRefusal::NodeLoop), "a node a member of itself")?;
        denied(writer.apply(linking(&world, "a loop of two")?.joining(&outer, &inner)).await, node_cause(NodeRefusal::NodeLoop), "a loop of two nodes")?;
        // A loop through three nodes: the inner is in the outer, the outer in the top; the top joins the inner.
        let begins = linking(&world, "a top node begun by the outer")?;
        let top = Beginning::by(world.wall, begins.transaction(), 0, &outer, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(&c);
        ok(writer.apply(begins.beginning(top.clone())).await, "a node inside a node inside a node")?;
        denied(writer.apply(linking(&world, "a loop of three")?.joining(&top, &inner)).await, node_cause(NodeRefusal::NodeLoop), "a loop of three nodes")?;
        if members_of(&lane, &writer, &world, inner_at).await?.iter().any(|member| matches!(member, Member::Node(_))) {
            return Err(String::from("a refused loop left a node inside the inner node"));
        }
        // Beside the refusals: a node that closes no loop joins, and the join that closed one is allowed once the edge it
        // would have closed is gone (the request changes no membership but the one it asks, and the roster is the only judge).
        let (side, _tx) = begun(&world, &writer, &c).await?;
        ok(writer.apply(linking(&world, "a node that closes no loop")?.joining(&side, &top)).await, "a node joins a node it is no part of")?;
        ok(writer.apply(linking(&world, "the inner leaves the outer")?.leaving(&inner, &outer)).await, "the inner node leaves")?;
        ok(writer.apply(linking(&world, "no loop now")?.joining(&outer, &inner)).await, "the outer node joins the inner once the inner left it")?;
        // Two joins of one request that close a loop between them are refused whole.
        let (p, q) = (unit(&world, &writer, 4).await?, unit(&world, &writer, 5).await?);
        let ((first, _tx), (second, _tx_second)) = (begun(&world, &writer, &p).await?, begun(&world, &writer, &q).await?);
        denied(
            writer.apply(linking(&world, "both ways")?.joining(&first, &second).joining(&second, &first)).await,
            node_cause(NodeRefusal::NodeLoop),
            "two joins of one request that close a loop",
        )?;
        ok(writer.apply(linking(&world, "one way")?.joining(&first, &second)).await, "one of the two joins alone")?;
        Ok(())
    })
}

#[test]
fn correct_a_node_that_is_none_a_member_that_is_none_and_an_acts_node_are_refused() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = unit(&world, &writer, 1).await?;
        let (node, _tx) = begun(&world, &writer, &a).await?;
        let never_begun = Beginning::by(world.wall, base::id::issue(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        denied(
            writer.apply(linking(&world, "a join at a node nobody began")?.joining(&a, &never_begun)).await,
            node_cause(NodeRefusal::NodeUnknown),
            "a node of no wall",
        )?;
        let never_started = world.valued_starting(World::sides(true, true))?;
        denied(
            writer.apply(linking(&world, "a join of a unit nobody started")?.joining(&never_started, &node)).await,
            node_cause(NodeRefusal::MemberUnknown),
            "a member that is no unit of the wall",
        )?;
        // An act's node takes its members from its act only.
        let nodes: Vec<NodeHeader<base::mark::Read>> = rows(&lane.walls, &writer, NodeColumn::Table).await?;
        let actions: Vec<ActionRow<base::mark::Read>> = rows(&lane.walls, &writer, ActionColumn::Table).await?;
        let act_node = nodes.iter().find(|header| actions.iter().any(|action| action.node() == header.id())).ok_or_else(|| String::from("no act node"))?;
        denied(
            writer.apply(linking(&world, "a join at an act's node")?.joining(&a, act_node)).await,
            node_cause(NodeRefusal::ActNodeTakesNoRequest),
            "a request at an act's node",
        )?;
        // The good case beside each refusal: the same unit joins the node begun.
        let b = unit(&world, &writer, 2).await?;
        ok(writer.apply(linking(&world, "b joins")?.joining(&b, &node)).await, "a join beside the refusals")?;
        // A unit started joins in an act of its own: a start and a join are two operations, and an act calls one (design.md 4.2).
        let c = unit(&world, &writer, 3).await?;
        ok(writer.apply(linking(&world, "c joins")?.joining(&c, &node)).await, "a unit started, then joined")?;
        let d = world.valued_starting(World::sides(true, true))?;
        denied(
            writer.apply(world.delivered(linking(&world, "d is started and joins")?.starting(d.clone()).joining(&d, &node))?).await,
            node_cause(NodeRefusal::OperationNotOne),
            "a start and a join in one act",
        )?;
        denied(
            writer.apply(world.delivered(world.change(base::id::issue(), 1)?.joining(&b, &node))?).await,
            node_cause(NodeRefusal::OperationNotOne),
            "a request beside a path in one act",
        )?;
        Ok(())
    })
}

#[test]
fn correct_a_node_begun_under_an_id_its_wall_holds_is_refused_and_one_under_a_new_id_is_begun() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let (a, b) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?);
        let (node, _tx) = begun(&world, &writer, &a).await?;
        // A structural node's id: held, refused with its own code.
        denied(
            writer.apply(linking(&world, "a node under a held id")?.beginning(Beginning::by(node.wall(), node.tx(), node.position(), &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?))).await,
            node_cause(NodeRefusal::NodeIdHeld),
            "a node begun under a node's id",
        )?;
        // One id begun twice by one request: the second takes an id the first holds.
        let begins = linking(&world, "one id begun twice")?;
        let twice = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        denied(
            writer.apply(begins.beginning(twice.clone()).beginning(twice)).await,
            node_cause(NodeRefusal::NodeIdHeld),
            "one id begun twice in one request",
        )?;
        // The good case beside the refusals: two nodes under new ids in one request.
        let two = linking(&world, "two nodes")?;
        let (by_a, by_b) = (Beginning::by(world.wall, two.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?), Beginning::by(world.wall, two.transaction(), 1, &b, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?));
        ok(writer.apply(two.beginning(by_a).beginning(by_b)).await, "two nodes begun under new ids")
    })
}

#[test]
fn correct_a_node_begun_under_an_id_not_derived_from_its_wall_transaction_and_position_is_refused_and_one_derived_is_begun() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let a = unit(&world, &writer, 1).await?;
        // An id derived for another wall, for another transaction, for another position, and one the caller chose: none held,
        // each refused.
        let (elsewhere, earlier, later, chosen) = (
            linking(&world, "another wall's id")?,
            linking(&world, "another transaction's id")?,
            linking(&world, "another position's id")?,
            linking(&world, "a chosen id")?,
        );
        let forged = [
            (Beginning::by(base::id::issue(), elsewhere.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?), elsewhere, "an id derived for another wall"),
            (Beginning::by(world.wall, chosen.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?), earlier, "an id derived for another transaction"),
            (Beginning::by(world.wall, later.transaction(), 1, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?), later, "an id derived for another position"),
        ];
        for (taken, asking, what) in forged {
            denied(writer.apply(asking.beginning(taken)).await, node_cause(NodeRefusal::NodeIdNotIssued), what)?;
        }
        // The good case beside the refusals: the id derived for this wall, this transaction and position 0, restored as a stored
        // command holds it.
        let good = linking(&world, "a node under its derived id")?;
        let derived = Beginning::by(world.wall, good.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        ok(
            writer.apply(good.beginning(Beginning::restored(derived.wall(), derived.tx(), derived.position(), Member::Record(a.unit()), &[], vec![crate::common::node_open()?], crate::common::node_under()?).map_err(shown)?)).await,
            "a node under the id its wall, transaction and position give",
        )
    })
}

#[test]
fn atomic_a_refused_round_writes_no_membership_of_its_request_and_no_node() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = unit(&world, &writer, 1).await?;
        let (node, _tx) = begun(&world, &writer, &a).await?;
        let (changes, nodes) = (count(&lane.walls, &writer, MembershipColumn::Table).await?, count(&lane.walls, &writer, NodeColumn::Table).await?);
        // One join is good and a begun node rides with it; the second join is a current member: the round is refused whole.
        let b = unit(&world, &writer, 2).await?;
        let (changes, nodes) = (
            // b's start and the act that gives b value write no membership row: an act node's members are derived.
            changes,
            nodes.checked_add(2).ok_or_else(|| String::from("count"))?,
        );
        let command = linking(&world, "a good join, a begun node and a bad join")?;
        let begun_here = Beginning::by(world.wall, command.transaction(), 0, &b, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        let command = command.joining(&b, &node).beginning(begun_here).joining(&a, &node);
        denied(writer.apply(command).await, node_cause(NodeRefusal::AlreadyMember), "a round with one bad join")?;
        // Its own refusal: the act's node; no node begun, no membership row of the request or of the act.
        if count(&lane.walls, &writer, MembershipColumn::Table).await? != changes
            || count(&lane.walls, &writer, NodeColumn::Table).await? != nodes.checked_add(1).ok_or_else(|| String::from("count"))?
        {
            return Err(String::from("a refused round wrote more than its refusal's own act node and memberships"));
        }
        let roster = standing(&lane, &writer, &world).await?.1;
        if listed(roster.members(node::link::Meeting::node(&node))) != vec![Member::Record(a.unit())] {
            return Err(String::from("the good join of a refused round stands"));
        }
        Ok(())
    })
}

#[test]
fn concurrent_two_transactions_racing_to_leave_one_membership_one_applies_one_is_refused() -> Result<(), String> {
    run(async {
        for _round in 0..20 {
            let mut world = World::mounting().with_nodes();
            let (lane, writer) = one(&mut world).await?;
            let (a, b) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?);
            let begins = linking(&world, "begun")?;
            let node = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(&b);
            ok(writer.apply(begins.beginning(node.clone())).await, "a node begun")?;
            let gate = Arc::new(tokio::sync::Barrier::new(2));
            let mut handles = Vec::new();
            for reason in ["first leaves", "second leaves"] {
                let (writer, command, gate) = (writer.clone(), linking(&world, reason)?.leaving(&b, &node), Arc::clone(&gate));
                handles.push(tokio::spawn(async move {
                    let _turn = gate.wait().await;
                    writer.apply(command).await
                }));
            }
            let mut outcomes = Vec::new();
            for handle in handles {
                outcomes.push(handle.await.map_err(shown)?.map_err(shown)?);
            }
            let applied_count = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
            let refused_count = outcomes
                .iter()
                .filter(|outcome| matches!(outcome, Outcome::Refused(done) if done.cause() == node_cause(NodeRefusal::NotMember)))
                .count();
            if applied_count != 1 || refused_count != 1 {
                return Err(format!("two leaves of one membership: want one applied and one NotMember, got {outcomes:?}"));
            }
            let at = node::link::Meeting::node(&node);
            if members_of(&lane, &writer, &world, at).await? != vec![Member::Record(a.unit())] {
                return Err(String::from("after the race b is not out"));
            }
        }
        Ok(())
    })
}

#[test]
fn deterministic_the_same_membership_commands_replayed_on_a_second_database_give_the_same_members() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = crate::common::founded(&mut world, Clock::System).await?;
        let (a, b) = (world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, true))?);
        let begins = linking(&world, "begun")?;
        let node = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        let mut commands: Vec<engine::command::Command> = vec![world.bootstrap()?.into(), world.moves_to_node_kind().await?];
        commands.extend(world.moves_to_valued_kinds().await?);
        commands.extend([
            world.opens_treasury()?,
            world.starts(&a)?,
            world.change(a.unit(), 1)?,
            world.starts(&b)?,
            world.change(b.unit(), 2)?,
            begins.beginning(node.clone()),
            linking(&world, "b joins")?.joining(&b, &node),
            linking(&world, "b joins again")?.joining(&b, &node),
            linking(&world, "a leaves")?.leaving(&a, &node),
        ]);
        let mut outcomes = Vec::new();
        for command in &commands {
            outcomes.push(writer.apply(command.clone()).await.map_err(shown)?);
        }
        let first = standing(&lane, &writer, &world).await?.1;
        let by: Header<engine::cause::Cause, base::mark::Read> = crate::common::recorded(&lane.walls, &writer).await?;
        let second_lane = lane.sharing().await?;
        let mut times = vec![world.founded()?];
        times.extend(outcomes.clone());
        let second_writer = second_lane.refound(&world, &by, Clock::Replay(times)).await?;
        let mut again = Vec::new();
        for command in &commands {
            again.push(second_writer.apply(command.clone()).await.map_err(shown)?);
        }
        let second = standing(&second_lane, &writer, &world).await?.1;
        let at = node::link::Meeting::node(&node);
        if outcomes != again || first != second || listed(first.members(at)) != vec![Member::Record(b.unit())] {
            return Err(String::from("a replay gave other outcomes or other members"));
        }
        Ok(())
    })
}

#[test]
fn audited_a_membership_names_its_transaction_its_reason_and_its_trigger() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (a, b) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?);
        let (node, _tx) = begun(&world, &writer, &a).await?;
        let done = applied(writer.apply(linking(&world, "b is welcomed")?.joining(&b, &node)).await, "a join with a reason")?;
        let (changes, _roster) = standing(&lane, &writer, &world).await?;
        let change = changes
            .iter()
            .find(|change| change.member() == Member::Record(b.unit()) && change.node() == node::link::Meeting::node(&node))
            .ok_or_else(|| String::from("no row of the join"))?;
        let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, &writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|header| header.id() == change.transaction()).ok_or_else(|| String::from("the row names no transaction"))?;
        // The act's node holds its trigger among its members, derived from the act (design.md section 3).
        let act_nodes: Vec<action::node::Row<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, &writer, store::action::node::Column::Table).await?;
        let act_node = act_nodes.iter().find(|row| row.transaction() == done.transaction()).ok_or_else(|| String::from("the act has no node row"))?;
        let at_node = lane.walls.act_members(&writer, act_node.node()).await.map_err(shown)?.contains(&Member::Trigger(header.trigger()));
        if header.reason() == "b is welcomed" && change.transaction() == done.transaction() && at_node {
            Ok(())
        } else {
            Err(String::from("the join does not show who, why and which transaction"))
        }
    })
}

#[test]
fn connected_a_membership_in_another_wall_is_refused() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let mut other = World::mounting().with_nodes();
        let lane = crate::common::lane_of(4).await?;
        let (here, there) = (lane.found(&mut world, Clock::System).await?, lane.found(&mut other, Clock::System).await?);
        world.wall = here.wall();
        other.wall = there.wall();
        world.boot(&here).await?;
        ok(here.apply(world.opens_treasury()?).await, "the treasury of this wall")?;
        other.boot(&there).await?;
        ok(there.apply(other.opens_treasury()?).await, "the treasury of the other wall")?;
        let a = unit(&world, &here, 1).await?;
        let (node, _tx) = begun(&world, &here, &a).await?;
        let theirs = unit(&other, &there, 1).await?;
        denied(
            there.apply(linking(&other, "a join at another wall's node")?.joining(&theirs, &node)).await,
            node_cause(NodeRefusal::NodeUnknown),
            "a node of another wall",
        )?;
        denied(
            here.apply(linking(&world, "a member of another wall")?.joining(&theirs, &node)).await,
            node_cause(NodeRefusal::MemberUnknown),
            "a unit of another wall",
        )
    })
}

/// The seal names a node a request begins: its version, facts and current row are reached by the commit that began it. Not
/// run until `crates/engine/src/sealing.rs` reaches them (`Reach` takes only the nodes of an act's first round): the verifier
/// names the sealed `Nodes` leaf of the begun node as removed, since nothing recomputes it. The edit is in the hand-back of
/// lane links.
#[test]
fn audited_a_node_begun_by_a_request_is_sealed_and_verifies_clean() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = unit(&world, &writer, 1).await?;
        let (_node, _tx) = begun(&world, &writer, &a).await?;
        verified(&lane, &writer, "a wall with a node begun by a request").await
    })
}
