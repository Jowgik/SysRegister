//! Deterministic (bar 2) for the action and node atoms: the same commands in the same order on a second database give the
//! same nodes, node facts and memberships, row for row; in reverse order the actions and nodes differ, or the check could
//! not see order. The engine's own replay (crates/engine/tests/bars/deterministic.rs) compares the record, trigger and
//! transaction tables only; the actions are sealed, so a replay of other actions gives other heads, which
//! crates/engine/tests/bars/sealed.rs compares. The second database is given the first one's times, in order, by a replayed
//! clock.

use crate::common::{Failure, Lane, World, acts, founded, recorded, run, sorted};
use node::fact::Decision;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use base::id;
use transaction::Header;


/// The rows of the two atoms, each table sorted by its printed form.
#[derive(Debug, PartialEq, Eq)]
struct Rows {
    actions: Vec<String>,
    nodes: Vec<String>,
    node_facts: Vec<String>,
    memberships: Vec<String>,
}

/// Commands whose outcome depends on order, two of them acts whose node states an approval.
fn scenario(world: &World) -> Result<Vec<Command>, Failure> {
    let attribute = id::issue();
    let (holder, tight) = (world.holder()?, world.tight_holder()?);
    let (start_a, start_b) = (world.starting(&tight)?, world.starting(&holder)?);
    let (a, b) = (start_a.unit(), start_b.unit());
    Ok(vec![
        world.bootstrap()?.into(),
        world.declares_flag(attribute)?.into(),
        world.moves_to(&holder, "moves to the holder kind")?,
        world.moves_to(&tight, "moves to the tight holder kind")?,
        world.opens_treasury()?,
        world.starts(&start_a)?,
        world.change(a, &tight, 10)?,
        world.change(a, &tight, -4)?,
        world.change(a, &tight, -8)?,
        world.starts_as(World::approval(attribute, Decision::Approved)?, "an approval")?,
        world.change(b, &holder, 2)?,
        world.starts(&start_b)?,
        world.change(id::issue(), &holder, 1)?.stating(World::approval(attribute, Decision::Rejected)?),
    ])
}

/// The commands on a second database, under the first one's key service, of the wall `by` records, its writer founded again on
/// `clock`.
async fn replayed(first: &Lane, world: &World, by: &Header<engine::cause::Cause, base::mark::Read>, commands: &[Command], clock: Clock) -> Result<(Vec<Outcome>, Rows), Failure> {
    let lane = first.sharing().await?;
    let writer = lane.refound(world, by, clock).await?;
    applied_by(&lane, &writer, commands).await
}

/// The wall founded for `world` on a first database on the system clock, the scenario applied there, and a recorded
/// transaction of the wall, which a second database's writer reopens it from.
async fn on_a_first_database(world: &mut World) -> Result<(Lane, Vec<Command>, Vec<Outcome>, Rows, Header<engine::cause::Cause, base::mark::Read>), Failure> {
    let (lane, writer) = founded(world, Clock::System).await?;
    let commands = scenario(world)?;
    let (applied, rows) = applied_by(&lane, &writer, &commands).await?;
    // A replay takes the founding act's time first.
    let mut times = vec![world.founded()?];
    times.extend(applied);
    let by = recorded(&lane.walls, &writer).await?;
    Ok((lane, commands, times, rows, by))
}

async fn applied_by(lane: &Lane, writer: &Writer, commands: &[Command]) -> Result<(Vec<Outcome>, Rows), Failure> {
    let mut times = Vec::new();
    for command in commands {
        let outcome = writer.apply(command.clone()).await?;
        times.push(match &outcome {
            Outcome::Applied(_done) => outcome.clone(),
            Outcome::Refused(_done) => outcome.clone(),
            Outcome::Repeated(_done) => outcome.clone(),
            Outcome::Unproven(_refusal) => return Err(Failure::missing("proof of a trigger of the scenario", &outcome)),
        });
    }
    let held = acts(&lane.walls, writer).await?;
    let rows = Rows { actions: sorted(&held.actions), nodes: sorted(&held.nodes), node_facts: sorted(&held.node_facts), memberships: sorted(&held.memberships) };
    Ok((times, rows))
}

#[test]
fn deterministic_the_same_commands_in_the_same_order_give_the_same_nodes_node_facts_and_memberships() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, commands, times, first, by) = on_a_first_database(&mut world).await?;
        let (_again, second) = replayed(&lane, &world, &by, &commands, Clock::Replay(times)).await?;
        if first.node_facts.len() != 1 {
            return Err(Failure::unequal("the count of node facts, the scenario's approval of an applied act", &1, &first.node_facts.len()));
        }
        if first.nodes == second.nodes && first.node_facts == second.node_facts && first.memberships == second.memberships {
            Ok(())
        } else {
            Err(Failure::unequal("the nodes, node facts and memberships of a second database, the first's", &first, &second))
        }
    })
}

#[test]
fn deterministic_the_same_commands_in_reverse_order_give_other_actions_and_nodes() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, commands, times, first, by) = on_a_first_database(&mut world).await?;
        let Some((boot, rest)) = commands.split_first() else {
            return Err(Failure::missing("first command of the scenario", &commands));
        };
        let mut reversed = rest.to_vec();
        reversed.reverse();
        reversed.insert(0, boot.clone());
        let (_again, other) = replayed(&lane, &world, &by, &reversed, Clock::Replay(times)).await?;
        if first.actions != other.actions && first.nodes != other.nodes {
            Ok(())
        } else {
            Err(Failure::missing("difference in the actions and the nodes of the reverse order (the check cannot see order)", &other))
        }
    })
}
