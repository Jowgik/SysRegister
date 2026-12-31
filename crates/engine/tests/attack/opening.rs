//! What the whole-wall audit at every reload costs a wall's opening (design.md section 14, "restart time"): a wall of many units,
//! each started and then given a value by a path, two acts each, is opened again by a second engine, whose writer audits every row's tag and the seal before it
//! loads its memory. An honest wall opens whole, nothing held out; the times are printed for the log.

use crate::common::{Mounting as _, World, ok, one, recorded, run, unsigned};
use support::failure::Failure;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::Clock;
use seal::publish::Publication;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::oneshot;

/// How many units the wall is built with, each started and given a value in two acts of its own. Kept small so the suite stays
/// quick: the time grows with the rows (4,000 units measured once: target/box/opening2.txt).
const UNITS: usize = 1_000;

#[test]
fn load_a_wall_of_many_units_opens_whole_after_its_audit_and_the_time_is_printed() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let built = Instant::now();
        let mut units = Vec::with_capacity(UNITS);
        let mut waiting: Vec<oneshot::Receiver<Result<Outcome, Refusal>>> = Vec::with_capacity(UNITS);
        for _unit in 0..UNITS {
            let starting = world.valued_starting(World::sides(false, true))?;
            units.push(starting.unit());
            waiting.push(writer.submit(world.starts(&starting)?).await?);
        }
        for heard in waiting.drain(..) {
            ok(heard.await.map_err(|_lost| Refusal::AnswerLost)?, "a unit started")?;
        }
        for unit in units {
            waiting.push(writer.submit(world.change(unit, 1)?).await?);
        }
        for heard in waiting {
            ok(heard.await.map_err(|_lost| Refusal::AnswerLost)?, "a unit given its first value")?;
        }
        let building = built.elapsed();
        let header = recorded(&lane.walls, &writer).await?;
        let checked = Instant::now();
        let report = lane.walls.verify(&writer, &Publication::Nothing).await?;
        let verifying = checked.elapsed();
        if !report.findings().is_empty() {
            return Err(Failure::standing("the findings of the honest wall", report.findings()));
        }
        let keys: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
        let engine = Walls::connect(&lane.url, 4, keys, unsigned()).await?;
        let opened = Instant::now();
        let again = engine.open(&header, Clock::System).await?;
        let opening = opened.elapsed();
        let restored = Instant::now();
        let held = again.restore().await?;
        let restoring = restored.elapsed();
        support::say!(
            "opening: {UNITS} units, each started and given a value in two acts: built in {} ms; verified in {} ms; opened (audit and memory) in {} ms; restored (audit and memory again) in {} ms",
            building.as_millis(),
            verifying.as_millis(),
            opening.as_millis(),
            restoring.as_millis()
        );
        if held.is_empty() { Ok(()) } else { Err(Failure::unequal("what an honest wall holds out when opened", &"nothing", &held)) }
    })
}
