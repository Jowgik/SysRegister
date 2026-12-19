//! The wall's writer (audit findings G and F, core-rules.md, bars 6 and 10): its task's end is read and never dropped, and an
//! answer nobody waits for is counted and the command stands. The keys it proves triggers against are a `KeySet`, which holds
//! each key id once (trigger/tests/bars.rs, `KeyIdAmbiguous`).

use crate::common::{Mounting as _, World, count, ok, one, run, shown};
use engine::refusal::Refusal;

#[test]
fn correct_a_writer_whose_callers_all_waited_closes_with_no_answer_unheard() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        ok(writer.apply(world.start(World::sides(true, true))?.0).await, "a command whose caller waits")?;
        let unheard = writer.close().await.map_err(shown)?;
        if unheard != 0 {
            return Err(format!("{unheard} answers unheard, though every caller waited"));
        }
        match writer.close().await {
            Err(Refusal::WriterClosed) => Ok(()),
            other => Err(format!("a second close: want WriterClosed (JG632), got {other:?}")),
        }
    })
}

#[test]
fn correct_an_answer_nobody_waits_for_is_counted_and_its_command_stands() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let (command, unit) = world.start(World::sides(true, true))?;
        let heard = writer.submit(command).await.map_err(shown)?;
        drop(heard);
        let unheard = writer.close().await.map_err(shown)?;
        if unheard != 1 {
            return Err(format!("{unheard} answers unheard, not the one nobody waited for"));
        }
        let units = count(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        if units != 3 {
            return Err(format!("{units} units after a command whose caller did not wait: it must stand, so the first agent, the treasury and it"));
        }
        match writer.apply(world.change(unit, 1)?).await {
            Err(Refusal::WriterClosed) => Ok(()),
            other => Err(format!("a command to a closed writer: want WriterClosed (JG632), got {other:?}")),
        }
    })
}
