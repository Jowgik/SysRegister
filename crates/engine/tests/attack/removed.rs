//! Adversarial (2026-11-14), the record atom: rows taken out or put back around the engine before a writer reads the wall
//! again (brief.md section 2; design.md section 11). Taken from the record unit attacks of the main checkout.

use crate::common::{Mounting as _, Lane, World, applied, denied, ok, one, recorded, rows, run, shown, unsigned};
use crate::tamper::{Attacker, Landed};
use base::fact::FactValue;
use base::id::Uuid;
use base::text;
use engine::cause::Cause;
use engine::command::{FactAsk};
use engine::outcome::Outcome;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use base::id as attribute;
use record::fact::{FactRow, Stance};
use record::refusal::Refusal as RecordRefusal;
use record::state::VersionRow;
use record::value::HoldingRow;
use seal::publish::Publication;
use std::sync::Arc;
use store::record::fact::FactColumn;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use store::stored::Stored;

/// A text fact of `attribute`, asserted or taken back.
fn said(attribute: Uuid, value: &str, stance: Stance) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::text(text::parse(value).map_err(shown)?).map_err(shown)?, stance))
}

async fn balances(lane: &Lane, writer: &Writer, unit: Uuid) -> Result<Vec<i64>, String> {
    let held: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, writer, HoldingColumn::Table).await?;
    Ok(held.iter().filter(|row| row.unit() == unit).map(HoldingRow::balance).collect())
}

/// The wall opened by a second engine on the same database: its writer reads the wall from the store, as a restart does.
async fn reopened(lane: &Lane, writer: &Writer) -> Result<(Walls, Writer), String> {
    let header = recorded(&lane.walls, writer).await?;
    let keys: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
    let engine = Walls::connect(&lane.url, 8, keys, unsigned()).await.map_err(shown)?;
    let second = engine.open(&header, Clock::System).await.map_err(shown)?;
    Ok((engine, second))
}

/// A payer that may not owe, holding 100 by a path from the treasury, and a payee.
async fn funded(world: &World, writer: &Writer) -> Result<(Uuid, Uuid), String> {
    let payer = world.valued_starting(World::sides(false, true))?;
    let payee = world.valued_starting(World::sides(true, true))?;
    ok(writer.apply(world.command("two units", Vec::new())?.starting(payer.clone()).starting(payee.clone())).await, "a payer and a payee")?;
    ok(writer.apply(world.change(payer.unit(), 100)?).await, "the payer holds 100")?;
    Ok((payer.unit(), payee.unit()))
}

/// The payer spends its 100, and a second spend is refused for the balance (the good case). The spend's transaction is given back.
async fn spent_once(world: &World, writer: &Writer) -> Result<(Uuid, Uuid, Uuid), String> {
    let (payer, payee) = funded(world, writer).await?;
    let spend = applied(writer.apply(world.command("spends 100", vec![world.path(100, payer, payee)?])?).await, "the payer spends its 100")?;
    denied(
        writer.apply(world.command("spends 100 again", vec![world.path(100, payer, payee)?])?).await,
        Cause::Record(RecordRefusal::HoldingBelowZero),
        "the 100 spent a second time, with no row touched",
    )?;
    Ok((payer, payee, spend.transaction()))
}

async fn spent_again(world: &World, lane: &Lane, writer: &Writer, payer: Uuid, payee: Uuid, taken: &str) -> Result<(), String> {
    let (_engine, second) = reopened(lane, writer).await?;
    match second.apply(world.command("spends the 100 again", vec![world.path(100, payer, payee)?])?).await {
        Ok(Outcome::Applied(done)) => Err(format!(
            "FAULT: {taken} taken out around the engine, a reopened writer spent the payer's 100 a second time: {done:?}; balances {:?}",
            balances(lane, writer, payer).await?
        )),
        Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
    }
}

#[test]
fn enforced_a_version_row_taken_out_around_the_engine_does_not_let_a_reopened_writer_spend_a_balance_twice() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (payer, payee, tx) = spent_once(&world, &writer).await?;
        let held: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, &writer, VersionColumn::Table).await?;
        let row = held.iter().find(|row| row.unit() == payer && row.tx() == tx).ok_or_else(|| String::from("the spend made no version of the payer"))?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.remove::<VersionRow>(&row.cells().map_err(shown)?).await? != Landed::Accepted {
            return Ok(());
        }
        spent_again(&world, &lane, &writer, payer, payee, "the payer's version of the spend").await
    })
}

#[test]
fn enforced_a_holding_row_taken_out_around_the_engine_does_not_let_a_reopened_writer_spend_a_balance_twice() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (payer, payee, tx) = spent_once(&world, &writer).await?;
        let held: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, &writer, HoldingColumn::Table).await?;
        let row = held.iter().find(|row| row.unit() == payer && row.tx() == tx).ok_or_else(|| String::from("the spend left no holding of the payer"))?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.remove::<HoldingRow>(&row.cells().map_err(shown)?).await? != Landed::Accepted {
            return Ok(());
        }
        spent_again(&world, &lane, &writer, payer, payee, "the payer's holding line of the spend").await
    })
}

#[test]
fn deterministic_a_versions_fact_rows_put_back_in_another_order_leave_the_wall_whole() -> Result<(), String> {
    run(async {
        let second = attribute::issue();
        let mut world = World::mounting().with_nodes().describes(vec![(second, World::any_text())]);
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?.stating(said(second, "a second fact", Stance::Assert)?);
        ok(writer.apply(world.starts(&unit)?).await, "a unit stating two facts in one version")?;
        let clean = lane.walls.verify(&writer, &Publication::Nothing).await.map_err(shown)?;
        if !clean.findings().is_empty() {
            return Err(format!("the wall is not whole before the attack: {:?}", clean.findings()));
        }
        let held: Vec<FactRow<base::mark::Read>> = rows(&lane.walls, &writer, FactColumn::Table).await?;
        let own: Vec<&FactRow<base::mark::Read>> = held.iter().filter(|row| row.unit() == unit.unit()).collect();
        if own.len() != 3 {
            return Err(format!("the unit has {} fact rows, not 3", own.len()));
        }
        let attacker = Attacker::connect(&lane.url).await?;
        let mut taken = Vec::new();
        for row in own {
            let cells = row.cells().map_err(shown)?;
            let tag = attacker.tag_of::<FactRow>(&cells).await?;
            if attacker.remove::<FactRow>(&cells).await? != Landed::Accepted {
                return Err(String::from("a fact row could not be taken out"));
            }
            taken.push((cells, tag));
        }
        for (cells, tag) in taken.iter().rev() {
            if attacker.insert::<FactRow>(cells, tag).await? != Landed::Accepted {
                return Err(String::from("a fact row could not be put back"));
            }
        }
        let after = lane.walls.verify(&writer, &Publication::Nothing).await.map_err(shown)?;
        if after.findings().is_empty() { Ok(()) } else { Err(format!("FAULT: a version's fact rows put back unchanged in another order were named: {:?}", after.findings())) }
    })
}
