//! Adversarial (2026-11-14), door 1, the third part: the stored rows held to their tags and to the seal together (design.md E4,
//! E5, section 11). The attacker holds the master login. A test passes when the verifier names the change or the engine holds
//! out what it touches, and fails when the change is taken silently.

use crate::common::{Mounting as _, Lane, World, ok, one, recorded, rows, run, two_walls, unsigned};
use crate::tamper::{Attacker, Landed, place};
use support::failure::Failure;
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
async fn outside(url: &str, sql: String, values: Vec<Value>) -> Result<u64, Failure> {
    let pool = PgPoolOptions::new().max_connections(1).connect(url).await?;
    let mut query = sqlx::query(engine::store::Prepared::checked(sql));
    for value in values {
        query = Param::of(value)?.bind(query);
    }
    Ok(query.execute(&pool).await?.rows_affected())
}


/// The row of `cells` given `tag`; its content is left as it is.
async fn retag<S: Stored>(url: &str, cells: &[Cell], tag: &Cell) -> Result<(), Failure> {
    let table = S::table().get_table_name().cloned().ok_or_else(|| Failure::missing("name of the unit's table", "its create statement"))?;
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
        touched => Err(Failure::unequal("the rows the new tag touched", &1_i32, &touched)),
    }
}

/// What the verifier names of the wall `writer` serves, against nothing published.
async fn verified(lane: &Lane, writer: &Writer) -> Result<Vec<Finding<Refusal>>, Failure> {
    Ok(lane.walls.verify(writer, &Publication::Nothing).await?.findings().to_vec())
}

/// A second engine over the database of `lane`, as a restart is, and what opening the wall gave it.
async fn restarted(lane: &Lane, writer: &Writer) -> Result<(Walls, Result<Writer, Refusal>), Failure> {
    let header = recorded(&lane.walls, writer).await?;
    let keys: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
    let second = Walls::connect(&lane.url, 4, keys, unsigned()).await?;
    let opened = second.open(&header, Clock::System).await;
    Ok((second, opened))
}

/// An origin key of the world's origin and agent with the id and secret given.
fn key_of(world: &World, key: Uuid, secret: &[u8]) -> Result<OriginKey, Failure> {
    Ok(OriginKey::new(
        |which| match which {
            KeyNamed::Origin => world.origin,
            KeyNamed::Id => key,
            KeyNamed::Agent => world.agent,
        },
        secret,
    )?)
}

/// A command that starts a unit, signed under `key`.
fn signed_by(world: &World, key: OriginKey) -> Result<Command, Failure> {
    Ok(Command::new(world.received_with(key)?, String::from("start under a chosen key"), Vec::new())?.starting(world.valued_starting(World::sides(true, true))?))
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

#[test]
fn enforced_an_ended_origin_key_whose_end_row_carries_another_rows_tag_proves_nothing_after_a_restart() -> Result<(), Failure> {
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
            other => return Err(Failure::unrefused(&TriggerRefusal::KeyEnded, &other)),
        }
        let ends: Vec<KeyEndRow<base::mark::Read>> = rows(&lane.walls, &writer, EndColumn::Table).await?;
        let end_of = |key: Uuid| ends.iter().find(|row| row.key() == key).ok_or_else(|| Failure::missing("end row of this key", &key)).and_then(|row| Ok(row.cells()?));
        let (target, donor) = (end_of(second)?, end_of(third)?);
        let attacker = Attacker::connect(&lane.url).await?;
        retag::<KeyEndRow>(&lane.url, &target, &attacker.tag_of::<KeyEndRow>(&donor).await?).await?;
        match lane.walls.select::<KeyEndRow<base::mark::Read>>(&writer, &Read::<KeyEndRow<base::mark::Read>>::of()?).await {
            Err(Refusal::RowTagFailed) => {}
            other => return Err(Failure::unrefused(&Refusal::RowTagFailed, &other).within("the attack on the end rows")),
        }
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        match opened {
            // A wall that does not open proves nothing under the ended key.
            Err(_unopened) => Ok(()),
            Ok(reopened) => {
                let held = reopened.held().await?;
                match reopened.apply(signed_by(&world, key_of(&world, second, &secret)?)?).await {
                    Ok(Outcome::Applied(done)) if findings.is_empty() && held.is_empty() => {
                        Err(Failure::unequal("FAULT: a command under an ended origin key whose end row took another row's tag, nothing named and nothing held out", &"not Applied", &done))
                    }
                    _named_or_refused => Ok(()),
                }
            }
        }
    })
}

#[test]
fn audited_a_row_tag_set_to_null_is_named_or_holds_out_its_unit_and_the_wall_still_opens() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&a)?).await, "a is started")?;
        ok(writer.apply(world.change(a.unit(), 100)?).await, "a holds 100")?;
        let versions: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, &writer, VersionColumn::Table).await?;
        let last = versions.iter().filter(|row| row.unit() == a.unit()).max_by_key(|row| row.version()).ok_or_else(|| Failure::missing("version of this unit", &a.unit()))?;
        let lifted = Table::alter().table(VersionColumn::Table).modify_column(ColumnDef::new(RowColumn::Tag).null().to_owned()).build(PostgresQueryBuilder);
        let _schema = outside(&lane.url, lifted, Vec::new()).await?;
        retag::<VersionRow>(&lane.url, &last.cells()?, &Cell::Absent(Kind::Bytes)).await?;
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        let held = match &opened {
            Ok(reopened) => reopened.held().await?,
            Err(_refused) => Vec::new(),
        };
        if !findings.is_empty() || held.iter().any(|unit| unit.unit() == a.unit()) {
            Ok(())
        } else {
            Err(Failure::unequal("FAULT: a version row whose tag is NULL", &"named by the verifier, or its unit held out", &(opened.as_ref().map(|_writer| "a writer"), &held)))
        }
    })
}

#[test]
fn deterministic_a_versions_facts_put_back_in_another_order_leave_the_wall_whole_stored() -> Result<(), Failure> {
    run(async {
        let number = attribute::issue();
        let mut world = World::mounting().with_nodes().describes(vec![(number, StatedLimits::number(1, 10))]);
        let (lane, writer) = one(&mut world).await?;
        let two = world.valued_starting(World::sides(true, true))?.stating(FactAsk::new(number, FactValue::number(3), Stance::Assert));
        ok(writer.apply(world.starts(&two)?).await, "a unit of two facts")?;
        let clean = verified(&lane, &writer).await?;
        if !clean.is_empty() {
            return Err(Failure::standing("the findings of the wall before the attack", &clean));
        }
        let own = |held: Vec<FactRow<base::mark::Read>>| -> Result<Vec<Vec<Cell>>, Failure> { held.iter().filter(|row| row.unit() == two.unit()).map(|row| Ok(row.cells()?)).collect() };
        let before = own(rows(&lane.walls, &writer, FactColumn::Table).await?)?;
        if before.len() < 2 {
            return Err(Failure::unequal("the fact rows of the unit, at least", &2, &before.len()));
        }
        let attacker = Attacker::connect(&lane.url).await?;
        let mut taken = Vec::new();
        for cells in &before {
            let tag = attacker.tag_of::<FactRow>(cells).await?;
            if attacker.remove::<FactRow>(cells).await? != Landed::Accepted {
                return Err(Failure::unequal("a fact row taken out", &Landed::Accepted, &"refused by the database"));
            }
            taken.push((cells.clone(), tag));
        }
        for (cells, tag) in taken.iter().rev() {
            if attacker.insert::<FactRow>(cells, tag).await? != Landed::Accepted {
                return Err(Failure::unequal("a fact row put back", &Landed::Accepted, &"refused by the database"));
            }
        }
        if own(rows(&lane.walls, &writer, FactColumn::Table).await?)? == before {
            return Err(Failure::unequal("the order the store gives the rows back in after the attack", &"another than they were written in", &before));
        }
        let findings = verified(&lane, &writer).await?;
        if findings.is_empty() { Ok(()) } else { Err(Failure::standing("FAULT: the findings of a version's facts put back in another order, nothing changed", &findings)) }
    })
}

#[test]
fn audited_a_wall_root_node_under_no_commit_of_its_wall_is_named() -> Result<(), Failure> {
    run(async {
        let (_world, other, lane, here, there) = two_walls().await?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.drop_every_constraint().await? == 0 {
            return Err(Failure::missing("constraint to drop", "the schema"));
        }
        let held: Vec<WallPathRow<base::mark::Read>> = rows(&lane.walls, &here, WallPathColumn::Table).await?;
        let cells = held.first().ok_or_else(|| Failure::missing("path the wall stored", &held))?.cells()?;
        let donor = attacker.tag_of::<WallPathRow>(&cells).await?;
        let mut moved = cells.clone();
        *moved.get_mut(place::<WallPathRow>(&WallPathColumn::Wall)?).ok_or_else(|| Failure::missing("cell at the column's place", "the row"))? = Cell::Id(other.wall);
        let mut stray = cells.clone();
        *stray.get_mut(place::<WallPathRow>(&WallPathColumn::Tx)?).ok_or_else(|| Failure::missing("cell at the column's place", "the row"))? = Cell::Id(id::issue());
        let mut faults = Vec::new();
        for (copy, judged, what) in [(&moved, &there, "a node copied into another wall"), (&stray, &here, "a node under a transaction of no commit"), (&cells, &here, "a node added again exactly")] {
            if attacker.insert::<WallPathRow>(copy, &donor).await? != Landed::Accepted {
                return Err(Failure::unequal("the row inserted with no constraint left", &Landed::Accepted, &"refused by the database").within(what));
            }
            if verified(&lane, judged).await?.is_empty() {
                faults.push(what);
            }
            if copy != &cells && attacker.remove::<WallPathRow>(copy).await? != Landed::Accepted {
                return Err(Failure::unequal("the copy removed", &Landed::Accepted, &"refused by the database").within(what));
            }
        }
        if faults.is_empty() { Ok(()) } else { Err(Failure::standing("FAULT: the wall root nodes the verifier did not name", &faults)) }
    })
}

#[test]
fn audited_a_seal_block_that_carries_another_blocks_tag_is_named_or_holds_out_its_commit() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&a)?).await, "a is started")?;
        ok(writer.apply(world.change(a.unit(), 100)?).await, "a holds 100")?;
        let blocks: Vec<BlockRow<base::mark::Read>> = rows(&lane.walls, &writer, BlockColumn::Table).await?;
        let cells_at = |sequence: i64| blocks.iter().find(|block| block.sequence() == sequence).ok_or_else(|| Failure::missing("block of this number", &sequence)).and_then(|block| Ok(block.cells()?));
        // The last two blocks of the wall, wherever the boot's own commits put them.
        let last = i64::try_from(blocks.len())?;
        let (target, donor) = (cells_at(last.checked_sub(1).ok_or_else(|| Failure::overflow("the block before the last"))?)?, cells_at(last)?);
        let attacker = Attacker::connect(&lane.url).await?;
        retag::<BlockRow>(&lane.url, &target, &attacker.tag_of::<BlockRow>(&donor).await?).await?;
        match lane.walls.select::<BlockRow<base::mark::Read>>(&writer, &Read::<BlockRow<base::mark::Read>>::of()?).await {
            Err(Refusal::RowTagFailed) => {}
            other => return Err(Failure::unrefused(&Refusal::RowTagFailed, &other).within("the attack on the blocks")),
        }
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        let held = match &opened {
            Ok(reopened) => reopened.held().await?,
            Err(_refused) => Vec::new(),
        };
        if !findings.is_empty() || !held.is_empty() || opened.is_err() {
            Ok(())
        } else {
            Err(Failure::unequal("FAULT: the block before the last, which carries the last block's tag", &"named by the verifier, or its commit held out", &"neither"))
        }
    })
}

#[test]
fn audited_an_origin_key_row_that_carries_another_rows_tag_is_named_or_holds_out_its_act() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let second = id::issue();
        ok(writer.apply(world.command("begins a key", Vec::new())?.beginning_key(key_of(&world, second, &secret())?.public())).await, "a second key")?;
        let keys: Vec<KeyRow<base::mark::Read>> = rows(&lane.walls, &writer, KeyColumn::Table).await?;
        let place = place::<KeyRow>(&KeyColumn::Id)?;
        let cells_of = |key: Uuid| -> Result<Vec<Cell>, Failure> {
            for row in &keys {
                let cells = row.cells()?;
                if cells.get(place) == Some(&Cell::Id(key)) {
                    return Ok(cells);
                }
            }
            Err(Failure::missing("row of this key", &key))
        };
        let (target, donor) = (cells_of(world.key)?, cells_of(second)?);
        let attacker = Attacker::connect(&lane.url).await?;
        retag::<KeyRow>(&lane.url, &target, &attacker.tag_of::<KeyRow>(&donor).await?).await?;
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        match opened {
            // A wall that does not open holds every act out.
            Err(_unopened) => Ok(()),
            Ok(reopened) => {
                let held = reopened.held().await?;
                let answer = reopened.apply(world.starts(&world.valued_starting(World::sides(true, true))?)?).await;
                if findings.is_empty() && held.is_empty() {
                    Err(Failure::unequal("FAULT: the first origin key row, which carries another row's tag, and the answer to its key's command", &"named, or its act held out", &answer))
                } else {
                    Ok(())
                }
            }
        }
    })
}

#[test]
fn audited_an_origin_key_row_added_around_the_engine_is_named_and_proves_nothing() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let keys: Vec<KeyRow<base::mark::Read>> = rows(&lane.walls, &writer, KeyColumn::Table).await?;
        let own = keys.first().ok_or_else(|| Failure::missing("key of the wall", &keys))?.cells()?;
        let forged_id = id::issue();
        let mut forged = own.clone();
        *forged.get_mut(place::<KeyRow>(&KeyColumn::Id)?).ok_or_else(|| Failure::missing("cell at the column's place", "the row"))? = Cell::Id(forged_id);
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.insert::<KeyRow>(&forged, &attacker.tag_of::<KeyRow>(&own).await?).await? != Landed::Accepted {
            return Ok(());
        }
        let findings = verified(&lane, &writer).await?;
        let (_engine, opened) = restarted(&lane, &writer).await?;
        match opened {
            // A wall that does not open proves nothing under the forged key.
            Err(_unopened) => Ok(()),
            Ok(reopened) => match reopened.apply(signed_by(&world, key_of(&world, forged_id, &world.secret)?)?).await {
                Ok(Outcome::Applied(done)) => Err(Failure::unequal("FAULT: a command under a key row added around the engine", &"not Applied", &done)),
                _refused if findings.is_empty() => Err(Failure::missing("FAULT: finding of a key row added around the engine", &forged_id)),
                _refused => Ok(()),
            },
        }
    })
}
