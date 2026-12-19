//! The production key service (ADR 0005, section 9, piece 1; design.md section 8, E4): the wall keys in a database of their own,
//! beside the record's, written once, destroyed by a new row, read on open. Bar 1's compile proof is the corpus of
//! tests/compile-proof (`KeyStore`'s fields are private, so a caller has no statement of its own to send it).

use crate::common::{Mounting as _, World, Walled, image, ok, recorded, run, shown, unsigned};
use engine::keys::{KeyService, KeyStore};
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;
use std::sync::Arc;
use base::id;

/// A database of its own on the server `DATABASE_URL` names, created and empty.
pub(crate) async fn database() -> Result<String, String> {
    let base = std::env::var("DATABASE_URL").map_err(shown)?;
    let (server, _database) = base.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
    let url = format!("{server}/{}", format!("eng_{}", id::issue()).replace('-', ""));
    Postgres::create_database(&url).await.map_err(shown)?;
    Ok(url)
}

/// The key service over the key database at `keys`, its steps applied.
pub(crate) async fn key_store(keys: &str) -> Result<Arc<KeyStore>, String> {
    let store = KeyStore::connect(keys, 4).await.map_err(shown)?;
    store.migrate().await.map_err(shown)?;
    Ok(Arc::new(store))
}

/// An engine over the record at `record` whose wall keys the key database at `keys` holds: what a restart makes again.
pub(crate) async fn engine(record: &str, keys: &str) -> Result<Arc<Walls>, String> {
    let service: Arc<dyn KeyService> = key_store(keys).await?;
    let walls = Walls::connect(record, 16, service, unsigned()).await.map_err(shown)?;
    walls.migrate().await.map_err(shown)?;
    Ok(Arc::new(walls))
}

/// A world's wall founded on `walls`, booted, its treasury started.
pub(crate) async fn booted(walls: &Arc<Walls>, world: &mut World) -> Result<Writer, String> {
    let writer = <World as Walled>::found_on(walls, world, Clock::System).await?;
    world.boot(&writer).await?;
    ok(writer.apply(world.opens_treasury()?).await, "the treasury is started")?;
    Ok(writer)
}

#[test]
fn immutable_a_wall_key_is_written_once_and_destroyed_once_by_a_new_row() -> Result<(), String> {
    run(async {
        let keys = key_store(&database().await?).await?;
        let wall = id::issue();
        let _made = keys.found(wall).await.map_err(shown)?;
        let unique = Refusal::state("23505").map_err(shown)?;
        match keys.found(wall).await {
            Err(Refusal::UniqueViolation(state)) if state == unique => {}
            other => return Err(format!("a wall's key written twice: want UniqueViolation(23505), got {other:?}")),
        }
        keys.destroy(wall).await.map_err(shown)?;
        match keys.destroy(wall).await {
            Err(Refusal::UniqueViolation(state)) if state == unique => Ok(()),
            other => Err(format!("a wall's key destroyed twice: want UniqueViolation(23505), got {other:?}")),
        }
    })
}

#[test]
fn deterministic_wall_keys_survive_a_restart_and_the_reopened_wall_acts() -> Result<(), String> {
    run(async {
        let (record, keys) = (database().await?, database().await?);
        let walls = engine(&record, &keys).await?;
        let mut world = World::mounting();
        let writer = booted(&walls, &mut world).await?;
        let header = recorded(&walls, &writer).await?;
        let before = image(&walls, &writer).await?;
        let _closed = writer.close().await.map_err(shown)?;
        drop(walls);
        // The restart: a new engine and a new key service, which holds no key in memory, over the same two databases.
        let again = engine(&record, &keys).await?;
        let reopened = again.open(&header, Clock::System).await.map_err(shown)?;
        let after = image(&again, &reopened).await?;
        if before != after {
            return Err(format!("the reopened wall reads other rows: before {before:?}, after {after:?}"));
        }
        let _unit = world.began(&reopened, World::sides(true, true), 5, "a unit started and given 5 after the restart").await?;
        Ok(())
    })
}

#[test]
fn enforced_a_wall_with_no_key_in_the_service_is_refused_wall_key_unavailable() -> Result<(), String> {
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
            other => return Err(format!("a wall whose key the service lacks: want WallKeyUnavailable (JG656), got {other:?}")),
        }
        // The key destroyed: an engine over the same key database refuses the wall too.
        key_store(&keys).await?.destroy(world.wall).await.map_err(shown)?;
        let _closed = writer.close().await.map_err(shown)?;
        match engine(&record, &keys).await?.open(&header, Clock::System).await {
            Err(Refusal::WallKeyUnavailable) => Ok(()),
            other => Err(format!("a wall whose key was destroyed: want WallKeyUnavailable (JG656), got {other:?}")),
        }
    })
}

#[test]
fn isolated_two_walls_keys_are_apart() -> Result<(), String> {
    run(async {
        let url = database().await?;
        let keys = key_store(&url).await?;
        let (a, b) = (id::issue(), id::issue());
        let (made_a, made_b) = (keys.found(a).await.map_err(shown)?, keys.found(b).await.map_err(shown)?);
        // Read back by a service with nothing in memory, each from its own row.
        let fresh = key_store(&url).await?;
        let (read_a, read_b) = (fresh.wall_key(a).await.map_err(shown)?, fresh.wall_key(b).await.map_err(shown)?);
        let leaf = [9_u8; 32];
        let tag = |key: &store::tag::WallKey| key.tag(&leaf).map_err(shown);
        if (read_a.wall(), read_b.wall()) != (a, b) {
            return Err(format!("the keys read back name walls {} and {}, not {a} and {b}", read_a.wall(), read_b.wall()));
        }
        if tag(&made_a)? != tag(&read_a)? || tag(&made_b)? != tag(&read_b)? {
            return Err(String::from("a key read back tags otherwise than the key made"));
        }
        if tag(&read_a)? == tag(&read_b)? {
            return Err(String::from("two walls' keys give one tag"));
        }
        // A row tagged under a's key does not hold under b's.
        match read_b.holds(&leaf, &tag(&read_a)?) {
            Err(store::tag::TagRefusal::Mismatch) => Ok(()),
            other => Err(format!("a's tag under b's key: want Mismatch, got {other:?}")),
        }
    })
}
