//! The one list of the walls (defects row 127; founder, 2026-12-17: "Do A. we will eventually run load tests"): a restart and the sealer
//! take the walls from the key service, every wall it issued a key for, and read each wall's founding act on its own, so no read of the
//! record spans walls. A wall the service issued that this database's record does not hold is no wall of this database, whatever became
//! of its key.

use crate::common::{World, run, shown};
use crate::wall_keys::{booted, database, engine, key_store};
use base::id::{self, Uuid};
use engine::keys::KeyService;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::Clock;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Every wall `walls` reopens, with whether it opened: each wall once.
async fn reopened(walls: &Walls) -> Result<BTreeMap<Uuid, Result<(), Refusal>>, String> {
    let mut came = BTreeMap::new();
    for done in walls.reopen_all(&Clock::System).await.map_err(shown)? {
        if came.insert(done.wall(), done.writer().map(|_writer| ()).map_err(Clone::clone)).is_some() {
            return Err(format!("wall {} was reopened twice", done.wall()));
        }
    }
    Ok(came)
}

/// The walls `service` lists are `want`, no more and no fewer.
async fn lists(what: &str, service: &dyn KeyService, want: &BTreeSet<Uuid>) -> Result<(), String> {
    let listed = service.issued().await.map_err(shown)?;
    if listed == *want { Ok(()) } else { Err(format!("{what}: want the walls {want:?}, got {listed:?}")) }
}

#[test]
fn ssot_a_key_service_lists_every_wall_it_issued_a_key_for() -> Result<(), String> {
    run(async {
        let stored = key_store(&database().await?).await?;
        let memory = engine::keys::empty();
        lists("a key database with no key", stored.as_ref(), &BTreeSet::new()).await?;
        lists("a memory service with no key", memory.as_ref(), &BTreeSet::new()).await?;
        let walls = BTreeSet::from([id::issue(), id::issue(), id::issue()]);
        for wall in &walls {
            let _stored = stored.found(*wall).await.map_err(shown)?;
            let _memory = memory.found(*wall).await.map_err(shown)?;
        }
        lists("a key database with three keys", stored.as_ref(), &walls).await?;
        lists("a memory service with three keys", memory.as_ref(), &walls).await?;
        // A destroyed key leaves its wall on the list: a founded wall whose key is gone is named with its refusal, never passed over.
        let gone = walls.iter().next().ok_or_else(|| String::from("no wall was issued"))?;
        stored.destroy(*gone).await.map_err(shown)?;
        lists("a key database with one key destroyed", stored.as_ref(), &walls).await
    })
}

#[test]
fn isolated_a_wall_of_another_database_is_not_reopened_whatever_became_of_its_key() -> Result<(), String> {
    run(async {
        // One key service over two records, as a product's sandbox and live databases have.
        let (own, other, keys) = (database().await?, database().await?, database().await?);
        let (own_walls, other_walls) = (engine(&own, &keys).await?, engine(&other, &keys).await?);
        let (mut a, mut b) = (World::mounting(), World::mounting());
        let (writer_a, writer_b) = (booted(&own_walls, &mut a).await?, booted(&other_walls, &mut b).await?);
        let _closed_a = writer_a.close().await.map_err(shown)?;
        let _closed_b = writer_b.close().await.map_err(shown)?;
        // The other record's wall loses its key: it is that record's unreadable wall and no wall of this one.
        key_store(&keys).await?.destroy(b.wall).await.map_err(shown)?;
        let here = reopened(engine(&own, &keys).await?.as_ref()).await?;
        let want = BTreeMap::from([(a.project, Ok(())), (a.wall, Ok(()))]);
        if here != want {
            return Err(format!("the first record: want {want:?}, got {here:?}"));
        }
        let there = reopened(engine(&other, &keys).await?.as_ref()).await?;
        let want = BTreeMap::from([(b.project, Ok(())), (b.wall, Err(Refusal::WallKeyUnavailable))]);
        if there == want { Ok(()) } else { Err(format!("the second record: want {want:?}, got {there:?}")) }
    })
}

#[test]
fn correct_a_wall_issued_and_never_founded_is_not_a_founded_wall() -> Result<(), String> {
    run(async {
        let (record, keys) = (database().await?, database().await?);
        let walls: Arc<Walls> = engine(&record, &keys).await?;
        let issued = walls.foundation(Clock::System).await.map_err(shown)?.wall();
        let mut world = World::mounting();
        let writer = booted(&walls, &mut world).await?;
        let _closed = writer.close().await.map_err(shown)?;
        lists("the key service", key_store(&keys).await?.as_ref(), &BTreeSet::from([issued, world.project, world.wall])).await?;
        let again = engine(&record, &keys).await?;
        let founded: BTreeSet<Uuid> = again.foundings().await.map_err(shown)?.iter().map(action::node::Row::wall).collect();
        let want = BTreeSet::from([world.project, world.wall]);
        if founded != want {
            return Err(format!("the founding acts: want the walls {want:?}, got {founded:?}"));
        }
        let came: BTreeSet<Uuid> = reopened(again.as_ref()).await?.into_keys().collect();
        if came == want { Ok(()) } else { Err(format!("the reopened walls: want {want:?}, got {came:?}")) }
    })
}
