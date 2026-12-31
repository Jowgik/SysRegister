//! Adversarial (2026-11-14), door 4 and door 1 on the trigger atom (design.md E1, section 6 step 1, section 11;
//! founder-rulings.md#transaction, answer 4; #trigger-and-action, "B is ok."). Each attack has its good case beside it where one
//! exists.

use crate::common::{Attack as _, Mounting as _, World, denied, ok, one, rows, run};
use support::failure::Failure;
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
fn pay(world: &World, trigger: Uuid, key: &str, unit: Uuid, minor: i64) -> Result<Command, Failure> {
    let signer = world.claimed(world.origin_key()?, trigger, Some(key))?;
    Ok(Command::new(signer, String::from("pay"), vec![world.path(minor, world.treasury()?, unit)?])?)
}

#[test]
fn immutable_a_trigger_id_the_wall_cannot_read_back_is_never_written() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let _before: Vec<TriggerRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, TriggerColumn::Table).await?;
        let _clean = writer.restore().await?;
        let foreign = Uuid::from_u128(0x6ba7_b810_9dad_41d1_80b4_00c0_4fd4_30c8);
        let Ok(signer) = world.claimed(world.origin_key()?, foreign, None) else {
            return Ok(());
        };
        let command = Command::new(signer, String::from("start"), Vec::new())?.starting(world.valued_starting(World::sides(true, true))?);
        match writer.apply(command).await {
            Ok(Outcome::Unproven(_)) | Err(_) => return Ok(()),
            Ok(Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_)) => {}
        }
        let read: Result<Vec<TriggerRow<'static, base::mark::Read>>, Failure> = rows(&lane.walls, &writer, TriggerColumn::Table).await;
        let reloaded = writer.restore().await;
        match (read, reloaded) {
            (Ok(_), Ok(_)) => Ok(()),
            (read, reloaded) => Err(Failure::unequal("FAULT: the read of the triggers and the writer's reload after a trigger of this id was written", &"both read back", &(read.err(), reloaded.err())).within(&foreign)),
        }
    })
}

#[test]
fn enforced_the_agent_of_a_key_an_act_begins_cannot_change_after_its_origin_signed() -> Result<(), Failure> {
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
        };
        let signed_for = world.command("begins a key", Vec::new())?.beginning_key(key_for(world.agent)?);
        let received = signed_for.signed()?;
        let carried = Command::beside(&signed_for, received, String::from("begins a key"), Vec::new())?.beginning_key(key_for(victim.unit())?);
        let outcome = writer.apply(carried).await;
        let keys: Vec<KeyRow<base::mark::Read>> = rows(&lane.walls, &writer, KeyColumn::Table).await?;
        let moved = keys.iter().filter(|row| row.public().id() == key_id && row.public().agent() == victim.unit()).count();
        if moved == 0 {
            Ok(())
        } else {
            Err(Failure::unequal("FAULT: the agent a key is begun for, the one its origin signed", &world.agent, &(victim.unit(), &outcome)).within(&key_id))
        }
    })
}

#[test]
fn enforced_one_trigger_id_never_stands_for_a_repeated_refusal_and_an_applied_act() -> Result<(), Failure> {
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
            other => return Err(Failure::unequal("the first overdraw, a refusal recorded in full", &"Refused", &other)),
        }
        match writer.apply(pay(&world, taken, &fresh(), unit.unit(), -1_000)?).await {
            Ok(Outcome::Repeated(_)) => {}
            other => return Err(Failure::unequal("the same overdraw under this trigger", &"Repeated", &other).within(&taken)),
        }
        match writer.apply(pay(&world, taken, &fresh(), unit.unit(), 5)?).await {
            Ok(Outcome::Applied(done)) => return Err(Failure::unequal("FAULT: an act under this trigger, which names a repeated refusal", &"not Applied", &done).within(&taken)),
            Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => {}
        }
        let applied_under = id::issue();
        ok(writer.apply(pay(&world, applied_under, &fresh(), unit.unit(), 1)?).await, "an act under its own trigger")?;
        match writer.apply(world.change(unit.unit(), -1_000)?).await {
            Ok(Outcome::Refused(_)) => {}
            other => return Err(Failure::unequal("a later overdraw, a refusal recorded in full", &"Refused", &other)),
        }
        match writer.apply(pay(&world, applied_under, &fresh(), unit.unit(), -1_000)?).await {
            Ok(Outcome::Repeated(done)) => Err(Failure::unequal("FAULT: an overdraw under this trigger, which names an applied act", &"not Repeated", &done).within(&applied_under)),
            Ok(Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
        }
    })
}

#[test]
fn enforced_a_proven_trigger_stating_one_attribute_twice_is_a_recorded_refusal_and_its_key_stays_used() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let number = attribute::issue();
        let declaration = FactDeclaration::parse(&number.to_string(), &StatedLimits::number(1, 10))?;
        ok(writer.apply(world.declaring("declares a number")?.declaring(Declare::Fact(declaration))).await, "a number declared")?;
        ok(writer.apply(world.declares_signing(&[number]).await?).await, "the wall moves to the trigger kind")?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let one_fact = pay(&world, id::issue(), &format!("once-{}", id::issue()), unit.unit(), 2)?.trigger_stating(ActFact::new(number, FactValue::number(3))).trigger_under(crate::common::SIGNING, 1)?;
        ok(writer.apply(one_fact).await, "one fact of the attribute on a trigger")?;
        let key = format!("twice-{}", id::issue());
        let twice = pay(&world, id::issue(), &key, unit.unit(), 5)?
            .trigger_under(crate::common::SIGNING, 1)?
            .trigger_stating(ActFact::new(number, FactValue::number(3)))
            .trigger_stating(ActFact::new(number, FactValue::number(4)));
        let first = writer.apply(twice).await;
        let second = writer.apply(pay(&world, id::issue(), &key, unit.unit(), 9)?).await;
        let recorded = matches!(first, Ok(Outcome::Refused(_) | Outcome::Repeated(_)));
        let key_held = !matches!(second, Ok(Outcome::Applied(_)));
        if recorded && key_held {
            Ok(())
        } else {
            Err(Failure::unequal("FAULT: a proven trigger stating one attribute twice, and another ask under its key", &("Refused", "not Applied"), &(&first, &second)))
        }
    })
}

#[test]
fn enforced_a_custom_key_moved_around_the_engine_does_not_free_the_key_for_another_ask() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let good = format!("good-{}", id::issue());
        ok(writer.apply(pay(&world, id::issue(), &good, unit.unit(), 5)?).await, "the first ask under a key")?;
        denied(writer.apply(pay(&world, id::issue(), &good, unit.unit(), 9)?).await, &Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk), "another ask under it")?;
        let key = format!("moved-{}", id::issue());
        ok(writer.apply(pay(&world, id::issue(), &key, unit.unit(), 5)?).await, "the first ask under the attacked key")?;
        let held: Vec<TriggerRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, TriggerColumn::Table).await?;
        let row = held.iter().find(|row| *row.claim().custom() == trigger::claim::Custom::Key(key.clone())).ok_or_else(|| Failure::missing("trigger that holds this key", &key))?;
        let at = place::<TriggerRow<'static>>(&TriggerColumn::CustomKey)?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.set::<TriggerRow<'static>>(&row.cells()?, at, &Cell::Text(format!("{key}-elsewhere"))).await? != Landed::Accepted {
            return Ok(());
        }
        match writer.apply(pay(&world, id::issue(), &key, unit.unit(), 9)?).await {
            Ok(Outcome::Applied(done)) => Err(Failure::unequal("FAULT: another ask under a key whose cell changed around the engine", &"not Applied", &done).within(&key)),
            Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
        }
    })
}

#[test]
fn enforced_another_ask_under_a_used_trigger_id_is_refused_with_jg420_and_the_same_ask_returns_its_record() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let taken = id::issue();
        let first = pay(&world, taken, &format!("k-{}", id::issue()), unit.unit(), 5)?;
        let done = match writer.apply(first.clone()).await {
            Ok(Outcome::Applied(done)) => done,
            other => return Err(Failure::unequal("the first ask under this trigger", &"Applied", &other).within(&taken)),
        };
        match writer.apply(first).await {
            Ok(Outcome::Applied(again)) if again.transaction() == done.transaction() => {}
            other => return Err(Failure::unequal("the same ask under this trigger again, its recorded outcome", &done, &other).within(&taken)),
        }
        let before: Vec<TriggerRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, TriggerColumn::Table).await?;
        match writer.apply(pay(&world, taken, &format!("k-{}", id::issue()), unit.unit(), 6)?).await {
            Ok(Outcome::Unproven(TriggerRefusal::TriggerUsedForAnotherAsk)) => {}
            other => return Err(Failure::unrefused(&TriggerRefusal::TriggerUsedForAnotherAsk, &other).within(&taken)),
        }
        let after: Vec<TriggerRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, TriggerColumn::Table).await?;
        if after.len() == before.len() { Ok(()) } else { Err(Failure::unequal("the triggers after a refused ask", &before.len(), &after.len())) }
    })
}

#[test]
fn correct_a_retry_under_the_same_operation_key_with_a_new_trigger_id_returns_the_first_outcome_first_false() -> Result<(), Failure> {
    use crate::common::applied;
    use engine::outcome::First;
    use support::failure::same;
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit")?;
        let key = format!("stable-{}", id::issue());
        let done = applied(writer.apply(pay(&world, id::issue(), &key, unit.unit(), 5)?).await, "the first ask")?;
        // The retry carries a new trigger id, the same operation key and the same content.
        let again = applied(writer.apply(pay(&world, id::issue(), &key, unit.unit(), 5)?).await, "the retry under the same key")?;
        same("the first outcome's first marker", &done.first(), &First::First)?;
        same("the retry's first marker", &again.first(), &First::Repeat)?;
        same("the retry's transaction", &again.transaction(), &done.transaction())?;
        same("the retry's units", &again.versions(), &done.versions())?;
        denied(
            writer.apply(pay(&world, id::issue(), &key, unit.unit(), 9)?).await,
            &Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk),
            "another content under the used operation key",
        )
    })
}
