//! An erasure the key service refused is retried from the record at the writer's next start (ADR 0012, Atomicity: "retried from that
//! record, so a crash repeats the destroy and never loses the act"; design.md section 8: no record is held only in memory). The scene
//! is the `sealed_read` scene, shared by path. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

#[path = "../erasure_keys/bodies.rs"]
mod bodies;
mod common;
#[path = "../sealed_read/scene.rs"]
mod scene;

use crate::bodies::{erasure_body, signed};
use crate::common::{answering, applied, connect, recorded, refusing, run};
use crate::scene::{Scene, text};
use action::operation::Operation;
use base::id::{self, Uuid};
use engine::keys::{KeyService, KeyStore, ValueId};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use std::collections::BTreeSet;
use std::sync::Arc;
use support::database::Database;
use support::failure::{Failure, same};

/// The transactions whose value of `unit`'s secret still has its key.
async fn standing(scene: &Scene, unit: Uuid) -> Result<Vec<Uuid>, Failure> {
    Ok(scene.lane.keys.owned(scene.writer.wall(), unit, scene.secret).await?.iter().map(ValueId::tx).collect())
}

/// The signed act that erases `unit`'s secret, applied.
async fn erased(scene: &Scene, unit: Uuid) -> Result<(), Failure> {
    let body = erasure_body(unit, &[scene.secret])?;
    let _done = applied(scene.writer.apply(signed(&scene.world, &body, &Operation::Erase)?).await, "the erasure body asks")?;
    Ok(())
}

/// The scene's wall after a restart: its writer closed, and a new engine over the same record and key service that opens it. The
/// writer's first turn is over when it answers an order, so what a start retries is done.
async fn restarted(scene: &Scene) -> Result<(Walls, Writer), Failure> {
    let header = recorded(&scene.lane.walls, &scene.writer).await?;
    let _closed = scene.writer.close().await?;
    let walls = connect(&scene.lane.url, 16, Arc::clone(&scene.lane.keys)).await?;
    let writer = walls.open(&header, Clock::System).await?;
    let _held = writer.held().await?;
    Ok((walls, writer))
}

#[test]
fn atomic_an_erasure_the_key_service_refused_is_destroyed_from_the_record_after_a_restart() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (unit, made) = scene.started("fine").await?;
        refusing(scene.writer.wall())?;
        erased(&scene, unit).await?;
        same("the keys standing while the service refuses", &standing(&scene, unit).await?, &vec![made.transaction()])?;
        let header = recorded(&scene.lane.walls, &scene.writer).await?;
        let _closed = scene.writer.close().await?;
        // The service answers again only once the writer that held the erasure in memory is gone.
        answering(scene.writer.wall())?;
        same("the keys standing after the writer stopped", &standing(&scene, unit).await?, &vec![made.transaction()])?;
        let walls = connect(&scene.lane.url, 16, Arc::clone(&scene.lane.keys)).await?;
        let writer = walls.open(&header, Clock::System).await?;
        let _held = writer.held().await?;
        same("the keys standing after the restart", &standing(&scene, unit).await?, &Vec::new())
    })
}

#[test]
fn atomic_a_wall_restarted_while_the_service_still_refuses_opens_and_destroys_once_it_answers() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (unit, made) = scene.started("fine").await?;
        refusing(scene.writer.wall())?;
        erased(&scene, unit).await?;
        let (_walls, writer) = restarted(&scene).await?;
        same("the keys standing after a restart under a refusing service", &standing(&scene, unit).await?, &vec![made.transaction()])?;
        answering(scene.writer.wall())?;
        // An order answered ends the turn it came in; the next one is answered after the turn that destroys.
        let _first = writer.held().await?;
        let _second = writer.held().await?;
        same("the keys standing once the service answers", &standing(&scene, unit).await?, &Vec::new())
    })
}

#[test]
fn correct_a_value_stated_after_its_erasure_keeps_its_key_through_a_restart() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (unit, _made) = scene.started("fine").await?;
        erased(&scene, unit).await?;
        let again = applied(scene.send(scene.states(unit, text(scene.secret, "second words")?)?).await, "the secret is stated again")?;
        let (_walls, _writer) = restarted(&scene).await?;
        same("the keys standing after the restart", &standing(&scene, unit).await?, &vec![again.transaction()])
    })
}

/// The production key service names the owner of each key its database holds, and none once the key is destroyed or for another wall.
#[test]
fn isolated_the_key_database_names_the_owners_of_one_walls_standing_keys() -> Result<(), Failure> {
    let database = Database::create("erasure_restart")?;
    run(async {
        let store = KeyStore::connect(database.url(), 4).await?;
        store.migrate().await?;
        let (wall, other) = (id::issue(), id::issue());
        let (_key, _other_key) = (store.found(wall).await?, store.found(other).await?);
        let value = ValueId::fact(wall, id::issue(), id::issue(), id::issue());
        let wrap = store.wrap_key(wall).await?;
        let _sealed = wrap.seal(&value, b"secret")?;
        store.persist(&wrap).await?;
        same("the owners of the wall's keys", &store.standing(wall).await?, &BTreeSet::from([value.owner()]))?;
        same("the owners of the other wall's keys", &store.standing(other).await?, &BTreeSet::new())?;
        store.erase(wall, value).await?;
        same("the owners after the key is destroyed", &store.standing(wall).await?, &BTreeSet::new())
    })
}
