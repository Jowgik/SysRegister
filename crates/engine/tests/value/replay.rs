//! Replay gives the same holdings (design.md, section 9): the commands of a wall, given again in order to a second database on
//! the times of the first, leave the same holding rows, each with its net and balance; given in reverse order they leave others,
//! or the check could not see order.

use crate::common::{path, ValueWorld, Lane, SETUP, World, founded, holdings, recorded, reopened, run};
use record::value::HoldingRow;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use support::failure::Failure;

/// Commands whose holdings depend on order: a transfer needs its units, an overdraw of a unit that may not owe is refused.
async fn scenario(world: &World) -> Result<Vec<Command>, Failure> {
    let ((owing, o), (keeper, k), (sink, s)) = (world.starting_valued(World::sides(true, true))?, world.starting_valued(World::sides(false, true))?, world.starting_valued(World::sides(false, true))?);
    let (m, other) = (world.measure, world.other()?);
    let mut list: Vec<Command> = world.setup().await?;
    list.extend(
        [
            world.command("the units", Vec::new())?.starting(owing).starting(keeper).starting(sink),
            world.command("the keeper is given 10", vec![path(m, 10, &o, &k)?])?,
            world.command("the keeper passes 4 on", vec![path(m, 4, &k, &s)?, path(other, 6, &o, &k)?])?,
            world.command("more than the keeper holds", vec![path(m, 7, &k, &s)?])?,
            world.command("the sink pays back", vec![path(m, 4, &s, &o)?])?,
        ]
    );
    Ok(list)
}

async fn run_by(lane: &Lane, writer: &Writer, commands: &[Command]) -> Result<(Vec<Outcome>, Vec<HoldingRow<base::mark::Read>>), Failure> {
    let mut outcomes = Vec::new();
    for command in commands {
        outcomes.push(writer.apply(command.clone()).await?);
    }
    Ok((outcomes, holdings(lane, writer).await?))
}

#[test]
fn value_replayed_in_order_the_holdings_are_the_same_and_in_reverse_order_they_are_not() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = founded(&mut world, Clock::System).await?;
        let commands = scenario(&world).await?;
        let (applied, first) = run_by(&lane, &writer, &commands).await?;
        let mut outcomes = vec![world.founded()?];
        outcomes.extend(applied.clone());
        let by = recorded(&lane, &writer).await?;
        if first.is_empty() || !applied.iter().any(|outcome| matches!(outcome, Outcome::Refused(_))) {
            return Err(Failure::unequal("what the scenario exercises", "a holding and a refused command", &(first, applied)));
        }
        let (second_lane, second_writer) = reopened(&lane, &world, &by, Clock::Replay(outcomes.clone())).await?;
        let (second_outcomes, second) = run_by(&second_lane, &second_writer, &commands).await?;
        if second_outcomes != applied || second != first {
            return Err(Failure::unequal("the outcomes and holdings of a second database, those of the first", &(applied, first), &(second_outcomes, second)));
        }
        let Some((boot, rest)) = commands.split_at_checked(SETUP) else {
            return Err(Failure::missing("command past the setup", &commands));
        };
        let mut reversed = boot.to_vec();
        reversed.extend(rest.iter().rev().cloned());
        let (third_lane, third_writer) = reopened(&lane, &world, &by, Clock::Replay(outcomes)).await?;
        let (_backwards, other) = run_by(&third_lane, &third_writer, &reversed).await?;
        if other == first {
            return Err(Failure::unequal("the holdings of the reverse order", "others than those of the first order", &other));
        }
        Ok(())
    })
}
