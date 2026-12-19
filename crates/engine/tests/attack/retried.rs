//! Adversarial (2026-11-15), door 4 on the retry of an ask (design.md section 8: "Decisions read memory, never the database.";
//! founder-rulings.md#trigger-and-action, "B is ok.": "a retry of the same command returns its recorded outcome"). The answer
//! to a retry decides what the writer returns, so it comes from the writer's memory: a stored row changed around the engine
//! after the first act changes no answer, or the audit holds its unit out. The good case is beside the attack.

use crate::common::{Mounting as _, World, applied, one, rows, run, shown};
use crate::tamper::{Attacker, Landed, altered};
use base::id::{self, Uuid};
use engine::cause::{Cause, Held};
use engine::command::Command;
use engine::outcome::Outcome;
use store::stored::Stored;
use store::transaction::Column as TransactionColumn;
use transaction::Header;

/// A path of `minor` from the treasury to `unit`, under a new trigger carrying the custom key `key`.
fn pay(world: &World, key: &str, unit: Uuid, minor: i64) -> Result<Command, String> {
    let signer = world.claimed(world.origin_key()?, id::issue(), Some(key))?;
    Command::new(signer, String::from("pay"), vec![world.path(minor, world.treasury()?, unit)?]).map_err(shown)
}

#[test]
fn correct_a_retry_of_an_applied_ask_answers_its_first_outcome() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        let _started = applied(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let ask = pay(&world, &format!("retry-{}", id::issue()), unit.unit(), 5)?;
        let first = applied(writer.apply(ask.clone()).await, "the first ask")?;
        let again = applied(writer.apply(ask).await, "the same ask again")?;
        if again == first { Ok(()) } else { Err(format!("the retry is not the first outcome: {first:?} then {again:?}")) }
    })
}

#[test]
fn enforced_a_retry_answers_the_outcome_memory_holds_when_its_stored_transaction_is_changed_around_the_engine() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        let _started = applied(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let ask = pay(&world, &format!("retry-{}", id::issue()), unit.unit(), 5)?;
        let first = applied(writer.apply(ask.clone()).await, "the first ask")?;
        // The transaction's header the retry was once read from: its time changed around the engine, after the first act.
        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&lane.walls, &writer, TransactionColumn::Table).await?;
        let header = headers.iter().find(|row| row.id() == first.transaction()).ok_or_else(|| String::from("no header of the first ask"))?;
        let cells = header.cells().map_err(shown)?;
        let at = <Header<Cause> as Stored>::columns().iter().position(|column| *column == TransactionColumn::Time).ok_or_else(|| String::from("no time column"))?;
        let time = cells.get(at).ok_or_else(|| String::from("a header short of its columns"))?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.set::<Header<Cause>>(&cells, at, &altered(time)?).await? != Landed::Accepted {
            return Err(String::from("the database refused a change of a transaction's time"));
        }
        match writer.apply(ask).await {
            Ok(Outcome::Applied(again)) if again == first => Ok(()),
            Ok(Outcome::Refused(held)) if held.cause() == Cause::Held(Held::UnitHeldOut) => Ok(()),
            other => Err(format!("FAULT: a retry after its stored transaction changed around the engine answered {other:?}, not the first outcome {first:?}")),
        }
    })
}
