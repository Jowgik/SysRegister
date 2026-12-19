//! Adversarial (2026-11-14), door 1, the third part: the stored rows held to their tags and to the seal together (design.md E4,
//! E5, section 11). The attacker holds the master login. A test passes when the verifier names the change or the engine holds
//! out what it touches, and fails when the change is taken silently.

use crate::common::{Mounting as _, Lane, World, ok, one, recorded, rows, run, shown, two_walls, unsigned};
use crate::tamper::{Attacker, Landed, place};
use base::fact::FactValue;
use base::id::{self, Uuid};
use engine::bind::Param;
use engine::command::{Command, FactAsk};
use engine::declaration::fact::StatedLimits;
use engine::outcome::Outcome;
use engine::read::Read;
use engine::refusal::Refusal;
use engine::sealing::{BlockColumn, BlockRow};
use engine::wall_path::{PathColumn as WallPathColumn, PathRow as WallPathRow};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use base::id as attribute;
use record::fact::{FactRow, Stance};
use record::state::VersionRow;
use sea_query::{ColumnDef, Condition, Expr, ExprTrait, PostgresQueryBuilder, Query, Table, Value};
use seal::publish::Publication;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use store::record::fact::FactColumn;
use store::record::state::VersionColumn;
use store::stored::{Cell, Kind, RowColumn, Stored};
use store::trigger::key::{EndColumn, KeyColumn};
use trigger::key::{KeyEndRow, KeyNamed, KeyRow, OriginKey};
use trigger::refusal::Refusal as TriggerRefusal;
use seal::verify::Finding;

/// A statement run outside the engine as the master login; how many rows it touched.
async fn outside(url: &str, sql: String, values: Vec<Value>) -> Result<u64, String> {
    let pool = PgPoolOptions::new().max_connections(1).connect(url).await.map_err(shown)?;
    let mut query = sqlx::query(&sql);
    for value in values {
        query = Param::of(value).map_err(shown)?.bind(query);
    }
    Ok(query.execute(&pool).await.map_err(shown)?.rows_affected())
}


/// The row of `cells` given `tag`; its content is left as it is.
async fn retag<S: Stored>(url: &str, cells: &[Cell], tag: &Cell) -> Result<(), String> {
    let table = S::table().get_table_name().cloned().ok_or_else(|| String::from("a unit with no table"))?;
    let mut condition = Condition::all();
    for (column, cell) in S::columns().into_iter().zip(cells) {
        condition = match cell {
            Cell::Absent(_) => condition.add(Expr::col(column).is_null()),
            Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) => {
                condition.add(Expr::col(column).eq(Expr::val(cell.clone().value())))
            }
        };
    }
    let (sql, values) = Query::update().table(table).value(RowColumn::Tag, Expr::val(tag.clone().value())).cond_where(condition).build(PostgresQueryBuilder);
    match outside(url, sql, values.0).await? {
        1 => Ok(()),
        touched => Err(format!("the new tag touched {touched} rows, not one")),
    }
}

/// What the verifier names of the wall `writer` serves, against nothing published.
async fn verified(lane: &Lane, writer: &Writer) -> Result<Vec<Finding<engine::refusal::Refusal>>, String> {
    Ok(lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)?.findings().to_vec())
}

/// A second engine over the database of `lane`, as a restart is, and what opening the wall gave it.
async fn restarted(lane: &Lane, writer: &Writer) -> Result<(Walls, Result<Writer, Refusal>), String> {
    let header = recorded(&lane.walls, writer).await?;
    let keys: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
    let second = Walls::connect(&lane.url, 4, keys, unsigned()).await.map_err(shown)?;
    let opened = second.open(&header, Clock::System).await;
    Ok((second, opened))
}

/// An origin key of the world's origin and agent with the id and secret given.
fn key_of(world: &World, key: Uuid, secret: &[u8]) -> Result<OriginKey, String> {
    OriginKey::new(
        |which| match which {
            KeyNamed::Origin => world.origin,
            KeyNamed::Id => key,
            KeyNamed::Agent => world.agent,
        },
        secret,
    )
    .map_err(shown)
}

/// A command that starts a unit, signed under `key`.
fn signed_by(world: &World, key: OriginKey) -> Result<Command, String> {
    Ok(Command::new(world.received_with(key)?, String::from("start under a chosen key"), Vec::new()).map_err(shown)?.starting(world.valued_starting(World::sides(true, true))?))
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

#[test]
fn enforced_an_ended_origin_key_whose_end_row_carries_another_rows_tag_proves_nothing_after_a_restart() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let secret = secret();
        let (second, third) = (id::issue(), id::issue());
        for key in [second, third] {
            ok(writer.apply(world.command("begins a key", Vec::new())?.beginning_key(key_of(&world, key, &secret)?.public())).await, "a key begun")?;
        }
        for key in [second, third] {
            ok(writer.apply(world.command("ends a key", Vec::new())?.ending_key(key)).await, "a key ended")?;
        }
        match writer.apply(signed_by(&world, key_of(&world, second, &secret)?)?).await {
            Ok(Outcome::Unproven(TriggerRefusal::KeyEnded)) => {}
            other => return Err(format!("the good case, an ended key: want Unproven(KeyEnded), got {other:?}")),
        }
        let ends: Vec<KeyEndRow<base::mark::Read>> = rows(&lane.walls, &writer, EndColumn::Table).await?;
        let end_of = |key: Uuid| ends.iter().find(|row| row.key() == key).ok_or_else(|| String::from("a key with no end row")).and_then(|row| row.cells().map_err(shown));
        let (target, donor) = (end_of(second)?, end_of(third)?);
        let attacker = Attacker::connect(&lane.url).await?;
        retag::<KeyEndRow>(&lane.url, &target, &attacker.tag_of::<KeyEndRow>(&donor).await?).await?;
        match lane.walls.select::<KeyEndRow<base::mark::Read>>(&writer, &Read::<KeyEndRow<base::mark::Read>>::of().map_err(shown)?).await {
            Err(Refusal::RowTagFailed) => {}
            other => return Err(format!("the attack did not land: the end rows read as {other:?}")),
        }
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        let Ok(reopened) = opened else { return Ok(()) };
        let held = reopened.held().await.map_err(shown)?;
        match reopened.apply(signed_by(&world, key_of(&world, second, &secret)?)?).await {
            Ok(Outcome::Applied(done)) if findings.is_empty() && held.is_empty() => Err(format!(
                "FAULT: an ended origin key proved a command after its end row took another row's tag: applied {}, nothing named, nothing held out",
                done.transaction()
            )),
            _named_or_refused => Ok(()),
        }
    })
}

#[test]
fn audited_a_row_tag_set_to_null_is_named_or_holds_out_its_unit_and_the_wall_still_opens() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&a)?).await, "a is started")?;
        ok(writer.apply(world.change(a.unit(), 100)?).await, "a holds 100")?;
        let versions: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, &writer, VersionColumn::Table).await?;
        let last = versions.iter().filter(|row| row.unit() == a.unit()).max_by_key(|row| row.version()).ok_or_else(|| String::from("a has no version"))?;
        let lifted = Table::alter().table(VersionColumn::Table).modify_column(ColumnDef::new(RowColumn::Tag).null().to_owned()).build(PostgresQueryBuilder);
        let _schema = outside(&lane.url, lifted, Vec::new()).await?;
        retag::<VersionRow>(&lane.url, &last.cells().map_err(shown)?, &Cell::Absent(Kind::Bytes)).await?;
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        let held = match &opened {
            Ok(reopened) => reopened.held().await.map_err(shown)?,
            Err(_refused) => Vec::new(),
        };
        if !findings.is_empty() || held.iter().any(|unit| unit.unit() == a.unit()) {
            Ok(())
        } else {
            Err(format!(
                "FAULT: a version row whose tag is NULL: the verifier named nothing, and the restart gave {:?} with {held:?} held out",
                opened.as_ref().map(|_writer| "a writer")
            ))
        }
    })
}

#[test]
fn deterministic_a_versions_facts_put_back_in_another_order_leave_the_wall_whole_stored() -> Result<(), String> {
    run(async {
        let number = attribute::issue();
        let mut world = World::mounting().with_nodes().describes(vec![(number, StatedLimits::number(1, 10))]);
        let (lane, writer) = one(&mut world).await?;
        let two = world.valued_starting(World::sides(true, true))?.stating(FactAsk::new(number, FactValue::number(3), Stance::Assert));
        ok(writer.apply(world.starts(&two)?).await, "a unit of two facts")?;
        if !verified(&lane, &writer).await?.is_empty() {
            return Err(String::from("the wall is not clean before the attack"));
        }
        let own = |held: Vec<FactRow<base::mark::Read>>| -> Result<Vec<Vec<Cell>>, String> { held.iter().filter(|row| row.unit() == two.unit()).map(|row| row.cells().map_err(shown)).collect() };
        let before = own(rows(&lane.walls, &writer, FactColumn::Table).await?)?;
        if before.len() < 2 {
            return Err(format!("the unit has {} fact rows, two are needed", before.len()));
        }
        let attacker = Attacker::connect(&lane.url).await?;
        let mut taken = Vec::new();
        for cells in &before {
            let tag = attacker.tag_of::<FactRow>(cells).await?;
            if attacker.remove::<FactRow>(cells).await? != Landed::Accepted {
                return Err(String::from("a fact row could not be taken out"));
            }
            taken.push((cells.clone(), tag));
        }
        for (cells, tag) in taken.iter().rev() {
            if attacker.insert::<FactRow>(cells, tag).await? != Landed::Accepted {
                return Err(String::from("a fact row could not be put back"));
            }
        }
        if own(rows(&lane.walls, &writer, FactColumn::Table).await?)? == before {
            return Err(String::from("the store gave the rows back in the order they were written: the attack did not land"));
        }
        let findings = verified(&lane, &writer).await?;
        if findings.is_empty() { Ok(()) } else { Err(format!("FAULT: a version's facts put back in another order, nothing changed, were named: {findings:?}")) }
    })
}

#[test]
fn audited_a_wall_root_node_under_no_commit_of_its_wall_is_named() -> Result<(), String> {
    run(async {
        let (_world, other, lane, here, there) = two_walls().await?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.drop_every_constraint().await? == 0 {
            return Err(String::from("the schema holds no constraint to drop"));
        }
        let held: Vec<WallPathRow<base::mark::Read>> = rows(&lane.walls, &here, WallPathColumn::Table).await?;
        let cells = held.first().ok_or_else(|| String::from("the wall stored no path"))?.cells().map_err(shown)?;
        let donor = attacker.tag_of::<WallPathRow>(&cells).await?;
        let mut moved = cells.clone();
        *moved.get_mut(place::<WallPathRow>(WallPathColumn::Wall)?).ok_or_else(|| String::from("a cell short"))? = Cell::Id(other.wall);
        let mut stray = cells.clone();
        *stray.get_mut(place::<WallPathRow>(WallPathColumn::Tx)?).ok_or_else(|| String::from("a cell short"))? = Cell::Id(id::issue());
        let mut faults = Vec::new();
        for (copy, judged, what) in [(&moved, &there, "a node copied into another wall"), (&stray, &here, "a node under a transaction of no commit"), (&cells, &here, "a node added again exactly")] {
            if attacker.insert::<WallPathRow>(copy, &donor).await? != Landed::Accepted {
                return Err(format!("{what}: refused with no constraint left"));
            }
            if verified(&lane, judged).await?.is_empty() {
                faults.push(what);
            }
            if copy != &cells && attacker.remove::<WallPathRow>(copy).await? != Landed::Accepted {
                return Err(format!("{what}: the copy could not be removed"));
            }
        }
        if faults.is_empty() { Ok(()) } else { Err(format!("FAULT: wall root nodes the verifier did not name: {faults:?}")) }
    })
}

#[test]
fn audited_a_seal_block_that_carries_another_blocks_tag_is_named_or_holds_out_its_commit() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&a)?).await, "a is started")?;
        ok(writer.apply(world.change(a.unit(), 100)?).await, "a holds 100")?;
        let blocks: Vec<BlockRow<base::mark::Read>> = rows(&lane.walls, &writer, BlockColumn::Table).await?;
        let cells_at = |sequence: i64| blocks.iter().find(|block| block.sequence() == sequence).ok_or_else(|| format!("no block {sequence}")).and_then(|block| block.cells().map_err(shown));
        // The last two blocks of the wall, wherever the boot's own commits put them.
        let last = i64::try_from(blocks.len()).map_err(shown)?;
        let (target, donor) = (cells_at(last.saturating_sub(1))?, cells_at(last)?);
        let attacker = Attacker::connect(&lane.url).await?;
        retag::<BlockRow>(&lane.url, &target, &attacker.tag_of::<BlockRow>(&donor).await?).await?;
        match lane.walls.select::<BlockRow<base::mark::Read>>(&writer, &Read::<BlockRow<base::mark::Read>>::of().map_err(shown)?).await {
            Err(Refusal::RowTagFailed) => {}
            other => return Err(format!("the attack did not land: the blocks read as {other:?}")),
        }
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        let held = match &opened {
            Ok(reopened) => reopened.held().await.map_err(shown)?,
            Err(_refused) => Vec::new(),
        };
        if !findings.is_empty() || !held.is_empty() || opened.is_err() {
            Ok(())
        } else {
            Err(String::from("FAULT: the block before the last carries the last block's tag; the verifier named nothing and the restarted wall holds nothing out"))
        }
    })
}

#[test]
fn audited_an_origin_key_row_that_carries_another_rows_tag_is_named_or_holds_out_its_act() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let second = id::issue();
        ok(writer.apply(world.command("begins a key", Vec::new())?.beginning_key(key_of(&world, second, &secret())?.public())).await, "a second key")?;
        let keys: Vec<KeyRow<base::mark::Read>> = rows(&lane.walls, &writer, KeyColumn::Table).await?;
        let place = place::<KeyRow>(KeyColumn::Id)?;
        let cells_of = |key: Uuid| -> Result<Vec<Cell>, String> {
            for row in &keys {
                let cells = row.cells().map_err(shown)?;
                if cells.get(place) == Some(&Cell::Id(key)) {
                    return Ok(cells);
                }
            }
            Err(String::from("a key with no row"))
        };
        let (target, donor) = (cells_of(world.key)?, cells_of(second)?);
        let attacker = Attacker::connect(&lane.url).await?;
        retag::<KeyRow>(&lane.url, &target, &attacker.tag_of::<KeyRow>(&donor).await?).await?;
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        let Ok(reopened) = opened else { return Ok(()) };
        let held = reopened.held().await.map_err(shown)?;
        let answer = reopened.apply(world.starts(&world.valued_starting(World::sides(true, true))?)?).await;
        if findings.is_empty() && held.is_empty() {
            Err(format!("FAULT: the first origin key row carries another row's tag; nothing named, nothing held out, and its key's command was answered {answer:?}"))
        } else {
            Ok(())
        }
    })
}

#[test]
fn audited_an_origin_key_row_added_around_the_engine_is_named_and_proves_nothing() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let keys: Vec<KeyRow<base::mark::Read>> = rows(&lane.walls, &writer, KeyColumn::Table).await?;
        let own = keys.first().ok_or_else(|| String::from("the wall holds no key"))?.cells().map_err(shown)?;
        let forged_id = id::issue();
        let mut forged = own.clone();
        *forged.get_mut(place::<KeyRow>(KeyColumn::Id)?).ok_or_else(|| String::from("a cell short"))? = Cell::Id(forged_id);
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.insert::<KeyRow>(&forged, &attacker.tag_of::<KeyRow>(&own).await?).await? != Landed::Accepted {
            return Ok(());
        }
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        let Ok(reopened) = opened else { return Ok(()) };
        match reopened.apply(signed_by(&world, key_of(&world, forged_id, &world.secret)?)?).await {
            Ok(Outcome::Applied(done)) => Err(format!("FAULT: a key row added around the engine proved a command: {}", done.transaction())),
            _refused if findings.is_empty() => Err(String::from("FAULT: a key row added around the engine is named by nothing")),
            _refused => Ok(()),
        }
    })
}
