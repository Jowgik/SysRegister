//! Adversarial (2026-11-14), door 4 and door 1 on the trigger atom (design.md E1, section 6 step 1, section 11;
//! founder-rulings.md#transaction, answer 4; #trigger-and-action, "B is ok."). Each attack has its good case beside it where one
//! exists.

use crate::common::{Attack as _, Mounting as _, World, denied, ok, one, rows, run, shown};
use crate::tamper::{Attacker, Landed, place};
use base::fact::FactValue;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::{ActFact, Command, Declare};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::outcome::Outcome;
use base::id as attribute;
use store::stored::{Cell, Stored};
use store::trigger::Column as TriggerColumn;
use store::trigger::key::KeyColumn;
use trigger::Row as TriggerRow;
use trigger::key::{KeyNamed, KeyRow, OriginKey};
use trigger::refusal::Refusal as TriggerRefusal;

/// A path of `minor` from the treasury to `unit`, under a trigger of id `trigger` carrying the custom key `key`.
fn pay(world: &World, trigger: Uuid, key: &str, unit: Uuid, minor: i64) -> Result<Command, String> {
    let signer = world.claimed(world.origin_key()?, trigger, Some(key))?;
    Command::new(signer, String::from("pay"), vec![world.path(minor, world.treasury()?, unit)?]).map_err(shown)
}

#[test]
fn immutable_a_trigger_id_the_wall_cannot_read_back_is_never_written() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let _before: Vec<TriggerRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, TriggerColumn::Table).await?;
        let _clean = writer.restore().await.map_err(shown)?;
        let foreign = Uuid::from_u128(0x6ba7_b810_9dad_41d1_80b4_00c0_4fd4_30c8);
        let Ok(signer) = world.claimed(world.origin_key()?, foreign, None) else {
            return Ok(());
        };
        let command = Command::new(signer, String::from("start"), Vec::new()).map_err(shown)?.starting(world.valued_starting(World::sides(true, true))?);
        match writer.apply(command).await {
            Ok(Outcome::Unproven(_)) | Err(_) => return Ok(()),
            Ok(Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_)) => {}
        }
        let read: Result<Vec<TriggerRow<'static, base::mark::Read>>, String> = rows(&lane.walls, &writer, TriggerColumn::Table).await;
        let reloaded = writer.restore().await;
        match (read, reloaded) {
            (Ok(_), Ok(_)) => Ok(()),
            (read, reloaded) => Err(format!(
                "FAULT: the engine wrote trigger {foreign}, an id it cannot read back: the triggers read {:?}, the writer's reload {:?}",
                read.err(),
                reloaded.err()
            )),
        }
    })
}

#[test]
fn enforced_the_agent_of_a_key_an_act_begins_cannot_change_after_its_origin_signed() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let victim = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&victim)?).await, "the unit the key is moved to")?;
        let key_id = id::issue();
        let secret: Vec<u8> = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
        let origin = world.origin;
        let key_for = |agent: Uuid| {
            OriginKey::new(
                |named| match named {
                    KeyNamed::Origin => origin,
                    KeyNamed::Id => key_id,
                    KeyNamed::Agent => agent,
                },
                &secret,
            )
            .map(|key| key.public())
            .map_err(shown)
        };
        let signed_for = world.command("begins a key", Vec::new())?.beginning_key(key_for(world.agent)?);
        let received = signed_for.signed().map_err(shown)?;
        let carried = Command::beside(&signed_for, received, String::from("begins a key"), Vec::new()).map_err(shown)?.beginning_key(key_for(victim.unit())?);
        let outcome = writer.apply(carried).await;
        let keys: Vec<KeyRow<base::mark::Read>> = rows(&lane.walls, &writer, KeyColumn::Table).await?;
        let moved = keys.iter().filter(|row| row.public().id() == key_id && row.public().agent() == victim.unit()).count();
        if moved == 0 {
            Ok(())
        } else {
            Err(format!("FAULT: the origin signed key {key_id} for its agent {}; carried under that signature it was begun for {} ({outcome:?})", world.agent, victim.unit()))
        }
    })
}

#[test]
fn enforced_one_trigger_id_never_stands_for_a_repeated_refusal_and_an_applied_act() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(false, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit that may not owe")?;
        ok(writer.apply(world.change(unit.unit(), 5)?).await, "it holds 5")?;
        let fresh = || format!("k-{}", id::issue());
        let taken = id::issue();
        match writer.apply(world.change(unit.unit(), -1_000)?).await {
            Ok(Outcome::Refused(_)) => {}
            other => return Err(format!("the first overdraw: want a refusal recorded in full, got {other:?}")),
        }
        match writer.apply(pay(&world, taken, &fresh(), unit.unit(), -1_000)?).await {
            Ok(Outcome::Repeated(_)) => {}
            other => return Err(format!("the same overdraw under trigger {taken}: want a repeat, got {other:?}")),
        }
        if let Ok(Outcome::Applied(done)) = writer.apply(pay(&world, taken, &fresh(), unit.unit(), 5)?).await {
            return Err(format!("FAULT: trigger {taken} names a repeated refusal and the applied act {}", done.transaction()));
        }
        let applied_under = id::issue();
        ok(writer.apply(pay(&world, applied_under, &fresh(), unit.unit(), 1)?).await, "an act under its own trigger")?;
        match writer.apply(world.change(unit.unit(), -1_000)?).await {
            Ok(Outcome::Refused(_)) => {}
            other => return Err(format!("a later overdraw: want a refusal recorded in full, got {other:?}")),
        }
        match writer.apply(pay(&world, applied_under, &fresh(), unit.unit(), -1_000)?).await {
            Ok(Outcome::Repeated(done)) => Err(format!("FAULT: trigger {applied_under} names an applied act and the repeat {done:?}")),
            Ok(Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
        }
    })
}

#[test]
fn enforced_a_proven_trigger_stating_one_attribute_twice_is_a_recorded_refusal_and_its_key_stays_used() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let number = attribute::issue();
        let declaration = FactDeclaration::parse(&number.to_string(), &StatedLimits::number(1, 10)).map_err(shown)?;
        ok(writer.apply(world.declaring("declares a number")?.declaring(Declare::Fact(declaration))).await, "a number declared")?;
        ok(writer.apply(world.declares_signing(&[number]).await?).await, "the wall moves to the trigger kind")?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let one_fact = pay(&world, id::issue(), &format!("once-{}", id::issue()), unit.unit(), 2)?.trigger_stating(ActFact::new(number, FactValue::number(3))).trigger_under(crate::common::SIGNING, 1).map_err(shown)?;
        ok(writer.apply(one_fact).await, "one fact of the attribute on a trigger")?;
        let key = format!("twice-{}", id::issue());
        let twice = pay(&world, id::issue(), &key, unit.unit(), 5)?
            .trigger_under(crate::common::SIGNING, 1)
            .map_err(shown)?
            .trigger_stating(ActFact::new(number, FactValue::number(3)))
            .trigger_stating(ActFact::new(number, FactValue::number(4)));
        let first = writer.apply(twice).await;
        let second = writer.apply(pay(&world, id::issue(), &key, unit.unit(), 9)?).await;
        let recorded = matches!(first, Ok(Outcome::Refused(_) | Outcome::Repeated(_)));
        let key_held = !matches!(second, Ok(Outcome::Applied(_)));
        if recorded && key_held {
            Ok(())
        } else {
            Err(format!("FAULT: a trigger proven by its origin's key, one attribute twice, came back {first:?}; another ask under its key came back {second:?}"))
        }
    })
}

#[test]
fn enforced_a_custom_key_moved_around_the_engine_does_not_free_the_key_for_another_ask() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let good = format!("good-{}", id::issue());
        ok(writer.apply(pay(&world, id::issue(), &good, unit.unit(), 5)?).await, "the first ask under a key")?;
        denied(writer.apply(pay(&world, id::issue(), &good, unit.unit(), 9)?).await, Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk), "another ask under it")?;
        let key = format!("moved-{}", id::issue());
        ok(writer.apply(pay(&world, id::issue(), &key, unit.unit(), 5)?).await, "the first ask under the attacked key")?;
        let held: Vec<TriggerRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, TriggerColumn::Table).await?;
        let row = held.iter().find(|row| *row.claim().custom() == trigger::claim::Custom::Key(key.clone())).ok_or_else(|| String::from("no trigger holds the key"))?;
        let at = place::<TriggerRow<'static>>(TriggerColumn::CustomKey)?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.set::<TriggerRow<'static>>(&row.cells().map_err(shown)?, at, &Cell::Text(format!("{key}-elsewhere"))).await? != Landed::Accepted {
            return Ok(());
        }
        match writer.apply(pay(&world, id::issue(), &key, unit.unit(), 9)?).await {
            Ok(Outcome::Applied(done)) => Err(format!("FAULT: a key cell changed around the engine freed key {key}: another ask under it was applied, {}", done.transaction())),
            Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
        }
    })
}

#[test]
fn enforced_another_ask_under_a_used_trigger_id_is_refused_with_jg420_and_the_same_ask_returns_its_record() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let taken = id::issue();
        let first = pay(&world, taken, &format!("k-{}", id::issue()), unit.unit(), 5)?;
        let done = match writer.apply(first.clone()).await {
            Ok(Outcome::Applied(done)) => done,
            other => return Err(format!("the first ask under trigger {taken}: want Applied, got {other:?}")),
        };
        match writer.apply(first).await {
            Ok(Outcome::Applied(again)) if again.transaction() == done.transaction() => {}
            other => return Err(format!("the same ask under trigger {taken} again: want its recorded outcome, got {other:?}")),
        }
        let before: Vec<TriggerRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, TriggerColumn::Table).await?;
        match writer.apply(pay(&world, taken, &format!("k-{}", id::issue()), unit.unit(), 6)?).await {
            Ok(Outcome::Unproven(TriggerRefusal::TriggerUsedForAnotherAsk)) => {}
            other => return Err(format!("another ask under trigger {taken}: want TriggerUsedForAnotherAsk (JG420), got {other:?}")),
        }
        let after: Vec<TriggerRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, TriggerColumn::Table).await?;
        if after.len() == before.len() { Ok(()) } else { Err(format!("the refused ask wrote a trigger: {} triggers before, {} after", before.len(), after.len())) }
    })
}
