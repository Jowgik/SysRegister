//! The key check of a signed read (ADR 0005, sections 5 and 9, piece 4): key K of origin O is current in wall W at time t, read
//! from the wall's own key rows, or refused with its code.

use crate::common::{World, ok, one, run, shown};
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::Writer;
use base::id::{self, Uuid};
use std::time::{SystemTime, UNIX_EPOCH};
use trigger::refusal::Refusal as TriggerRefusal;

/// The time now, in microseconds since 1970.
fn now() -> Result<i64, String> {
    i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).map_err(shown)?.as_micros()).map_err(shown)
}

/// The check must be refused with exactly `want`.
async fn refused(walls: &Walls, by: &Writer, (origin, key, at): (Uuid, Uuid, i64), want: TriggerRefusal, what: &str) -> Result<(), String> {
    match walls.current_key(by, origin, key, at).await {
        Err(Refusal::Trigger(got)) if got == want => Ok(()),
        other => Err(format!("{what}: want {want:?} ({}), got {other:?}", want.code())),
    }
}

#[test]
fn enforced_a_current_key_passes_and_an_ended_unknown_early_or_other_origins_key_is_refused_with_its_code() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let current = lane.walls.current_key(&writer, world.origin, world.key, now()?).await.map_err(shown)?;
        if (current.id(), current.origin()) != (world.key, world.origin) {
            return Err(format!("the current key given back is {current:?}, not the origin's key"));
        }
        refused(&lane.walls, &writer, (world.origin, id::issue(), now()?), TriggerRefusal::KeyUnknown, "a key the wall never began").await?;
        refused(&lane.walls, &writer, (id::issue(), world.key, now()?), TriggerRefusal::KeyOfAnotherOrigin, "the key named for another origin").await?;
        refused(&lane.walls, &writer, (world.origin, world.key, 0), TriggerRefusal::KeyNotYetValid, "a time before the key began").await?;
        ok(writer.apply(world.command("ends the origin's key", Vec::new())?.ending_key(world.key)).await, "the act that ends the origin's key")?;
        refused(&lane.walls, &writer, (world.origin, world.key, now()?), TriggerRefusal::KeyEnded, "a key that ended").await
    })
}

#[test]
fn connected_a_key_of_another_wall_is_unknown_to_this_wall() -> Result<(), String> {
    run(async {
        let mut a = World::mounting();
        let (lane, writer_a) = one(&mut a).await?;
        let mut b = World::mounting();
        let writer_b = lane.found(&mut b, engine::writer::Clock::System).await?;
        let _current = lane.walls.current_key(&writer_b, b.origin, b.key, now()?).await.map_err(shown)?;
        refused(&lane.walls, &writer_a, (b.origin, b.key, now()?), TriggerRefusal::KeyUnknown, "b's key checked in a's wall").await
    })
}
