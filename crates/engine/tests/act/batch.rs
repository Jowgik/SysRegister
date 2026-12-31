//! Decisions from memory and batches (docs/design.md, sections 8 and 11): the writer decides from what it holds in memory, commits
//! several acts in one database transaction, commits nothing of a batch that fails, and a second writer is refused by the unique key
//! on (wall, sequence).

use std::sync::Arc;
use crate::common::{ActWorld, Lane, World, connect, count, found, grant_node, lane, not_granted, ok, rows, run};
use support::failure::Failure;
use action::operation::Operation;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::sealing::BlockColumn;
use engine::writer::Clock;

const ALL: [Operation; 5] = [Operation::Declare, Operation::Start, Operation::Join, Operation::Leave, Operation::BeginKey];

#[test]
fn atomic_acts_sent_together_are_all_applied_and_each_has_its_own_sequence() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let mut heard = Vec::new();
        for _ in 0_i32..40_i32 {
            let unit = wall.world.starting()?;
            heard.push(wall.writer.submit(wall.world.starts(&unit)?).await?);
        }
        for each in heard {
            match each.await.map_err(|_lost| Refusal::AnswerLost)? {
                Ok(Outcome::Applied(_done)) => {}
                other => return Err(Failure::unequal("an act of the batch", &"Applied", &other)),
            }
        }
        let transactions = count(&lane.walls, &wall.writer, store::transaction::Column::Table).await?;
        let blocks = count(&lane.walls, &wall.writer, BlockColumn::Table).await?;
        if transactions != 42 || blocks != 42 {
            return Err(Failure::unequal("the transactions and the blocks of 42 acts", &(42, 42), &(transactions, blocks)));
        }
        Ok(())
    })
}

/// A second engine over the lane's database, serving the same wall from a recorded transaction of it.
async fn second_engine(lane: &Lane, wall: &Founded) -> Result<(engine::walls::Walls, engine::writer::Writer), Failure> {
    let walls = connect(&lane.url, 8, Arc::clone(&lane.keys)).await?;
    let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, &wall.writer, store::transaction::Column::Table).await?;
    let header = headers.into_iter().find(|header| header.wall() == wall.world.wall).ok_or_else(|| Failure::missing("recorded transaction of the wall", &wall.world.wall))?;
    let writer = walls.open(&header, Clock::System).await?;
    Ok((walls, writer))
}

use crate::common::Founded;
use transaction::Header;

#[test]
fn deterministic_a_writer_started_again_decides_from_what_the_record_holds() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world.clone(), &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let helper = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&helper)?).await, "start the helper")?;
        let start_grant = grant_node(&lane.walls, &wall.writer, Operation::Start).await?;
        ok(wall.writer.apply(wall.world.command("grants", Vec::new())?.joining(&helper, &start_grant)).await, "grant")?;
        let acting = wall.world.as_agent(&wall.writer, helper.unit()).await?;
        let other = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&other)?).await, "start the stranger")?;
        let stranger = wall.world.as_agent(&wall.writer, other.unit()).await?;
        let _unheard = wall.writer.close().await?;
        let (_walls, writer) = second_engine(&lane, &wall).await?;
        let unit = acting.starting()?;
        ok(writer.apply(acting.starts(&unit)?).await, "the reloaded memory holds the grant")?;
        let attempt = stranger.starting()?;
        crate::common::denied(writer.apply(stranger.starts(&attempt)?).await, &not_granted(), "the reloaded memory holds no grant for a stranger")?;
        Ok(())
    })
}

#[test]
fn concurrent_two_writers_race_and_exactly_one_act_is_committed_and_the_loser_commits_nothing() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world.clone(), &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let (_walls, second) = second_engine(&lane, &wall).await?;
        let before = count(&lane.walls, &wall.writer, store::transaction::Column::Table).await?;
        let (one, two) = (wall.world.starting()?, wall.world.starting()?);
        let (first_sent, second_sent) = (wall.writer.submit(wall.world.starts(&one)?).await?, second.submit(wall.world.starts(&two)?).await?);
        let (first_heard, second_heard) = (first_sent.await.map_err(|_lost| Refusal::AnswerLost)?, second_sent.await.map_err(|_lost| Refusal::AnswerLost)?);
        let wins = [&first_heard, &second_heard].iter().filter(|got| matches!(got, Ok(Outcome::Applied(_)))).count();
        let refused_by_key = [&first_heard, &second_heard].iter().filter(|got| matches!(got, Err(Refusal::UniqueViolation(_)))).count();
        let after = count(&lane.walls, &wall.writer, store::transaction::Column::Table).await?;
        if wins != 1 || after != before + 1 {
            return Err(Failure::unequal("the one writer that wins and the one transaction it adds", &(1, before + 1), &(&first_heard, &second_heard, before, after, refused_by_key)));
        }
        // The writer that lost refreshes its seal tip in recovery: the acts it takes later are each applied and committed.
        let loser = if matches!(first_heard, Ok(Outcome::Applied(_))) { &second } else { &wall.writer };
        let mut heard = Vec::new();
        for _ in 0_i32..5_i32 {
            let unit = wall.world.starting()?;
            heard.push(loser.submit(wall.world.starts(&unit)?).await?);
        }
        let mut recovered = 0_usize;
        for each in heard {
            match each.await.map_err(|_lost| Refusal::AnswerLost)? {
                Ok(Outcome::Applied(_)) => recovered = recovered.checked_add(1).ok_or_else(|| Failure::overflow("a count of acts"))?,
                other => return Err(Failure::unequal("an act of the recovered writer", &"Applied", &other)),
            }
        }
        if recovered != 5 {
            return Err(Failure::unequal("the later acts the recovered writer applied", &5, &recovered));
        }
        let wanted = after.checked_add(5).ok_or_else(|| Failure::overflow("a count of acts"))?;
        let left = count(&lane.walls, &wall.writer, store::transaction::Column::Table).await?;
        if left != wanted {
            return Err(Failure::unequal("the transactions the recovered writer's acts left", &wanted, &left));
        }
        Ok(())
    })
}

#[test]
fn concurrent_a_revoke_and_an_act_racing_are_ordered_by_the_writer_and_later_acts_are_refused() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let helper = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&helper)?).await, "start the helper")?;
        let start_grant = grant_node(&lane.walls, &wall.writer, Operation::Start).await?;
        ok(wall.writer.apply(wall.world.command("grants", Vec::new())?.joining(&helper, &start_grant)).await, "grant")?;
        let acting = wall.world.as_agent(&wall.writer, helper.unit()).await?;
        let unit = acting.starting()?;
        let revoking = wall.writer.submit(wall.world.command("revokes", Vec::new())?.leaving(&helper, &start_grant)).await?;
        let acting_sent = wall.writer.submit(acting.starts(&unit)?).await?;
        let (revoked, acted) = (revoking.await.map_err(|_lost| Refusal::AnswerLost)?, acting_sent.await.map_err(|_lost| Refusal::AnswerLost)?);
        ok(revoked, "the revoke")?;
        match acted {
            Ok(Outcome::Applied(_)) => {}
            Ok(Outcome::Refused(refusal)) if refusal.cause() == not_granted() => {}
            other => return Err(Failure::unequal("the racing act, applied or refused for want of the grant", &not_granted(), &other)),
        }
        let later = acting.starting()?;
        crate::common::denied(wall.writer.apply(acting.starts(&later)?).await, &not_granted(), "an act after the revoke")?;
        Ok(())
    })
}
