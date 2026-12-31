//! A repeat of a refused move, asked again once another rule refuses the move, answers its recorded outcome with the units its first
//! refusal was recorded with (founder-rulings.md#trigger-and-action, "a retry of the same command returns its recorded outcome";
//! design.md 4.7: "the refusal names each one"), before a restart and after it. The check runs on a database of its own on the server
//! `DATABASE_URL` names; no assert macro (clippy.toml): it returns `Result<(), Failure>` (`support::failure`).

#[path = "../refusal_units/scene.rs"]
mod scene;

use engine::command::Command;
use engine::outcome::{Outcome, Refused, Repeated};
use engine::writer::{Clock, Writer};
use fixture::lane::{connect, recorded};
use fixture::outcome::{ok, refused, run, said};
use scene::{MOVE, Stuck, retried, stepping};
use support::failure::{Failure, same};

/// What `command` is answered: a repeat of `first`, with its cause.
async fn repeats(writer: &Writer, command: &Command, first: &Refused, what: &str) -> Result<Repeated, Failure> {
    let got = writer.apply(command.clone()).await;
    match got {
        Ok(Outcome::Repeated(done)) if done.first() == first.transaction() && done.cause() == MOVE => Ok(done),
        other => Err(Failure::unequal("the outcome", "a repeat of the first refusal", &said(&other)).within(what)),
    }
}

#[test]
fn deterministic_a_repeat_names_the_units_its_first_refusal_recorded_once_another_rule_refuses_the_move() -> Result<(), Failure> {
    run(async {
        let stuck = Box::pin(Stuck::made()).await?;
        let (world, writer) = (&stuck.founded.world, &stuck.founded.writer);
        let first_ask = stuck.moving()?;
        let first = refused(writer.apply(first_ask.clone()).await, &MOVE, "the move")?;
        same("the units the first refusal names", &first.blockers(), &stuck.sold)?;
        let asked = stuck.moving()?;
        let repeated = repeats(writer, &asked, &first, "the move asked again, two units breaking it").await?;
        same("the units the repeat names as the wall stands", &repeated.blockers(), &stuck.sold)?;
        for unit in &stuck.sold {
            ok(writer.apply(stepping(world, *unit, "open")?).await, "a listing is open again")?;
        }
        ok(writer.apply(stuck.moving()?).await, "the move once no unit breaks the version")?;
        // The wall holds the version now, so the move the repeat asked is refused by its version before any unit is judged.
        let after = repeats(writer, &asked, &first, "the repeat retried once the wall holds the version").await?;
        same("what the retried repeat names", after.named(), first.named())?;
        same("the time and the trigger of the retried repeat", &(after.time(), after.trigger()), &(repeated.time(), repeated.trigger()))?;
        retried(writer, &first_ask, &first, "the first refusal retried beside it").await?;
        let Stuck { lane, founded, .. } = stuck;
        let header = recorded(&lane.walls, &founded.writer).await?;
        let _applied = founded.writer.close().await?;
        let walls = connect(&lane.url, 16, lane.keys.clone()).await?;
        let reopened = walls.open(&header, Clock::System).await?;
        let restarted = repeats(&reopened, &asked, &first, "the repeat retried after a restart").await?;
        same("the retried repeat after a restart", &restarted, &after)
    })
}
