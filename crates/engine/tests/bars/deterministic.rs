//! Deterministic (bar 2): the same commands in the same order on a second database give the same rows and the same leaves,
//! each outcome the same; replayed in reverse order they differ, or the test could not see order. The second database is
//! given the times of the first, in order, by a replayed clock, since a time is part of every leaf and the system sets it.

use crate::common::{Failure, Mounting as _, Image, Lane, World, founded, image, recorded, run};
use engine::command::{Changing, Command};
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use transaction::Header;


/// Commands whose outcome depends on order: a change needs its start, an overdraw refuses, a restart refuses. The first is the
/// wall's first command (the declaration of the attribute and the measure every start names), which no order but the first can follow.
async fn scenario(world: &World) -> Result<Vec<Command>, Failure> {
    let open = World::sides(true, true);
    let tight = World::sides(false, true);
    let (start_a, start_b, start_c) = (world.valued_starting(tight)?, world.valued_starting(open.clone())?, world.valued_starting(open.clone())?);
    let (a, b, c) = (start_a.unit(), start_b.unit(), start_c.unit());
    let sale = vec![world.path(5, a, b)?, world.path(-5, b, a)?];
    let lone = vec![world.path(5, a, b)?];
    let treasury = world.treasury()?;
    let mut list: Vec<Command> = vec![world.bootstrap()?.into()];
    list.extend(world.moves_to_valued_kinds().await?);
    list.push(world.opens_treasury()?);
    list.extend([
        world.starts(&start_a)?,
        world.change(a, 100)?,
        world.starts(&start_b)?,
        world.change(a, -30)?,
        world.change(a, -80)?,
        world.command("a sale", sale)?,
        world.starts(&start_a)?,
        world.change(c, 1)?,
        world.starts(&start_c)?,
        world.change(c, 7)?,
        world.change(c, 3)?,
        world.command("a sale", lone)?,
        world.command("two paths", vec![world.path(2, treasury, b)?, world.path(-1, treasury, b)?])?,
        world.command("states a fact", Vec::new())?.changing(Changing::new(b).stating(world.fact("renamed")?)),
        world.starts(&world.valued_start(open)?.stating(world.active()?).stating(world.fact("late")?))?,
        world.command("a move", vec![world.path(1, a, c)?, world.path(-1, c, a)?])?,
    ]);
    Ok(list)
}

async fn run_by(lane: &Lane, writer: &Writer, commands: &[Command]) -> Result<(Vec<Outcome>, Image), Failure> {
    let mut outcomes = Vec::new();
    for command in commands {
        outcomes.push(writer.apply(command.clone()).await?);
    }
    let rows = image(&lane.walls, writer).await?;
    Ok((outcomes, rows))
}

/// The commands on a second database, under the first one's key service, of the wall `by` records, its writer founded again on
/// `clock`.
async fn run_on_a_fresh_database(first: &Lane, world: &World, by: &Header<engine::cause::Cause, base::mark::Read>, commands: &[Command], clock: Clock) -> Result<(Vec<Outcome>, Image), Failure> {
    let lane = first.sharing().await?;
    let writer = lane.refound(world, by, clock).await?;
    run_by(&lane, &writer, commands).await
}

fn times_of(outcomes: &[Outcome]) -> Result<Vec<Outcome>, Failure> {
    outcomes
        .iter()
        .map(|outcome| match outcome {
            Outcome::Applied(_done) => Ok(outcome.clone()),
            Outcome::Refused(_done) => Ok(outcome.clone()),
            Outcome::Repeated(_done) => Ok(outcome.clone()),
            Outcome::Unproven(refusal) => Err(Failure::from(refusal.clone()).within("an unproven trigger in the scenario")),
        })
        .collect()
}

#[test]
fn deterministic_the_same_commands_in_the_same_order_give_the_same_rows_and_leaves() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = founded(&mut world, Clock::System).await?;
        let commands = scenario(&world).await?;
        let (first_outcomes, first) = run_by(&lane, &writer, &commands).await?;
        let by = recorded(&lane.walls, &writer).await?;
        let mut all = vec![world.founded()?];
        all.extend(first_outcomes.clone());
        let times = times_of(&all)?;
        let (second_outcomes, second) = run_on_a_fresh_database(&lane, &world, &by, &commands, Clock::Replay(times)).await?;
        if first_outcomes != second_outcomes {
            return Err(Failure::unequal("the answers of a second database", &first_outcomes, &second_outcomes));
        }
        if first != second {
            return Err(Failure::unequal("the rows and leaves a second database holds", &first, &second));
        }
        let applied = all.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
        let refused = all.iter().filter(|outcome| matches!(outcome, Outcome::Refused(_))).count();
        // The scenario holds the moves to the kinds of a unit that holds value, which the world makes when it boots.
        let wanted = world.moves_to_valued_kinds().await?.len().checked_add(16).ok_or(Failure::overflow("a count of commands"))?;
        if applied == wanted && refused == 3 {
            Ok(())
        } else {
            Err(Failure::unequal("the commands the scenario applied and refused, so it exercises both sides", &(wanted, 3_i32), &(applied, refused)))
        }
    })
}

#[test]
fn deterministic_the_same_commands_in_reverse_order_give_other_rows() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = founded(&mut world, Clock::System).await?;
        let commands = scenario(&world).await?;
        let (outcomes, first) = run_by(&lane, &writer, &commands).await?;
        let by = recorded(&lane.walls, &writer).await?;
        let mut all = vec![world.founded()?];
        all.extend(outcomes.clone());
        let times = times_of(&all)?;
        let Some((first_command, rest)) = commands.split_first() else {
            return Err(Failure::missing("command", "the scenario"));
        };
        let mut reversed = rest.to_vec();
        reversed.reverse();
        reversed.insert(0, first_command.clone());
        let (backwards, other) = run_on_a_fresh_database(&lane, &world, &by, &reversed, Clock::Replay(times)).await?;
        let differing = outcomes.iter().skip(1).rev().zip(backwards.iter().skip(1)).filter(|(forward, back)| forward != back).count();
        if first != other && differing > 0 {
            Ok(())
        } else {
            Err(Failure::unequal("the answers that differ in the reverse order, with other rows, so the test sees order", "at least one", &(differing, &other)))
        }
    })
}
