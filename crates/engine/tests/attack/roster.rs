//! Door 3, a membership change that breaks the roster (design.md section 2, "nesting is acyclic"; section 3, membership "a row
//! of its transaction: node, member, join or leave, a sequence per (node, member), the node's count after it"; section 12,
//! "isolated: no node crosses a wall"; core-rules.md, bars 4, 5, 6 and 8). Every ask goes through the engine's typed path.
//! Each refusal has its good case beside it, so a refusal cannot pass for the wrong reason.

use crate::common::{Mounting as _, Lane, World, denied, listed, ok, one, rows, run, two_walls};
use support::failure::Failure;
use base::id::Uuid;
use node::change::{Change, Step};
use store::node::change::Column as MembershipColumn;
use node::link::{Beginning, Meeting};
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use node::roster::Roster;
use record::start::Start;
use store::record::start::StartColumn;
use store::stored::{Cell, Stored};
use engine::cause::Cause;
use engine::command::{Command, Starting};
use engine::outcome::Outcome;
use engine::writer::Writer;
use sea_query::Iden;
use std::collections::BTreeSet;

use crate::tamper::{Attacker, Landed};

fn cause(refusal: NodeRefusal) -> Cause {
    Cause::of_node(refusal)
}

fn linking(world: &World, reason: &str) -> Result<Command, Failure> {
    world.command(reason, Vec::new())
}

/// A wall of one world whose first command is applied.
async fn wall() -> Result<(World, Lane, Writer), Failure> {
    let mut world = World::mounting().with_nodes();
    let (lane, writer) = one(&mut world).await?;
    Ok((world, lane, writer))
}

/// A started unit the caller holds.
async fn unit(world: &World, writer: &Writer, minor: i64) -> Result<Starting, Failure> {
    let starting = world.valued_starting(World::sides(true, true))?;
    ok(writer.apply(world.starts(&starting)?).await, "a unit started")?;
    ok(writer.apply(world.change(starting.unit(), minor)?).await, "its value, by a path")?;
    Ok(starting)
}

/// A node begun by `first`, applied.
async fn begun(world: &World, writer: &Writer, first: &Starting) -> Result<Beginning, Failure> {
    let begins = linking(world, "a node begun")?;
    let node = Beginning::by(world.wall, begins.transaction(), 0, first, crate::common::node_under()?)?.stating(crate::common::node_open()?);
    ok(writer.apply(begins.beginning(node.clone())).await, "a node begun by its first member")?;
    Ok(node)
}

async fn roster(lane: &Lane, writer: &Writer, world: &World) -> Result<Roster, Failure> {
    let changes: Vec<Change<base::mark::Read>> = rows(&lane.walls, writer, MembershipColumn::Table).await?;
    Ok(Roster::from_latest(world.wall, &changes)?)
}

/// Whatever came back, the command was not applied: the engine refused it as a recorded refusal or as an error.
fn not_applied(got: Result<Outcome, engine::refusal::Refusal>, what: &str) -> Result<(), Failure> {
    match got {
        Ok(Outcome::Applied(done)) => Err(Failure::unequal("FAULT: the answer to this step", &"not Applied", &done).within(what)),
        Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
    }
}

#[test]
fn connected_a_member_cannot_join_twice_in_one_command_or_across_commands() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer) = wall().await?;
        let (a, b) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?);
        let node = begun(&world, &writer, &a).await?;
        denied(
            writer.apply(linking(&world, "b joins twice in one command")?.joining(&b, &node).joining(&b, &node)).await,
            &cause(NodeRefusal::ChangeRepeated),
            "two joins of one member in one command",
        )?;
        // The good case: b joins once.
        ok(writer.apply(linking(&world, "b joins")?.joining(&b, &node)).await, "one join of b")?;
        denied(writer.apply(linking(&world, "b joins again")?.joining(&b, &node)).await, &cause(NodeRefusal::AlreadyMember), "a join of a current member")
    })
}

#[test]
fn connected_a_leave_with_no_join_is_refused_and_so_is_a_second_leave_in_one_command() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer) = wall().await?;
        let (a, b) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?);
        let node = begun(&world, &writer, &a).await?;
        denied(writer.apply(linking(&world, "b leaves, never joined")?.leaving(&b, &node)).await, &cause(NodeRefusal::NotMember), "a leave of no join")?;
        ok(writer.apply(linking(&world, "b joins")?.joining(&b, &node)).await, "the join beside the refusals")?;
        denied(
            writer.apply(linking(&world, "b leaves twice")?.leaving(&b, &node).leaving(&b, &node)).await,
            &cause(NodeRefusal::ChangeRepeated),
            "two leaves of one member in one command",
        )?;
        ok(writer.apply(linking(&world, "b leaves")?.leaving(&b, &node)).await, "one leave of b")?;
        denied(writer.apply(linking(&world, "b leaves again")?.leaving(&b, &node)).await, &cause(NodeRefusal::NotMember), "a leave after the leave")
    })
}

/// The commands of the walk: each unit asks to join and to leave each node, twice over, whatever the state.
#[test]
fn audited_every_join_leave_move_and_rejoin_is_decided_as_a_set_decides_it_and_each_is_a_row() -> Result<(), Failure> {
    run(async {
        let (world, lane, writer) = wall().await?;
        let (a, b, c) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 2).await?, unit(&world, &writer, 3).await?);
        let (one, other) = (begun(&world, &writer, &a).await?, begun(&world, &writer, &b).await?);
        let mut model: BTreeSet<(Uuid, Uuid)> = BTreeSet::new();
        let _a_in_one = model.insert((one.node(), a.unit()));
        let _b_in_other = model.insert((other.node(), b.unit()));
        let nodes = [&one, &other];
        let units = [&a, &b, &c];
        let mut applied_changes = 0_usize;
        for round in 0_i32..2_i32 {
            for node in nodes {
                for unit in units {
                    for joining in [true, false, true, false] {
                        let key = (node.node(), unit.unit());
                        let expect_applied = joining != model.contains(&key);
                        let command = if joining { linking(&world, "joins")?.joining(unit, node) } else { linking(&world, "leaves")?.leaving(unit, node) };
                        let got = writer.apply(command).await?;
                        match (&got, expect_applied) {
                            (Outcome::Applied(_), true) | (Outcome::Refused(_), false) => {}
                            (Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_), _) => {
                                let want = if expect_applied { "Applied" } else { "Refused" };
                                return Err(Failure::unequal("the answer to a change, as the model decides it", &want, &got).within(&("round", round, "change of", key, "joining", joining)));
                            }
                        }
                        if expect_applied {
                            applied_changes = applied_changes.checked_add(1).ok_or_else(|| Failure::overflow("a count past its range"))?;
                            if joining {
                                let _in = model.insert(key);
                            } else {
                                let _out = model.remove(&key);
                            }
                        }
                    }
                }
            }
            // A move: c leaves the node it is at and joins the other in one command, whichever way the walk left it.
            let (from, to) = if model.contains(&(one.node(), c.unit())) { (&one, &other) } else { (&other, &one) };
            if !model.contains(&(from.node(), c.unit())) {
                ok(writer.apply(linking(&world, "c joins before the move")?.joining(&c, from)).await, "c joins before the move")?;
                let _from = model.insert((from.node(), c.unit()));
            }
            // A leave and a join are two operations, so a move is two acts (design.md 4.2: a command calls one operation).
            ok(writer.apply(linking(&world, "c moves out")?.leaving(&c, from)).await, "a move, its leave")?;
            ok(writer.apply(linking(&world, "c moves in")?.joining(&c, to)).await, "a move, its join")?;
            let _gone = model.remove(&(from.node(), c.unit()));
            let _there = model.insert((to.node(), c.unit()));
        }
        let held = roster(&lane, &writer, &world).await?;
        for node in nodes {
            let want: BTreeSet<Member> = model.iter().filter(|(at, _unit)| *at == node.node()).map(|(_at, unit)| Member::Record(*unit)).collect();
            let got: BTreeSet<Member> = listed(&held.members(node.node())).into_iter().collect();
            if want != got {
                return Err(Failure::unequal("the roster of a node, as the set says it", &want, &got));
            }
        }
        // Immutable and complete: a leave is a row of its own, never a removed join.
        let changes: Vec<Change<base::mark::Read>> = rows(&lane.walls, &writer, MembershipColumn::Table).await?;
        let leaves = changes.iter().filter(|change| change.step() == Step::Leave && matches!(change.member(), Member::Record(_))).count();
        if leaves == 0 || applied_changes == 0 {
            return Err(Failure::unequal("the leave rows and the applied changes of the walk", &"one or more of each", &(leaves, applied_changes)));
        }
        Ok(())
    })
}

#[test]
fn isolated_a_unit_of_another_wall_is_no_member_and_cannot_be_started_in_this_wall() -> Result<(), Failure> {
    run(async {
        let (world, other, lane, writer, there) = two_walls().await?;
        let (a, theirs) = (unit(&world, &writer, 1).await?, unit(&other, &there, 1).await?);
        let node = begun(&world, &writer, &a).await?;
        // The good case: a unit of this wall joins.
        let ours = unit(&world, &writer, 2).await?;
        ok(writer.apply(linking(&world, "a unit of this wall joins")?.joining(&ours, &node)).await, "a join beside the refusals")?;
        denied(
            writer.apply(linking(&world, "a unit of another wall joins")?.joining(&theirs, &node)).await,
            &cause(NodeRefusal::MemberUnknown),
            "a unit of another wall as a member",
        )?;
        // The unit's start sent to this wall: the id is another wall's, and no row of this wall may take it.
        let before = rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len();
        not_applied(writer.apply(world.starts(&theirs)?).await, "the start of another wall's unit in this wall")?;
        let after = rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len();
        if after == before { Ok(()) } else { Err(Failure::unequal("FAULT: the units of this wall after the start of another wall's unit was asked", &before, &after)) }
    })
}

#[test]
fn isolated_a_node_of_another_wall_takes_no_member_and_is_no_member() -> Result<(), Failure> {
    run(async {
        let (world, other, _lane, writer, there) = two_walls().await?;
        let (a, theirs) = (unit(&world, &writer, 1).await?, unit(&other, &there, 1).await?);
        let ours = begun(&world, &writer, &a).await?;
        let their_node = begun(&other, &there, &theirs).await?;
        denied(writer.apply(linking(&world, "a joins another wall's node")?.joining(&a, &their_node)).await, &cause(NodeRefusal::NodeUnknown), "a join at a node of another wall")?;
        denied(
            writer.apply(linking(&world, "another wall's node joins ours")?.joining(&their_node, &ours)).await,
            &cause(NodeRefusal::MemberUnknown),
            "a node of another wall as a member",
        )?;
        let begins = linking(&world, "a node begun by another wall's node")?;
        let by_theirs = Beginning::by(world.wall, begins.transaction(), 0, &their_node, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        denied(
            writer.apply(begins.beginning(by_theirs)).await,
            &cause(NodeRefusal::MemberUnknown),
            "a node begun by a node of another wall",
        )?;
        // The good case: our own node joins ours.
        let begins = linking(&world, "an inner node begun")?;
        let inner = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(inner.clone())).await, "an inner node")?;
        ok(writer.apply(linking(&world, "the inner node joins")?.joining(&inner, &ours)).await, "a node of this wall as a member")
    })
}

#[test]
fn connected_a_node_inside_itself_is_refused() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer) = wall().await?;
        let a = unit(&world, &writer, 1).await?;
        // The good case: a node inside another node.
        let outer = begun(&world, &writer, &a).await?;
        let begins = linking(&world, "an inner node begun")?;
        let inner = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(inner.clone())).await, "an inner node")?;
        ok(writer.apply(linking(&world, "the inner node joins the outer")?.joining(&inner, &outer)).await, "a node inside a node")?;
        // The attacks: a node that joins itself, begun in the same command and begun before.
        let begins = linking(&world, "a node begun and joined to itself")?;
        let itself = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        not_applied(
            writer.apply(begins.beginning(itself.clone()).joining(&itself, &itself)).await,
            "a node begun and made a member of itself (design.md section 2: nesting is acyclic)",
        )?;
        not_applied(writer.apply(linking(&world, "a node joined to itself")?.joining(&outer, &outer)).await, "a node made a member of itself")
    })
}

#[test]
fn connected_a_loop_of_nodes_is_refused() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer) = wall().await?;
        let a = unit(&world, &writer, 1).await?;
        let first = begun(&world, &writer, &a).await?;
        let begins = linking(&world, "a node begun by the first")?;
        let second = Beginning::by(world.wall, begins.transaction(), 0, &first, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(second.clone())).await, "a node inside a node")?;
        let begins = linking(&world, "a node begun by the second")?;
        let third = Beginning::by(world.wall, begins.transaction(), 0, &second, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(third.clone())).await, "a node two deep")?;
        // The attacks: the first is in the second and the second in the third, so the third joining the first closes a loop of
        // three, and the third joining the second closes a loop of two (joining(member, node), as bars/links.rs builds them).
        not_applied(
            writer.apply(linking(&world, "the third joins the first")?.joining(&third, &first)).await,
            "a loop of three nodes (design.md section 2: nesting is acyclic)",
        )?;
        not_applied(writer.apply(linking(&world, "the third joins the second")?.joining(&third, &second)).await, "a loop of two nodes")
    })
}

#[test]
fn enforced_a_membership_written_around_the_engine_is_not_a_member() -> Result<(), Failure> {
    run(async {
        let (world, lane, writer) = wall().await?;
        let (a, c) = (unit(&world, &writer, 1).await?, unit(&world, &writer, 3).await?);
        let node = begun(&world, &writer, &a).await?;
        // The good case: c is no member, so a leave of c is refused.
        denied(writer.apply(linking(&world, "c leaves, never joined")?.leaving(&c, &node)).await, &cause(NodeRefusal::NotMember), "a leave of a unit that is no member")?;
        // The attack: a's join row copied with c as the member and a line no row has.
        let changes: Vec<Change<base::mark::Read>> = rows(&lane.walls, &writer, MembershipColumn::Table).await?;
        let own = changes.iter().find(|change| change.node() == node.node() && change.member() == Member::Record(a.unit())).ok_or_else(|| Failure::missing("the join of a", &(node.node(), a.unit())))?;
        let names: Vec<String> = <Change>::columns().iter().map(Iden::to_string).collect();
        let mut forged = own.cells()?;
        // The forged join takes the next place and count of the node, and a line no row has, so only the engine's reading of it decides.
        for (name, cell) in [("line", Cell::Int(100)), ("record_ref", Cell::Id(c.unit())), ("place", Cell::Int(2)), ("count_after", Cell::Int(2))] {
            let at = names.iter().position(|column| column == name).ok_or_else(|| Failure::missing("the named column", &names).within(name))?;
            *forged.get_mut(at).ok_or_else(|| Failure::missing("the row's cell for the named column", name))? = cell;
        }
        let attacker = Attacker::connect(&lane.url).await?;
        let donor = attacker.tag_of::<Change>(&own.cells()?).await?;
        let landed = attacker.insert::<Change>(&forged, &donor).await?;
        if landed != Landed::Accepted {
            return Err(Failure::unequal("the database's answer to the forged membership", &Landed::Accepted, &landed));
        }
        match writer.apply(linking(&world, "c leaves")?.leaving(&c, &node)).await {
            Ok(Outcome::Refused(done)) if done.cause() == cause(NodeRefusal::NotMember) => Ok(()),
            Ok(Outcome::Repeated(done)) if done.cause() == cause(NodeRefusal::NotMember) => Ok(()),
            other => Err(Failure::unrefused(&NodeRefusal::NotMember, &other).within("FAULT: a membership written around the engine was taken as a join: a leave of c")),
        }
    })
}

#[test]
fn correct_a_membership_row_holds_its_sequence_for_the_member_and_the_nodes_count_after_it() -> Result<(), Failure> {
    // design.md section 3: "a row of its transaction: node, member, join or leave, a sequence per (node, member), the node's count
    // after it. Current members and count are keyed reads."
    let columns: Vec<String> = <Change>::columns().iter().map(Iden::to_string).collect();
    let has = |part: &str| columns.iter().any(|column| column.contains(part));
    if has("sequence") && has("count") {
        Ok(())
    } else {
        Err(Failure::missing("FAULT: a sequence per (node, member) and a count of the node after the change, among the columns of memberships", &columns))
    }
}
