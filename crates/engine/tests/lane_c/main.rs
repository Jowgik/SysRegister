//! Lane C, F5: a unit's first version leaf commits to its kind and version (design.md 4.7), checked through the engine and the
//! seal on a database. The record crate's own checks, one for each bar, are `crates/record/tests/lane_c.rs`. A kind forged in a start row
//! around the engine is named by the leaf (the `unit_versions` table) as well as by the seal's cells (the `units` table); the writer
//! refuses to version the unit and writes nothing; replaying the acts gives the same rows and leaves.
//! No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

mod common;
mod replay;
mod scene;

use crate::common::{ok, run};
use crate::replay::same_in_order;
use crate::scene::{LISTING, Scene};
use engine::outcome::Outcome;
use sea_query::{Expr, ExprTrait, Query};
use seal::publish::Publication;
use seal::table::Table;
use seal::verify::Finding;
use store::stored::Cell;
use support::failure::Failure;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use std::sync::Arc;
use fixture::carry::Project;

/// The tables a verification names as changed, sorted.
async fn changed_tables(scene: &Scene) -> Result<Vec<Table>, Failure> {
    let report = scene.lane.walls.verify(&scene.writer, &Publication::Nothing).await?;
    let mut tables: Vec<Table> = report.findings().iter().filter_map(|finding| if let Finding::RowChanged { table, .. } = finding { Some(table.clone()) } else { None }).collect();
    tables.sort();
    Ok(tables)
}

/// The wall opened by a second engine on the same database: its writer reads the wall from the store, as a restart does.
async fn reopened(scene: &Scene) -> Result<(Walls, Writer), Failure> {
    let header = common::recorded(&scene.lane.walls, &scene.writer).await?;
    let keys: Arc<dyn engine::keys::KeyService> = scene.lane.keys.clone();
    let engine = Walls::connect(&scene.lane.url, 8, keys, common::unsigned()).await?;
    let second = engine.open(&header, Clock::System).await?;
    Ok((engine, second))
}

/// Changes the kind name of one unit's start row around the engine (the engine has no update): the rows touched.
async fn forge_name(scene: &Scene, unit: base::id::Uuid, name: &str) -> Result<u64, Failure> {
    let mut update = Query::update();
    let statement = update
        .table(store::record::start::StartColumn::Table)
        .value(store::record::start::StartColumn::Kind, Expr::val(Cell::Text(name.to_owned()).value()))
        .and_where(Expr::col(store::record::start::StartColumn::Unit).eq(Expr::val(Cell::Id(unit).value())));
    scene.around(statement).await
}

#[test]
fn immutable_c_a_kind_forged_in_a_start_row_is_named_by_the_unit_leaf_and_by_the_seal() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let start = scene.listed(5, 10)?;
        ok(scene.writer.apply(scene.starts(&start)?).await, "a listing starts")?;
        ok(scene.writer.apply(scene.stepping(start.unit(), "sold")?).await, "the listing is sold")?;
        let clean = changed_tables(&scene).await?;
        let touched = forge_name(&scene, start.unit(), "account").await?;
        let named = changed_tables(&scene).await?;
        support::say!("[immutable_c] clean wall: {} tables named; after the kind of one start row was changed around the engine ({touched} row): {named:?}", clean.len());
        if clean.is_empty() && touched == 1 && named.contains(&Table::UnitVersions) && named.contains(&Table::Units) { Ok(()) } else { Err(Failure::unequal("the tables named on the clean wall, the rows touched, and the tables named after", &("none", 1_u64, [Table::UnitVersions, Table::Units]), &(&clean, touched, &named))) }
    })
}

#[test]
fn enforced_c_a_writer_reopened_on_a_unit_whose_start_row_kind_was_forged_refuses_a_next_version_and_writes_none() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        scene.five().await?;
        let start = scene.listed(5, 10)?;
        ok(scene.writer.apply(scene.starts(&start)?).await, "a listing starts")?;
        let before: Vec<record::state::VersionRow<base::mark::Read>> = common::rows(&scene.lane.walls, &scene.writer, store::record::state::VersionColumn::Table).await?;
        let _touched = forge_name(&scene, start.unit(), "account").await?;
        let (_engine, second) = reopened(&scene).await?;
        let held_out = second.held().await?.iter().filter(|each| each.unit() == start.unit()).count();
        let outcome = second.apply(scene.stepping(start.unit(), "sold")?).await;
        let after: Vec<record::state::VersionRow<base::mark::Read>> = common::rows(&scene.lane.walls, &scene.writer, store::record::state::VersionColumn::Table).await?;
        support::say!("[enforced_c] a step of a unit whose start row names another kind than its first leaf: {outcome:?}; held out by the reopened writer: {held_out}; version rows before {}, after {}", before.len(), after.len());
        let held = matches!(&outcome, Ok(Outcome::Refused(refused)) if refused.cause() == engine::cause::Cause::Held(engine::cause::Held::UnitHeldOut));
        if held && held_out == 1 && before.len() == after.len() { Ok(()) } else { Err(Failure::unrefused(&engine::cause::Cause::Held(engine::cause::Held::UnitHeldOut), &(&outcome, held_out, before.len(), after.len())).within("the outcome, the units held out (1), and the version rows before and after (equal)")) }
    })
}

#[test]
fn deterministic_c_a_listing_started_and_stepped_replays_to_the_same_version_rows_and_leaves() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let version = scene.version_of(LISTING, scene::listing(&scene.names)?)?;
        let start = scene.listed(5, 10)?;
        let list = vec![scene.setup()?.into(), scene.moving(&version).await?, scene.starts(&start)?, scene.stepping(start.unit(), "sold")?];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        support::say!("[deterministic_c] {ran} acts replayed on a second database, {applied} applied, version rows and leaves equal");
        if ran == applied { Ok(()) } else { Err(Failure::unequal("the acts applied, every one that ran", &ran, &applied)) }
    })
}
