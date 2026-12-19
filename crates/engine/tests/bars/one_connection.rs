//! Two walls over one connection (defects row 127; design.md E6): every write and every read of a wall is a database transaction that
//! names that wall, and the name goes with the transaction, so a wall served next on the same connection reads and writes its own rows
//! and none of the other's. What each kind of transaction names inside the database is checked where it is made
//! (`engine::store::walled`).

use crate::common::{Mounting as _, World, lane_of, rows, run, shown};
use crate::wall_keys::booted;
use base::id::Uuid;
use base::mark::Read;
use engine::walls::Walls;
use engine::writer::Writer;
use record::start::Start;
use std::collections::BTreeSet;
use store::record::start::StartColumn;

/// The units the wall `by` serves holds, every row of it that wall's own, as many as the count of the same rows says.
async fn units(what: &str, walls: &Walls, by: &Writer) -> Result<BTreeSet<Uuid>, String> {
    let held: Vec<Start<Read>> = rows(walls, by, StartColumn::Table).await?;
    if let Some(strange) = held.iter().find(|unit| unit.wall() != by.wall()) {
        return Err(format!("{what}: the wall {} read a unit of the wall {}", by.wall(), strange.wall()));
    }
    let counted = walls.count::<Start<Read>>(by, &engine::read::Read::<Start<Read>>::of().map_err(shown)?).await.map_err(shown)?;
    if i64::try_from(held.len()).map_err(shown)? != counted {
        return Err(format!("{what}: {} units read and {counted} counted", held.len()));
    }
    Ok(held.iter().map(Start::unit).collect())
}

#[test]
fn isolated_writes_and_reads_of_two_walls_over_one_connection_do_not_mix() -> Result<(), String> {
    run(async {
        let lane = lane_of(1).await?;
        let (mut a, mut b) = (World::mounting(), World::mounting());
        let (writer_a, writer_b) = (booted(&lane.walls, &mut a).await?, booted(&lane.walls, &mut b).await?);
        let (mut want_a, mut want_b) = (units("a, booted", &lane.walls, &writer_a).await?, units("b, booted", &lane.walls, &writer_b).await?);
        for round in 0..5 {
            let _new = want_a.insert(a.began(&writer_a, World::sides(true, true), 0, "a starts a unit").await?);
            let read = units(&format!("round {round}, b after a's write"), &lane.walls, &writer_b).await?;
            if read != want_b {
                return Err(format!("round {round}: b's units are {read:?} after a write of a, not {want_b:?}"));
            }
            let _new = want_b.insert(b.began(&writer_b, World::sides(true, true), 0, "b starts a unit").await?);
            let read = units(&format!("round {round}, a after b's write"), &lane.walls, &writer_a).await?;
            if read != want_a {
                return Err(format!("round {round}: a's units are {read:?} after a write of b, not {want_a:?}"));
            }
        }
        if want_a.is_disjoint(&want_b) { Ok(()) } else { Err(String::from("the two walls hold one unit")) }
    })
}
