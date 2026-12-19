//! Adversarial (2026-11-14), the node atom (design.md section 2 "nesting is acyclic", section 3 membership, 4.5 grants,
//! section 11; brief.md section 2). Each attack names the promise it targets; each refusal has its good case beside it.

use crate::common::{Lane, World, denied, listed, ok, one, rows, run, shown, two_walls};
use crate::tamper::Attacker;
use action::operation::Operation;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::Starting;
use engine::grant::Row as GrantRow;
use engine::outcome::Outcome;
use engine::writer::Writer;
use node::Header as NodeHeader;
use node::change::{Change, Step};
use node::link::Beginning;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use node::roster::{Counted, Roster};
use std::collections::{BTreeMap, BTreeSet};
use store::grant::Column as GrantColumn;
use store::node::Column as NodeColumn;
use store::node::change::Column as MembershipColumn;

fn cause(refusal: NodeRefusal) -> Cause {
    Cause::of_node(refusal)
}

async fn unit(world: &World, writer: &Writer) -> Result<Starting, String> {
    let starting = world.starting()?;
    ok(writer.apply(world.starts(&starting)?).await, "a unit started")?;
    Ok(starting)
}

/// The world acting as `agent`, under a key of its own the first agent begins.
async fn as_agent(world: &World, writer: &Writer, agent: Uuid) -> Result<World, String> {
    let mut acting = world.clone();
    acting.key = id::issue();
    acting.secret = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
    acting.agent = agent;
    ok(writer.apply(world.command("begins the acting agent's key", Vec::new())?.beginning_key(acting.origin_key()?.public())).await, "the acting agent's key")?;
    Ok(acting)
}

fn not_applied(got: Result<Outcome, engine::refusal::Refusal>, what: &str) -> Result<(), String> {
    match got {
        Ok(Outcome::Applied(done)) => Err(format!("FAULT: {what} was applied: {done:?}")),
        Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
    }
}

fn recorded_refusal(got: Result<Outcome, engine::refusal::Refusal>, what: &str) -> Result<(), String> {
    match got {
        Ok(Outcome::Refused(_) | Outcome::Repeated(_)) => Ok(()),
        other => Err(format!("FAULT: {what}: want a recorded refusal, got {other:?}")),
    }
}

#[test]
fn enforced_a_node_begun_under_a_grant_nodes_id_gives_no_grant_with_the_stores_keys_dropped() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let helper = unit(&world, &writer).await?;
        let join_grant = grant_node(&lane, &writer, Operation::Join).await?;
        let start_grant = grant_node(&lane, &writer, Operation::Start).await?;
        ok(writer.apply(world.command("grants join", Vec::new())?.joining(&helper, &join_grant)).await, "the helper is granted join")?;
        let acting = as_agent(&world, &writer, helper.unit()).await?;
        denied(writer.apply(acting.starts(&acting.valued_starting(World::sides(true, true))?)?).await, cause(NodeRefusal::NotGranted), "a start holding only join")?;
        denied(
            writer.apply(acting.command("joins the start grant", Vec::new())?.joining(&helper, &start_grant)).await,
            cause(NodeRefusal::GrantGivenNotHeld),
            "a join to the start grant node holding only join",
        )?;
        if Attacker::connect(&lane.url).await?.drop_every_constraint().await? == 0 {
            return Err(String::from("the schema holds no constraint to drop"));
        }
        // The start grant node's id is derived from the founding act's transaction and its place among the grants it begins.
        let founding = world.founding()?.transaction();
        let mut derived = Vec::new();
        for position in 0..engine::grant::operations().count() {
            derived.push(Beginning::by(world.wall, founding, position, &helper, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?));
        }
        let forged = derived.into_iter().find(|node| node.id() == start_grant.id()).ok_or_else(|| String::from("no position of the founding act gives the start grant node's id"))?;
        let got = writer.apply(acting.command("begins the start grant node again", Vec::new())?.beginning(forged)).await;
        let after = writer.apply(acting.starts(&acting.valued_starting(World::sides(true, true))?)?).await;
        if let Ok(Outcome::Applied(done)) = &after {
            return Err(format!("FAULT: holding only join, the helper began a node under the start grant node's id ({got:?}) and then started a unit: {done:?}"));
        }
        if let Ok(Outcome::Applied(done)) = &got {
            return Err(format!("FAULT: a node begun under the start grant node's id was applied: {done:?}"));
        }
        denied(after, cause(NodeRefusal::NotGranted), "a start after the attempt")
    })
}

#[test]
fn audited_a_node_begun_under_the_id_of_a_node_the_wall_holds_is_a_recorded_refusal() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let (a, b) = (unit(&world, &writer).await?, unit(&world, &writer).await?);
        let begins = world.command("a node begun", Vec::new())?;
        let held = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(held.clone())).await, "the good case: a node begun under an issued id")?;
        let again = Beginning::by(held.wall(), held.tx(), held.position(), &b, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        recorded_refusal(writer.apply(world.command("begins a node under a held id", Vec::new())?.beginning(again)).await, "a node begun under a structural node's id")?;
        Ok(())
    })
}

#[test]
fn isolated_a_node_begun_under_an_id_the_caller_chose_is_not_applied() -> Result<(), String> {
    run(async {
        let (world, other, _lane, writer, there) = two_walls().await?;
        let (a, _b, theirs) = (unit(&world, &writer).await?, unit(&world, &writer).await?, unit(&other, &there).await?);
        let theirs_begins = other.command("their node", Vec::new())?;
        let their_node = Beginning::by(other.wall, theirs_begins.transaction(), 0, &theirs, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        ok(there.apply(theirs_begins.beginning(their_node.clone())).await, "a node of the other wall")?;
        let ours = world.command("our node", Vec::new())?;
        let our_node = Beginning::by(world.wall, ours.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        ok(writer.apply(ours.beginning(our_node)).await, "the good case: a node under the id the engine issues")?;
        let theirs_again = Beginning::by(their_node.wall(), their_node.tx(), their_node.position(), &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        not_applied(writer.apply(world.command("a node under a chosen id", Vec::new())?.beginning(theirs_again)).await, "a node begun under another wall's node id")?;
        Ok(())
    })
}

#[test]
fn connected_a_loop_closed_inside_one_command_through_the_nodes_it_begins_is_refused() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let a = unit(&world, &writer).await?;
        let (begins_outer, begins_inner) = (world.command("outer", Vec::new())?, world.command("inner", Vec::new())?);
        let (outer, inner) = (Beginning::by(world.wall, begins_outer.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?), Beginning::by(world.wall, begins_inner.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?));
        ok(writer.apply(begins_outer.beginning(outer.clone())).await, "outer begun")?;
        ok(writer.apply(begins_inner.beginning(inner.clone())).await, "inner begun")?;
        ok(writer.apply(world.command("inner joins outer", Vec::new())?.joining(&inner, &outer)).await, "inner inside outer")?;
        let closes = world.command("closes a loop of three", Vec::new())?;
        let fresh = Beginning::by(world.wall, closes.transaction(), 0, &outer, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        denied(
            writer.apply(closes.beginning(fresh.clone()).joining(&fresh, &inner)).await,
            cause(NodeRefusal::NodeLoop),
            "a loop of three closed through a node begun",
        )?;
        let both = world.command("two nodes inside each other", Vec::new())?;
        let first = Beginning::by(world.wall, both.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        let second = Beginning::by(world.wall, both.transaction(), 1, &first, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        denied(
            writer.apply(both.beginning(first.clone()).beginning(second.clone()).joining(&second, &first)).await,
            cause(NodeRefusal::NodeLoop),
            "a loop of two nodes both begun in one command",
        )?;
        let around = world.command("a node around outer", Vec::new())?;
        let around_node = Beginning::by(world.wall, around.transaction(), 0, &outer, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        ok(writer.apply(around.beginning(around_node)).await, "the good case: a node begun around outer")
    })
}

#[test]
fn correct_a_member_named_twice_through_a_node_begun_is_refused_and_every_count_after_is_the_members_it_leaves() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (a, b, c) = (unit(&world, &writer).await?, unit(&world, &writer).await?, unit(&world, &writer).await?);
        let begins = world.command("a named by the node and a join", Vec::new())?;
        let twice = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        denied(
            writer.apply(begins.beginning(twice.clone()).joining(&a, &twice)).await,
            cause(NodeRefusal::ChangeRepeated),
            "a member named by a node begun and by a join",
        )?;
        let named_twice = world.command("a named twice", Vec::new())?;
        let with_a_twice = Beginning::by(world.wall, named_twice.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(&a);
        denied(writer.apply(named_twice.beginning(with_a_twice)).await, cause(NodeRefusal::ChangeRepeated), "a member named twice by a node begun")?;
        let begins = world.command("begun with b", Vec::new())?;
        let node = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(&b);
        ok(writer.apply(begins.beginning(node.clone())).await, "a node begun by a with b")?;
        ok(writer.apply(world.command("c joins", Vec::new())?.joining(&c, &node)).await, "c joins")?;
        ok(writer.apply(world.command("b leaves", Vec::new())?.leaving(&b, &node)).await, "b leaves")?;
        ok(writer.apply(world.command("b joins again", Vec::new())?.joining(&b, &node)).await, "b joins again")?;
        let changes: Vec<Change<base::mark::Read>> = rows(&lane.walls, &writer, MembershipColumn::Table).await?;
        let mut mine: Vec<&Change<base::mark::Read>> = changes.iter().filter(|change| change.node() == node.id()).collect();
        mine.sort_by_key(|change| change.place());
        let mut members: BTreeSet<Member> = BTreeSet::new();
        let mut sequences: BTreeMap<Member, i64> = BTreeMap::new();
        for (at, change) in mine.iter().enumerate() {
            let place = i64::try_from(at).map_err(shown)?.checked_add(1).ok_or_else(|| String::from("a place past the range"))?;
            let moved = match change.step() {
                Step::Join => members.insert(change.member()),
                Step::Leave => members.remove(&change.member()),
            };
            let count = i64::try_from(members.len()).map_err(shown)?;
            let next = match sequences.get(&change.member()) {
                Some(last) => last.checked_add(1).ok_or_else(|| String::from("a sequence past the range"))?,
                None => 1,
            };
            if !moved || change.place() != place || change.count_after() != count || change.sequence() != next {
                return Err(format!("FAULT: row {change:?}: want place {place}, count after {count}, sequence {next}, a step that follows"));
            }
            let _prior = sequences.insert(change.member(), next);
        }
        let roster = Roster::from_latest(world.wall, &changes).map_err(shown)?;
        let want: Vec<Member> = members.into_iter().collect();
        let count = i64::try_from(want.len()).map_err(shown)?;
        if mine.len() != 5 || listed(roster.members(node.id())) != want || !matches!(roster.tally(node.id()), Counted::Last(tally) if tally.count() == count) {
            return Err(format!("FAULT: {} rows, roster {:?} count {:?}, want 5 rows, {want:?} count {count}", mine.len(), listed(roster.members(node.id())), roster.tally(node.id())));
        }
        Ok(())
    })
}

/// The grant node of `operation` the founding act began.
pub(crate) async fn grant_node(lane: &Lane, writer: &Writer, operation: Operation) -> Result<NodeHeader<base::mark::Read>, String> {
    let grants: Vec<GrantRow<base::mark::Read>> = rows(&lane.walls, writer, GrantColumn::Table).await?;
    let granted = grants.into_iter().find(|row| row.operation() == operation).ok_or_else(|| format!("no grant node for {operation:?}"))?;
    let nodes: Vec<NodeHeader<base::mark::Read>> = rows(&lane.walls, writer, NodeColumn::Table).await?;
    nodes.into_iter().find(|node| node.id() == granted.node()).ok_or_else(|| String::from("the grant node has no node row"))
}
