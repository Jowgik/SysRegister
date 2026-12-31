//! Door 6, concurrency (design.md section 11, "second writer: refused by a unique key on (wall, sequence)"; section 12 and
//! core-rules.md, bars 8 and 9: one writer per wall, "each ask gets one outcome or the other, never both", "no deadlock
//! (40P01), lock timeout or serialization failure"). The bars race callers on one writer; here a second engine over the same
//! database opens the same wall, which one process cannot refuse, and the callers race for one membership, one unit's start
//! and one trigger's retry. Every race is repeated, behind a barrier.

use crate::common::{Lane, World, listed, ok, one, recorded, rows, run, unsigned};
use support::failure::Failure;
use base::id::Uuid;
use node::change::Change;
use store::node::change::Column as MembershipColumn;
use node::link::Beginning;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use node::roster::Roster;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use store::record::start::StartColumn;
use record::state::VersionRow;
use store::record::state::VersionColumn;
use engine::cause::Cause;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::sealing::{BlockColumn, BlockRow};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use seal::publish::Publication;
use std::sync::Arc;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;


async fn raced(writers: Vec<(Writer, Command)>) -> Result<Vec<Result<Outcome, Refusal>>, Failure> {
    let gate = Arc::new(Barrier::new(writers.len()));
    let handles: Vec<JoinHandle<Result<Outcome, Refusal>>> = writers
        .into_iter()
        .map(|(writer, command)| {
            let gate = Arc::clone(&gate);
            tokio::spawn(async move {
                let _turn = gate.wait().await;
                writer.apply(command).await
            })
        })
        .collect();
    let mut answers = Vec::new();
    for handle in handles {
        answers.push(handle.await?);
    }
    Ok(answers)
}

/// A second engine over the database of `lane`, holding the wall keys of the first engine's key service.
async fn second_engine(lane: &Lane) -> Result<Walls, Failure> {
    let keys: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
    Ok(Walls::connect(&lane.url, 8, keys, unsigned()).await?)
}

async fn roster_of(lane: &Lane, writer: &Writer, world: &World) -> Result<Roster, Failure> {
    let changes: Vec<Change<base::mark::Read>> = rows(&lane.walls, writer, MembershipColumn::Table).await?;
    Ok(Roster::from_latest(world.wall, &changes)?)
}

#[test]
fn concurrent_a_second_engine_writing_the_same_wall_forks_nothing_and_loses_no_answer() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, first) = one(&mut world).await?;
        let header = recorded(&lane.walls, &first).await?;
        let other_engine = second_engine(&lane).await?;
        // One process cannot be told of the other: the second engine opens the same wall without refusal.
        let second = other_engine.open(&header, Clock::System).await?;
        let units_before = rows::<Start<base::mark::Read>>(&lane.walls, &first, StartColumn::Table).await?.len();
        let mut applied_by_one = 0_usize;
        let mut applied_by_two = 0_usize;
        let mut conflicts = 0_usize;
        for _round in 0_i32..20_i32 {
            let (mine, theirs) = (fresh_start(&world)?, fresh_start(&world)?);
            let answers = raced(vec![(first.clone(), mine), (second.clone(), theirs)]).await?;
            for (place, answer) in answers.into_iter().enumerate() {
                match answer {
                    Ok(Outcome::Applied(_)) => {
                        if place == 0 {
                            applied_by_one = applied_by_one.checked_add(1).ok_or_else(|| Failure::overflow("a count past its range"))?;
                        } else {
                            applied_by_two = applied_by_two.checked_add(1).ok_or_else(|| Failure::overflow("a count past its range"))?;
                        }
                    }
                    Err(Refusal::UniqueViolation(_)) => conflicts = conflicts.checked_add(1).ok_or_else(|| Failure::overflow("a count past its range"))?,
                    other => return Err(Failure::unequal("the answer to a caller of the writer at this place", &"Applied, or the key's refusal (UniqueViolation)", &other).within(&place)),
                }
            }
        }
        // Every answer Applied is a unit stored, once; every conflict left nothing; the blocks are numbered with no gap.
        let units = rows::<Start<base::mark::Read>>(&lane.walls, &first, StartColumn::Table).await?.len().checked_sub(units_before).ok_or_else(|| Failure::overflow("fewer units stored than before"))?;
        let applied = applied_by_one.checked_add(applied_by_two).ok_or_else(|| Failure::overflow("a count past its range"))?;
        if units != applied {
            let failure = Failure::unequal("FAULT: the units stored, one for each command answered Applied", &applied, &units);
            return Err(failure.within(&("applied by the first writer, by the second, conflicts", applied_by_one, applied_by_two, conflicts)));
        }
        let mut numbers: Vec<i64> = rows::<BlockRow<base::mark::Read>>(&lane.walls, &first, BlockColumn::Table).await?.iter().map(BlockRow::sequence).collect();
        numbers.sort_unstable();
        let want: Vec<i64> = (1..=i64::try_from(numbers.len())?).collect();
        if numbers != want {
            return Err(Failure::unequal("FAULT: the numbers of the wall's blocks, with no gap or fork", &want, &numbers));
        }
        let report = lane.walls.verify(&first, &Publication::Nothing).await?;
        if !report.findings().is_empty() {
            return Err(Failure::standing("FAULT: the findings of a wall written by two engines", report.findings()));
        }
        // The second writer is refused by the key and nothing else: it is the first that the key lets write.
        if conflicts == 0 { Err(Failure::unequal("the times the second engine met the key, so the race did happen", &"one or more", &conflicts)) } else { Ok(()) }
    })
}

#[test]
fn concurrent_two_commands_racing_to_join_one_unit_to_one_node_one_applies_and_one_is_refused() -> Result<(), Failure> {
    run(async {
        for round in 0_i32..20_i32 {
            let mut world = World::mounting().with_nodes();
            let (lane, writer) = one(&mut world).await?;
            let (a, b) = (world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, true))?);
            ok(writer.apply(world.command("two units", Vec::new())?.starting(a.clone()).starting(b.clone())).await, "two units")?;
            let begins = world.command("begun", Vec::new())?;
            let node = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?)?.stating(crate::common::node_open()?);
            ok(writer.apply(begins.beginning(node.clone())).await, "a node begun")?;
            let first: Command = world.command("first joins", Vec::new())?.joining(&b, &node);
            let second: Command = world.command("second joins", Vec::new())?.joining(&b, &node);
            let answers = raced(vec![(writer.clone(), first), (writer.clone(), second)]).await?;
            let applied = answers.iter().filter(|answer| matches!(answer, Ok(Outcome::Applied(_)))).count();
            let refused = answers.iter().filter(|answer| matches!(answer, Ok(Outcome::Refused(done)) if done.cause() == Cause::of_node(NodeRefusal::AlreadyMember))).count();
            if applied != 1 || refused != 1 {
                return Err(Failure::unequal("two joins of one member", &"one applied and one AlreadyMember", &answers).within(&round));
            }
            let members = listed(&roster_of(&lane, &writer, &world).await?.members(node::link::Meeting::node(&node)));
            if members.iter().filter(|member| **member == Member::Record(b.unit())).count() != 1 {
                return Err(Failure::unequal("the members of the node, b once among them", &b.unit(), &members).within(&round));
            }
        }
        Ok(())
    })
}

#[test]
fn concurrent_two_engines_racing_for_one_membership_never_make_two_joins_of_it() -> Result<(), Failure> {
    run(async {
        for round in 0_i32..20_i32 {
            let mut world = World::mounting().with_nodes();
            let (lane, first) = one(&mut world).await?;
            let (a, b) = (world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, true))?);
            ok(first.apply(world.command("two units", Vec::new())?.starting(a.clone()).starting(b.clone())).await, "two units")?;
            let begins = world.command("begun", Vec::new())?;
            let node = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?)?.stating(crate::common::node_open()?);
            ok(first.apply(begins.beginning(node.clone())).await, "a node begun")?;
            let header = recorded(&lane.walls, &first).await?;
            let other_engine = second_engine(&lane).await?;
            let second = other_engine.open(&header, Clock::System).await?;
            let (mine, theirs): (Command, Command) = (world.command("one engine joins", Vec::new())?.joining(&b, &node), world.command("the other joins", Vec::new())?.joining(&b, &node));
            let answers = raced(vec![(first.clone(), mine), (second.clone(), theirs)]).await?;
            for answer in &answers {
                match answer {
                    Ok(Outcome::Applied(_) | Outcome::Refused(_)) | Err(Refusal::UniqueViolation(_)) => {}
                    other => return Err(Failure::unequal("the answer to a join", &"Applied, Refused, or the key's refusal (UniqueViolation)", other).within(&round)),
                }
            }
            // The roster the rows fold to is one the roster accepts: b is in once, or not at all, never twice.
            let held = roster_of(&lane, &first, &world).await?;
            let times = listed(&held.members(node::link::Meeting::node(&node))).iter().filter(|member| **member == Member::Record(b.unit())).count();
            if times > 1 {
                return Err(Failure::unequal("FAULT: the joins of one membership made by two engines racing", &"one at most", &times).within(&round));
            }
        }
        Ok(())
    })
}

#[test]
fn concurrent_sixteen_callers_starting_one_unit_start_it_once() -> Result<(), Failure> {
    run(async {
        for round in 0_i32..10_i32 {
            let mut world = World::mounting().with_nodes();
            let (lane, writer) = one(&mut world).await?;
            let starting = world.valued_starting(World::sides(true, true))?;
            let mut callers: Vec<(Writer, Command)> = Vec::new();
            for _caller in 0_i32..16_i32 {
                callers.push((writer.clone(), world.starts(&starting)?));
            }
            let answers = raced(callers).await?;
            let applied = answers.iter().filter(|answer| matches!(answer, Ok(Outcome::Applied(_)))).count();
            let refused = answers
                .iter()
                .filter(|answer| match answer {
                    Ok(Outcome::Refused(done)) => done.cause() == Cause::Record(RecordRefusal::UnitAlreadyStarted),
                    Ok(Outcome::Repeated(done)) => done.cause() == Cause::Record(RecordRefusal::UnitAlreadyStarted),
                    Ok(Outcome::Applied(_) | Outcome::Unproven(_)) | Err(_) => false,
                })
                .count();
            if applied != 1 || refused != 15 {
                return Err(Failure::unequal("one unit started by sixteen callers: the applied, and the UnitAlreadyStarted", &(1, 15), &(applied, refused)).within(&round));
            }
            let versions: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, &writer, VersionColumn::Table).await?;
            let own = versions.iter().filter(|version| version.unit() == starting.unit()).count();
            if own != 1 {
                return Err(Failure::unequal("the versions of the unit after one start", &1, &own).within(&round));
            }
        }
        Ok(())
    })
}

#[test]
fn concurrent_sixteen_retries_of_one_trigger_make_one_transaction_and_one_answer() -> Result<(), Failure> {
    run(async {
        for round in 0_i32..10_i32 {
            let mut world = World::mounting().with_nodes();
            let (lane, writer) = one(&mut world).await?;
            let command: Command = fresh_start(&world)?;
            let before: Vec<Uuid> = rows::<transaction::Header<Cause, base::mark::Read>>(&lane.walls, &writer, store::transaction::Column::Table).await?.iter().map(transaction::Header::<Cause, _>::id).collect();
            let callers: Vec<(Writer, Command)> = (0_i32..16_i32).map(|_caller| (writer.clone(), command.clone())).collect();
            let answers = raced(callers).await?;
            let mut outcomes = Vec::new();
            for answer in answers {
                outcomes.push(answer?);
            }
            let same = outcomes.windows(2).all(|pair| pair.first() == pair.get(1));
            let after = rows::<transaction::Header<Cause, base::mark::Read>>(&lane.walls, &writer, store::transaction::Column::Table).await?.len();
            if !same || after != before.len().checked_add(1).ok_or_else(|| Failure::overflow("a count past its range"))? {
                return Err(Failure::unequal("sixteen retries of one trigger: the answers all equal, and one transaction more than before", &(true, before.len()), &(same, after)).within(&round));
            }
        }
        Ok(())
    })
}

/// A command that starts a unit of its own.
fn fresh_start(world: &World) -> Result<Command, Failure> {
    let starting = world.valued_starting(World::sides(true, true))?;
    world.starts(&starting)
}
