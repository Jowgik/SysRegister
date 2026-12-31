//! The wall's writer (audit findings G and F, core-rules.md, bars 6 and 10): its task's end is read and never dropped, and an
//! answer nobody waits for is counted and the command stands. The keys it proves triggers against are a `KeySet`, which holds
//! each key id once (trigger/tests/bars.rs, `KeyIdAmbiguous`).

use crate::common::{Failure, Mounting as _, World, count, ok, one, run};
use engine::refusal::Refusal;

#[test]
fn correct_a_writer_whose_callers_all_waited_closes_with_no_answer_unheard() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        ok(writer.apply(world.start(World::sides(true, true))?.0).await, "a command whose caller waits")?;
        let unheard = writer.close().await?;
        if unheard != 0 {
            return Err(Failure::unequal("the answers unheard, every caller having waited", &0, &unheard));
        }
        match writer.close().await {
            Err(Refusal::WriterClosed) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::WriterClosed, &other).within("a second close")),
        }
    })
}

#[test]
fn correct_an_answer_nobody_waits_for_is_counted_and_its_command_stands() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (command, unit) = world.start(World::sides(true, true))?;
        let heard = writer.submit(command).await?;
        drop(heard);
        let unheard = writer.close().await?;
        if unheard != 1 {
            return Err(Failure::unequal("the answers unheard, the one nobody waited for", &1, &unheard));
        }
        let units = count(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        if units != 3 {
            return Err(Failure::unequal("the units after a command whose caller did not wait: the first agent, the treasury and its own", &3, &units));
        }
        match writer.apply(world.change(unit, 1)?).await {
            Err(Refusal::WriterClosed) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::WriterClosed, &other).within("a command to a closed writer")),
        }
    })
}
