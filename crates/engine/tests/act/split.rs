//! How a wide piece of work is sent as acts within the ceilings of one act (Decided 2026-11-15e, 1), shared by the act tests
//! and the wide measure (`tests/wide-measure`, which includes this file by path), so the split has one home. It uses only what
//! both binaries' `common` hold: `World::command`, `World::fact` and `World::sides`.

use crate::common::World;
use support::failure::Failure;
use base::id::Uuid;
use engine::command::{Changing, Command};
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::Writer;

/// `units` starts as the sizes of acts within the ceilings of one act, each start stating its state and one fact (Decided 2026-11-15e, 1: "the
/// four tests of one wide act send the same units as acts within the ceilings, in one batch"): as many full acts as fit, and
/// the rest in one more.
pub(crate) fn acts_of(units: usize) -> Result<Vec<usize>, Failure> {
    // A start states two facts, its state and one more, so an act holds half the fact ceiling of units.
    let most = transaction::ceiling::FACTS.checked_div(2).ok_or_else(|| Failure::overflow("half the fact ceiling"))?.min(transaction::ceiling::STARTS);
    let full = units.checked_div(most).ok_or_else(|| Failure::overflow("the units over an act's ceiling"))?;
    let rest = units.checked_rem(most).ok_or_else(|| Failure::overflow("the units over an act's ceiling"))?;
    let mut sizes = vec![most; full];
    if rest > 0 {
        sizes.push(rest);
    }
    Ok(sizes)
}

/// One start command for each of `sizes`, each starting that many units with one fact each, and the units they start, in order.
pub(crate) fn starts_of(world: &World, sizes: &[usize]) -> Result<(Vec<Command>, Vec<Uuid>), Failure> {
    let mut commands = Vec::with_capacity(sizes.len());
    let mut units = Vec::new();
    for size in sizes {
        let mut command = world.command("start", Vec::new())?;
        for _n in 0..*size {
            let starting = world.agent_start()?.stating(world.active()?).stating(world.fact("a name")?);
            units.push(starting.unit());
            command = command.starting(starting);
        }
        commands.push(command);
    }
    Ok((commands, units))
}

/// One change command for each of `sizes`, taking `units` in order, each stating the fact `name` of every unit it names.
pub(crate) fn changes_of(world: &World, units: &[Uuid], sizes: &[usize], name: &str) -> Result<Vec<Command>, Failure> {
    let mut commands = Vec::with_capacity(sizes.len());
    let mut at: usize = 0;
    for size in sizes {
        let end = at.checked_add(*size).ok_or_else(|| Failure::overflow("a count of units"))?;
        let mut command = world.command("change", Vec::new())?;
        for unit in units.get(at..end).ok_or_else(|| Failure::missing("range of units", &(at..end, units.len())))? {
            command = command.changing(Changing::new(*unit).stating(world.fact(name)?));
        }
        commands.push(command);
        at = end;
    }
    Ok(commands)
}

/// `commands` sent to `writer` one after another without waiting, so the writer decides them in batches, and the outcome of
/// each, in order.
pub(crate) async fn sent(writer: &Writer, commands: Vec<Command>) -> Result<Vec<Result<Outcome, Refusal>>, Failure> {
    let mut heard = Vec::with_capacity(commands.len());
    for command in commands {
        heard.push(writer.submit(command).await?);
    }
    let mut outcomes = Vec::with_capacity(heard.len());
    for waiting in heard {
        outcomes.push(waiting.await.map_err(|_lost| Refusal::AnswerLost)?);
    }
    Ok(outcomes)
}
