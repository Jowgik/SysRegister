//! The production key service (ADR 0005, section 9, piece 1; design.md section 8, E4): the wall keys in a database of their own,
//! beside the record's, written once, destroyed by a new row, read on open. Bar 1's compile proof is the corpus of
//! tests/compile-proof (`KeyStore`'s fields are private, so a caller has no statement of its own to send it).

use crate::common::{Failure, Mounting as _, World, Walled, image, ok, recorded, run, unsigned};
use engine::keys::{KeyService, KeyStore};
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;
use std::sync::Arc;
use base::id;

/// A database of its own on the server `DATABASE_URL` names, created and empty.
pub(crate) async fn database() -> Result<String, Failure> {
    let base = std::env::var("DATABASE_URL").map_err(|why| Failure::variable("DATABASE_URL", why))?;
    let (server, _database) = base.rsplit_once('/').ok_or_else(|| Failure::missing("database name", "DATABASE_URL"))?;
    let url = format!("{server}/{}", format!("eng_{}", id::issue()).replace('-', ""));
    Postgres::create_database(&url).await?;
    Ok(url)
}

/// The key service over the key database at `keys`, its steps applied.
pub(crate) async fn key_store(keys: &str) -> Result<Arc<KeyStore>, Failure> {
    let store = KeyStore::connect(keys, 4).await?;
    store.migrate().await?;
    Ok(Arc::new(store))
}

/// An engine over the record at `record` whose wall keys the key database at `keys` holds: what a restart makes again.
pub(crate) async fn engine(record: &str, keys: &str) -> Result<Arc<Walls>, Failure> {
    let service: Arc<dyn KeyService> = key_store(keys).await?;
    let walls = Walls::connect(record, 16, service, unsigned()).await?;
    walls.migrate().await?;
    Ok(Arc::new(walls))
}

/// A world's wall founded on `walls`, booted, its treasury started.
pub(crate) async fn booted(walls: &Arc<Walls>, world: &mut World) -> Result<Writer, Failure> {
    let writer = <World as Walled>::found_on(walls, world, Clock::System).await?;
    world.boot(&writer).await?;
    ok(writer.apply(world.opens_treasury()?).await, "the treasury is started")?;
    Ok(writer)
}

#[test]
fn immutable_a_wall_key_is_written_once_and_destroyed_once_by_a_new_row() -> Result<(), Failure> {
    run(async {
        let keys = key_store(&database().await?).await?;
        let wall = id::issue();
        let _made = keys.found(wall).await?;
        let unique = Refusal::state("23505")?;
        match keys.found(wall).await {
            Err(Refusal::UniqueViolation(state)) if state == unique => {}
            other => return Err(Failure::unrefused(&Refusal::UniqueViolation(unique), &other).within("a wall's key written twice")),
        }
        keys.destroy(wall).await?;
        match keys.destroy(wall).await {
            Err(Refusal::UniqueViolation(state)) if state == unique => Ok(()),
            other => Err(Failure::unrefused(&Refusal::UniqueViolation(unique), &other).within("a wall's key destroyed twice")),
        }
    })
}

#[test]
fn deterministic_wall_keys_survive_a_restart_and_the_reopened_wall_acts() -> Result<(), Failure> {
    run(async {
        let (record, keys) = (database().await?, database().await?);
        let walls = engine(&record, &keys).await?;
        let mut world = World::mounting();
        let writer = booted(&walls, &mut world).await?;
        let header = recorded(&walls, &writer).await?;
        let before = image(&walls, &writer).await?;
        let _closed = writer.close().await?;
        drop(walls);
        // The restart: a new engine and a new key service, which holds no key in memory, over the same two databases.
        let again = engine(&record, &keys).await?;
        let reopened = again.open(&header, Clock::System).await?;
        let after = image(&again, &reopened).await?;
        if before != after {
            return Err(Failure::unequal("the rows the reopened wall reads", &before, &after));
        }
        let _unit = world.began(&reopened, World::sides(true, true), 5, "a unit started and given 5 after the restart").await?;
        Ok(())
    })
}

#[test]
fn enforced_a_wall_with_no_key_in_the_service_is_refused_wall_key_unavailable() -> Result<(), Failure> {
    run(async {
        let (record, keys) = (database().await?, database().await?);
        let walls = engine(&record, &keys).await?;
        let mut world = World::mounting();
        let writer = booted(&walls, &mut world).await?;
        let header = recorded(&walls, &writer).await?;
        // An engine whose key database holds no key of the wall.
        let elsewhere = engine(&record, &database().await?).await?;
        match elsewhere.open(&header, Clock::System).await {
            Err(Refusal::WallKeyUnavailable) => {}
            other => return Err(Failure::unrefused(&Refusal::WallKeyUnavailable, &other).within("a wall whose key the service lacks")),
        }
        // The key destroyed: an engine over the same key database refuses the wall too.
        key_store(&keys).await?.destroy(world.wall).await?;
        let _closed = writer.close().await?;
        match engine(&record, &keys).await?.open(&header, Clock::System).await {
            Err(Refusal::WallKeyUnavailable) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::WallKeyUnavailable, &other).within("a wall whose key was destroyed")),
        }
    })
}

#[test]
fn isolated_two_walls_keys_are_apart() -> Result<(), Failure> {
    run(async {
        let url = database().await?;
        let keys = key_store(&url).await?;
        let (a, b) = (id::issue(), id::issue());
        let (made_a, made_b) = (keys.found(a).await?, keys.found(b).await?);
        // Read back by a service with nothing in memory, each from its own row.
        let fresh = key_store(&url).await?;
        let (read_a, read_b) = (fresh.wall_key(a).await?, fresh.wall_key(b).await?);
        let leaf = [9_u8; 32];
        let tag = |key: &store::tag::WallKey| key.tag(&leaf).map_err(Refusal::from);
        if (read_a.wall(), read_b.wall()) != (a, b) {
            return Err(Failure::unequal("the walls the keys read back name", &(a, b), &(read_a.wall(), read_b.wall())));
        }
        if tag(&made_a)? != tag(&read_a)? || tag(&made_b)? != tag(&read_b)? {
            return Err(Failure::unequal("the tags of the keys read back, those of the keys made", &(tag(&made_a)?, tag(&made_b)?), &(tag(&read_a)?, tag(&read_b)?)));
        }
        if tag(&read_a)? == tag(&read_b)? {
            return Err(Failure::unequal("the tags of two walls' keys", "two tags", &tag(&read_a)?));
        }
        // A row tagged under a's key does not hold under b's.
        match read_b.holds(&leaf, &tag(&read_a)?) {
            Err(store::tag::TagRefusal::Mismatch) => Ok(()),
            other => Err(Failure::unequal("a's tag under b's key", &store::tag::TagRefusal::Mismatch, &other)),
        }
    })
}
