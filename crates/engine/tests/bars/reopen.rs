//! Reopening every founded wall after a restart (ADR 0005, section 9, piece 2): the walls are read from their founding acts, no
//! list of them is stored, and each reopens with its writer to the same rows and roots.

use crate::common::{Mounting as _, World, applied, image, rows, run, shown};
use crate::wall_keys::{booted, database, engine};
use action::operation::Operation;
use base::id::Uuid;
use engine::sealing::{BlockColumn, BlockRow};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use store::action::node::Column as ActNodeColumn;

/// The wall's blocks, each with the roots of what its commit wrote, sorted by their printed form.
async fn blocks(walls: &Walls, writer: &Writer) -> Result<Vec<String>, String> {
    let mut shown_rows: Vec<String> = rows::<BlockRow<base::mark::Read>>(walls, writer, BlockColumn::Table).await?.iter().map(|row| format!("{row:?}")).collect();
    shown_rows.sort();
    Ok(shown_rows)
}

/// The writer `reopen_all` gave for `wall`.
fn writer_of(reopened: &[engine::walls::Reopened], wall: Uuid) -> Result<&Writer, String> {
    let of_wall: Vec<&engine::walls::Reopened> = reopened.iter().filter(|done| done.wall() == wall).collect();
    let [one] = of_wall.as_slice() else {
        return Err(format!("want wall {wall} reopened once, got {reopened:?}"));
    };
    one.writer().map_err(shown)
}

#[test]
fn deterministic_every_founded_wall_reopens_after_a_restart_with_the_same_rows_and_roots() -> Result<(), String> {
    run(async {
        let (record, keys) = (database().await?, database().await?);
        let walls = engine(&record, &keys).await?;
        let (mut a, mut b) = (World::mounting(), World::mounting());
        let (writer_a, writer_b) = (booted(&walls, &mut a).await?, booted(&walls, &mut b).await?);
        let _given = a.began(&writer_a, World::sides(true, true), 5, "a unit of a given 5").await?;
        let before = [(image(&walls, &writer_a).await?, blocks(&walls, &writer_a).await?), (image(&walls, &writer_b).await?, blocks(&walls, &writer_b).await?)];
        let _closed_a = writer_a.close().await.map_err(shown)?;
        let _closed_b = writer_b.close().await.map_err(shown)?;
        drop(walls);
        let again = engine(&record, &keys).await?;
        let reopened = again.reopen_all(&Clock::System).await.map_err(shown)?;
        // Each world founds its project's wall and its own: four walls, each open.
        if reopened.len() != 4 || reopened.iter().any(|done| done.writer().is_err()) {
            return Err(format!("want four walls reopened, each with its writer, got {reopened:?}"));
        }
        let (again_a, again_b) = (writer_of(&reopened, a.wall)?, writer_of(&reopened, b.wall)?);
        let after = [(image(&again, again_a).await?, blocks(&again, again_a).await?), (image(&again, again_b).await?, blocks(&again, again_b).await?)];
        if before != after {
            return Err(format!("the reopened walls read other rows or roots: before {before:?}, after {after:?}"));
        }
        let _unit = a.began(again_a, World::sides(true, true), 5, "a's reopened writer acts").await?;
        let _unit = b.began(again_b, World::sides(true, true), 0, "b's reopened writer acts").await?;
        Ok(())
    })
}

#[test]
fn ssot_the_list_of_walls_equals_their_founding_acts_read_back() -> Result<(), String> {
    run(async {
        let (record, keys) = (database().await?, database().await?);
        let walls = engine(&record, &keys).await?;
        let (mut a, mut b) = (World::mounting(), World::mounting());
        let (writer_a, writer_b) = (booted(&walls, &mut a).await?, booted(&walls, &mut b).await?);
        let listed = walls.foundings().await.map_err(shown)?;
        let mut list: Vec<(Uuid, Uuid)> = listed.iter().map(|row| (row.wall(), row.transaction())).collect();
        list.sort();
        // Read back wall by wall, through each wall's own writer: its act nodes that called Found.
        let mut read_back: Vec<(Uuid, Uuid)> = Vec::new();
        let _closed_a = writer_a.close().await.map_err(shown)?;
        let _closed_b = writer_b.close().await.map_err(shown)?;
        let again = engine(&record, &keys).await?;
        for done in again.reopen_all(&Clock::System).await.map_err(shown)? {
            let writer = done.writer().map_err(shown)?;
            let nodes: Vec<action::node::Row<engine::cause::Cause, base::mark::Read>> = rows(&again, writer, ActNodeColumn::Table).await?;
            read_back.extend(nodes.iter().filter(|node| node.called() == action::operation::Called::One(Operation::Found)).map(|node| (node.wall(), node.transaction())));
        }
        read_back.sort();
        if list != read_back || list.len() != 4 {
            return Err(format!("the list {list:?} is not the four founding acts read back {read_back:?}"));
        }
        // The worlds' own founding acts are on the list, each with the transaction its founding was applied as.
        for world in [&a, &b] {
            let founding = (world.wall, applied(Ok(world.founded()?), "the founding act")?.transaction());
            if !list.contains(&founding) {
                return Err(format!("the founding act {founding:?} is not on the list {list:?}"));
            }
        }
        Ok(())
    })
}
