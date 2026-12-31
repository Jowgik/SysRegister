//! The custom key (founder-rulings.md#transaction, the fourth answer of 2026-11-11): a value-moving ask carries a key; the
//! same key again returns the recorded outcome and writes nothing; the same key with another ask is a recorded refusal
//! (JG413); after a refusal the key stays used. Each rule has its good case beside its refusal case, and real competing
//! writers behind a barrier meet one outcome in 20 rounds.

use crate::common::{Failure, Mounting as _, Lane, World, applied, count, denied, ok, one, run, triggers};
use engine::writer::Writer;
use engine::command::{Command};
use engine::outcome::Outcome;
use store::node::change::Column as MembershipColumn;
use store::node::Column as NodeColumn;
use seal::publish::Publication;
use std::sync::Arc;
use tokio::sync::Barrier;
use engine::cause::Cause;
use trigger::refusal::Refusal as TriggerRefusal;
use store::trigger::Column as TriggerColumn;
use base::id::{self, Uuid};

/// A command asking `ask` (its reason), its trigger carrying `key` (or none): a path of `minor` from the treasury to `unit` (a
/// command of its own, since a command holds one primitive), or, for a zero, the start of a unit that moves no value. The
/// trigger signs the hash of the whole command, so two asks that differ in anything are two asks.
fn asking(world: &World, unit: Uuid, key: Option<&str>, ask: &str, minor: i64) -> Result<Command, Failure> {
    let signer = world.claimed(world.origin_key()?, id::issue(), key)?;
    if minor == 0 {
        let starting = world.valued_start(World::sides(true, true))?.stating(world.active()?).stating(world.fact("a name")?);
        return Ok(Command::new(signer, String::from(ask), Vec::new())?.starting(starting));
    }
    Ok(Command::new(signer, String::from(ask), vec![world.path(minor, world.treasury()?, unit)?])?)
}

/// Rows of the act's tables and of the units.
async fn sizes(lane: &Lane, writer: &Writer) -> Result<[i64; 6], Failure> {
    Ok([
        count(&lane.walls, writer, TriggerColumn::Table).await?,
        count(&lane.walls, writer, NodeColumn::Table).await?,
        count(&lane.walls, writer, MembershipColumn::Table).await?,
        count(&lane.walls, writer, store::transaction::Column::Table).await?,
        count(&lane.walls, writer, store::record::start::StartColumn::Table).await?,
        count(&lane.walls, writer, engine::sealing::BlockColumn::Table).await?,
    ])
}

fn grew(before: [i64; 6], by: [i64; 6]) -> Result<[i64; 6], Failure> {
    let [first, second, third, fourth, fifth, sixth] = before;
    let [by_first, by_second, by_third, by_fourth, by_fifth, by_sixth] = by;
    let add = |now: i64, more: i64| now.checked_add(more).ok_or(Failure::overflow("a count of rows"));
    Ok([add(first, by_first)?, add(second, by_second)?, add(third, by_third)?, add(fourth, by_fourth)?, add(fifth, by_fifth)?, add(sixth, by_sixth)?])
}

async fn clean(lane: &Lane, writer: &Writer, what: &str) -> Result<(), Failure> {
    let report = lane.walls.verify(writer, &Publication::Nothing).await?;
    if report.findings().is_empty() { Ok(()) } else { Err(Failure::unequal("the findings of the wall", "none", report.findings()).within(what)) }
}

#[test]
fn correct_a_value_moving_ask_carries_a_key_and_one_without_is_refused_and_recorded() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.began(&writer, World::sides(true, true), 0, "a unit the asks give value to").await?;
        let before = sizes(&lane, &writer).await?;
        denied(
            writer.apply(asking(&world, unit, None, "pay", 5)?).await,
            &Cause::Trigger(TriggerRefusal::ValueAskWithoutCustomKey),
            "a value-moving ask with no key",
        )?;
        let after = sizes(&lane, &writer).await?;
        // The refusal is recorded: its trigger, node and refused transaction, a block; no unit and no membership row (the act node's
        // members are derived, design.md section 3).
        if after != grew(before, [1, 1, 0, 1, 0, 1])? {
            return Err(Failure::unequal("the rows after a refused ask", &grew(before, [1, 1, 0, 1, 0, 1])?, &after));
        }
        ok(writer.apply(asking(&world, unit, Some("k-1"), "pay", 5)?).await, "the same ask with a key")?;
        // An ask that moves no value needs none: a start of zero.
        ok(writer.apply(asking(&world, unit, None, "note", 0)?).await, "an ask that moves no value and has no key")
    })
}

#[test]
fn correct_the_same_key_with_the_same_ask_returns_the_recorded_outcome_and_writes_nothing() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.began(&writer, World::sides(true, true), 0, "a unit the asks give value to").await?;
        let ask = asking(&world, unit, Some("once"), "pay", 5)?;
        let first = applied(writer.apply(ask.clone()).await, "the first ask")?;
        let before = sizes(&lane, &writer).await?;
        let again = applied(writer.apply(ask).await, "the same key with the same ask")?;
        if again != first {
            return Err(Failure::unequal("the repeat of an ask, the recorded outcome", &first, &again));
        }
        let after = sizes(&lane, &writer).await?;
        if after != before {
            return Err(Failure::unequal("the rows after a repeat of an ask", &before, &after));
        }
        clean(&lane, &writer, "a wall with a repeat").await
    })
}

#[test]
fn correct_the_same_key_with_another_ask_is_a_recorded_refusal_and_the_first_stands() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.began(&writer, World::sides(true, true), 0, "a unit the asks give value to").await?;
        ok(writer.apply(asking(&world, unit, Some("shared"), "pay a", 5)?).await, "the first ask")?;
        let before = sizes(&lane, &writer).await?;
        denied(
            writer.apply(asking(&world, unit, Some("shared"), "pay b", 9)?).await,
            &Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk),
            "the same key with another ask (JG413)",
        )?;
        let (after, wanted) = (sizes(&lane, &writer).await?, grew(before, [1, 1, 0, 1, 0, 1])?);
        if after != wanted {
            return Err(Failure::unequal("the rows after the refusal, its trigger, node, memberships and transaction and no unit moved", &wanted, &after));
        }
        clean(&lane, &writer, "a wall with a JG413").await
    })
}

#[test]
fn correct_after_a_refusal_the_key_stays_used() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.began(&writer, World::sides(true, true), 0, "a unit the asks give value to").await?;
        // The first ask under the key is refused: it changes a unit that has no start.
        let refused_ask = Command::new(
            world.claimed(world.origin_key()?, id::issue(), Some("spent"))?,
            String::from("a change of a unit with no start"),
            vec![world.path(1, world.treasury()?, id::issue())?],
        )?;
        let first = writer.apply(refused_ask.clone()).await?;
        if !matches!(&first, Outcome::Refused(done) if done.cause() == Cause::Transaction(transaction::refusal::Refusal::PathUnitUnknown)) {
            return Err(Failure::unrefused(&transaction::refusal::Refusal::PathUnitUnknown, &first).within("the first ask"));
        }
        let before = sizes(&lane, &writer).await?;
        // The same ask again is the recorded refusal, not a second attempt.
        let again = writer.apply(refused_ask).await?;
        let after = sizes(&lane, &writer).await?;
        if again != first || after != before {
            return Err(Failure::unequal("the same ask after a refusal, the recorded refusal with nothing written", &(&first, before), &(&again, after)));
        }
        // A corrected ask under the same key is refused: a new attempt takes a new key.
        denied(
            writer.apply(asking(&world, unit, Some("spent"), "pay corrected", 5)?).await,
            &Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk),
            "a corrected ask under a key a refusal used",
        )?;
        ok(writer.apply(asking(&world, unit, Some("spent again"), "pay corrected", 5)?).await, "the corrected ask under a new key")
    })
}

#[test]
fn concurrent_competing_writers_on_one_key_meet_one_outcome_in_every_round() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.began(&writer, World::sides(true, true), 0, "a unit the asks give value to").await?;
        let rounds = 20_usize;
        for round in 0..rounds {
            let key = format!("race-{round}");
            let ask_a = asking(&world, unit, Some(&key), "ask a", 7)?;
            let ask_b = asking(&world, unit, Some(&key), "ask b", 9)?;
            let barrier = Arc::new(Barrier::new(6));
            let mut handles = Vec::new();
            for caller in 0..6_usize {
                let (barrier, writer) = (Arc::clone(&barrier), writer.clone());
                let ask = if caller % 2 == 0 { ask_a.clone() } else { ask_b.clone() };
                handles.push(tokio::spawn(async move {
                    let _arrived = barrier.wait().await;
                    writer.apply(ask).await
                }));
            }
            let mut answers = Vec::new();
            for handle in handles {
                answers.push(handle.await??);
            }
            let mut distinct: Vec<&Outcome> = Vec::new();
            for answer in &answers {
                if !distinct.contains(&answer) {
                    distinct.push(answer);
                }
            }
            let wins = distinct.iter().filter(|answer| matches!(answer, Outcome::Applied(_))).count();
            let refusals = distinct
                .iter()
                .filter(|answer| matches!(answer, Outcome::Refused(done) if done.cause() == Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk)))
                .count();
            if distinct.len() != 2 || wins != 1 || refusals != 1 {
                return Err(Failure::unequal("the distinct outcomes, one applied and one refused JG413", &(2, 1, 1), &(&distinct, wins, refusals)).within(&("round", round)));
            }
            let held = triggers(&lane.walls, &writer).await?;
            let under = held.iter().filter(|trigger| *trigger.custom() == trigger::claim::Custom::Key(key.clone())).count();
            if under != 2 {
                return Err(Failure::unequal("the triggers under the key, the first ask's and the refused one", &2, &under).within(&("round", round)));
            }
        }
        let units = count(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        if units != 3 {
            return Err(Failure::unequal("the units after 20 rounds of asks that start none: the first agent, the treasury and the unit the asks give value to", &3, &units));
        }
        clean(&lane, &writer, "a wall after the race").await
    })
}
