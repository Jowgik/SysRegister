//! Adversarial (2026-11-14), the transaction atom: holdings made again from the paths (design.md section 11; core-rules.md bar
//! 3). Taken from the transaction attacks of the main checkout.

use crate::common::{Mounting as _, Lane, World, ok, one, rows, run, shown};
use crate::tamper::{Attacker, Landed, place};
use base::id::Uuid;
use engine::writer::Writer;
use record::value::HoldingRow;
use seal::publish::Publication;
use store::record::value::HoldingColumn;
use store::stored::{Cell, Stored};

/// A unit started with nothing: no path names it yet. It may hold, and may owe when `owe`.
async fn empty(world: &World, writer: &Writer, owe: bool) -> Result<Uuid, String> {
    let starting = world.valued_starting(World::sides(owe, true))?;
    ok(writer.apply(world.starts(&starting)?).await, "a unit started with nothing")?;
    Ok(starting.unit())
}

/// The wall verified against nothing published: no finding.
async fn clean(lane: &Lane, writer: &Writer, what: &str) -> Result<(), String> {
    let report = lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)?;
    if report.findings().is_empty() { Ok(()) } else { Err(format!("{what}: {:?}", report.findings())) }
}

/// The balance of `unit`'s holding row changed around the engine: its tag fails, so the next restore makes every holding
/// again from the paths.
async fn spoiled(lane: &Lane, writer: &Writer, unit: Uuid) -> Result<(), String> {
    let held: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, writer, HoldingColumn::Table).await?;
    let row = held.iter().find(|row| row.unit() == unit).ok_or_else(|| String::from("the witness holds nothing"))?;
    let at = place::<HoldingRow>(HoldingColumn::Balance)?;
    match Attacker::connect(&lane.url).await?.set::<HoldingRow>(&row.cells().map_err(shown)?, at, &Cell::Int(1_000_000)).await? {
        Landed::Accepted => Ok(()),
        Landed::Refused(why) => Err(format!("the database refused the change of a holding row: {why}")),
    }
}

/// One holding row spoiled, then the wall restored: it must be made again from its paths.
async fn restored(lane: &Lane, writer: &Writer, witness: Uuid) -> Result<(), String> {
    clean(lane, writer, "the honest wall before the attack").await?;
    spoiled(lane, writer, witness).await?;
    match writer.restore().await {
        Ok(_held) => Ok(()),
        Err(failure) => Err(format!("FAULT: one holding row changed around the engine and the wall's holdings cannot be made again from its paths: {failure:?}")),
    }
}

#[test]
fn ssot_holdings_made_again_from_the_paths_take_a_net_that_fits_through_a_partial_sum_that_does_not() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (u, t, w) = (empty(&world, &writer, false).await?, empty(&world, &writer, true).await?, empty(&world, &writer, true).await?);
        ok(writer.apply(world.change(w, 5)?).await, "the witness holds 5")?;
        let edge = vec![world.path(i64::MAX, t, u)?, world.path(1, t, u)?, world.path(2, u, t)?];
        ok(writer.apply(world.command("to the edge and back", edge)?).await, "a net of the most less one")?;
        restored(&lane, &writer, w).await?;
        ok(writer.apply(world.command("all of it back", vec![world.path(i64::MAX.saturating_sub(1), u, t)?])?).await, "u gives back all it holds")
    })
}

#[test]
fn ssot_holdings_made_again_from_the_paths_follow_the_order_of_commit_and_not_of_the_ids() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (u, v, t, w) = (empty(&world, &writer, false).await?, empty(&world, &writer, false).await?, empty(&world, &writer, true).await?, empty(&world, &writer, true).await?);
        ok(writer.apply(world.change(w, 5)?).await, "the witness holds 5")?;
        let a = world.command("in", vec![world.path(i64::MAX, t, u)?])?;
        let c = world.command("back in", vec![world.path(i64::MAX, v, u)?])?;
        let b = world.command("out", vec![world.path(i64::MAX, u, v)?])?;
        ok(writer.apply(a).await, "u takes the most")?;
        ok(writer.apply(b).await, "u gives it to v")?;
        ok(writer.apply(c).await, "v gives it back")?;
        restored(&lane, &writer, w).await?;
        ok(writer.apply(world.command("u spends", vec![world.path(i64::MAX, u, t)?])?).await, "u spends the most it holds")
    })
}

#[test]
fn ssot_a_path_from_a_unit_to_itself_of_the_most_moves_nothing_when_the_holdings_are_made_again() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (u, w) = (empty(&world, &writer, false).await?, empty(&world, &writer, true).await?);
        ok(writer.apply(world.change(w, 5)?).await, "the witness holds 5")?;
        ok(writer.apply(world.change(u, 5)?).await, "u holds 5")?;
        let looped = vec![world.path(i64::MAX, u, u)?, world.path(1, world.treasury()?, u)?];
        ok(writer.apply(world.command("the most to itself, and one", looped)?).await, "a path to itself beside a real one")?;
        restored(&lane, &writer, w).await?;
        ok(writer.apply(world.command("u gives 6", vec![world.path(6, u, world.treasury()?)?])?).await, "u gives all it holds, 6")
    })
}
