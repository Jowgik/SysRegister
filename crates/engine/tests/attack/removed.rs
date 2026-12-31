//! Adversarial (2026-11-14), the record atom: rows taken out or put back around the engine before a writer reads the wall
//! again (brief.md section 2; design.md section 11). Taken from the record unit attacks of the main checkout.

use crate::common::{Mounting as _, Lane, World, applied, denied, ok, one, recorded, rows, run, unsigned};
use support::failure::Failure;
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
fn said(attribute: Uuid, value: &str, stance: Stance) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::text(text::parse(value)?)?, stance))
}

async fn balances(lane: &Lane, writer: &Writer, unit: Uuid) -> Result<Vec<i64>, Failure> {
    let held: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, writer, HoldingColumn::Table).await?;
    Ok(held.iter().filter(|row| row.unit() == unit).map(HoldingRow::balance).collect())
}

/// The wall opened by a second engine on the same database: its writer reads the wall from the store, as a restart does.
async fn reopened(lane: &Lane, writer: &Writer) -> Result<(Walls, Writer), Failure> {
    let header = recorded(&lane.walls, writer).await?;
    let keys: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
    let engine = Walls::connect(&lane.url, 8, keys, unsigned()).await?;
    let second = engine.open(&header, Clock::System).await?;
    Ok((engine, second))
}

/// A payer that may not owe, holding 100 by a path from the treasury, and a payee.
async fn funded(world: &World, writer: &Writer) -> Result<(Uuid, Uuid), Failure> {
    let payer = world.valued_starting(World::sides(false, true))?;
    let receiver = world.valued_starting(World::sides(true, true))?;
    ok(writer.apply(world.command("two units", Vec::new())?.starting(payer.clone()).starting(receiver.clone())).await, "a payer and a payee")?;
    ok(writer.apply(world.change(payer.unit(), 100)?).await, "the payer holds 100")?;
    Ok((payer.unit(), receiver.unit()))
}

/// The payer spends its 100, and a second spend is refused for the balance (the good case). The spend's transaction is given back.
async fn spent_once(world: &World, writer: &Writer) -> Result<(Uuid, Uuid, Uuid), Failure> {
    let (payer, receiver) = funded(world, writer).await?;
    let spend = applied(writer.apply(world.command("spends 100", vec![world.path(100, payer, receiver)?])?).await, "the payer spends its 100")?;
    denied(
        writer.apply(world.command("spends 100 again", vec![world.path(100, payer, receiver)?])?).await,
        &Cause::Record(RecordRefusal::HoldingBelowZero),
        "the 100 spent a second time, with no row touched",
    )?;
    Ok((payer, receiver, spend.transaction()))
}

async fn spent_again(world: &World, lane: &Lane, writer: &Writer, payer: Uuid, receiver: Uuid, taken: &str) -> Result<(), Failure> {
    let (_engine, second) = reopened(lane, writer).await?;
    match second.apply(world.command("spends the 100 again", vec![world.path(100, payer, receiver)?])?).await {
        Ok(Outcome::Applied(done)) => Err(Failure::unequal(
            "FAULT: a row taken out around the engine, and a reopened writer spent the payer's 100 a second time (the act, the balances)",
            &"not Applied",
            &(done, balances(lane, writer, payer).await?),
        )
        .within(taken)),
        Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
    }
}

#[test]
fn enforced_a_version_row_taken_out_around_the_engine_does_not_let_a_reopened_writer_spend_a_balance_twice() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (payer, receiver, tx) = spent_once(&world, &writer).await?;
        let held: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, &writer, VersionColumn::Table).await?;
        let row = held.iter().find(|row| row.unit() == payer && row.tx() == tx).ok_or_else(|| Failure::missing("a version of the payer made by the spend", &(payer, tx)))?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.remove::<VersionRow>(&row.cells()?).await? != Landed::Accepted {
            return Ok(());
        }
        spent_again(&world, &lane, &writer, payer, receiver, "the payer's version of the spend").await
    })
}

#[test]
fn enforced_a_holding_row_taken_out_around_the_engine_does_not_let_a_reopened_writer_spend_a_balance_twice() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (payer, receiver, tx) = spent_once(&world, &writer).await?;
        let held: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, &writer, HoldingColumn::Table).await?;
        let row = held.iter().find(|row| row.unit() == payer && row.tx() == tx).ok_or_else(|| Failure::missing("a holding of the payer left by the spend", &(payer, tx)))?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.remove::<HoldingRow>(&row.cells()?).await? != Landed::Accepted {
            return Ok(());
        }
        spent_again(&world, &lane, &writer, payer, receiver, "the payer's holding line of the spend").await
    })
}

#[test]
fn deterministic_a_versions_fact_rows_put_back_in_another_order_leave_the_wall_whole() -> Result<(), Failure> {
    run(async {
        let second = attribute::issue();
        let mut world = World::mounting().with_nodes().describes(vec![(second, World::any_text())]);
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?.stating(said(second, "a second fact", Stance::Assert)?);
        ok(writer.apply(world.starts(&unit)?).await, "a unit stating two facts in one version")?;
        let clean = lane.walls.verify(&writer, &Publication::Nothing).await?;
        if !clean.findings().is_empty() {
            return Err(Failure::standing("the findings of the wall before the attack", clean.findings()));
        }
        let held: Vec<FactRow<base::mark::Read>> = rows(&lane.walls, &writer, FactColumn::Table).await?;
        let own: Vec<&FactRow<base::mark::Read>> = held.iter().filter(|row| row.unit() == unit.unit()).collect();
        if own.len() != 3 {
            return Err(Failure::unequal("the fact rows of the unit", &3, &own.len()));
        }
        let attacker = Attacker::connect(&lane.url).await?;
        let mut taken = Vec::new();
        for row in own {
            let cells = row.cells()?;
            let tag = attacker.tag_of::<FactRow>(&cells).await?;
            let removed = attacker.remove::<FactRow>(&cells).await?;
            if removed != Landed::Accepted {
                return Err(Failure::unequal("a fact row taken out", &Landed::Accepted, &removed));
            }
            taken.push((cells, tag));
        }
        for (cells, tag) in taken.iter().rev() {
            let put_back = attacker.insert::<FactRow>(cells, tag).await?;
            if put_back != Landed::Accepted {
                return Err(Failure::unequal("a fact row put back", &Landed::Accepted, &put_back));
            }
        }
        let after = lane.walls.verify(&writer, &Publication::Nothing).await?;
        if after.findings().is_empty() { Ok(()) } else { Err(Failure::standing("FAULT: the findings after a version's fact rows were put back unchanged in another order", after.findings())) }
    })
}
