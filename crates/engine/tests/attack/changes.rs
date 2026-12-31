//! Adversarial (2026-11-14), the record atom (record units: start, facts, versions, holdings, sides, measures): commands built
//! to slip a rule of a unit, and rows taken out or put back around the engine before a writer reads the wall again. Each attack
//! names the promise it targets (brief.md section 2) and stands beside its good case.

use crate::common::{Mounting as _, Lane, World, denied, ok, one, recorded, rows, run, unsigned};
use support::failure::Failure;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use base::{blob, text};
use engine::cause::Cause;
use engine::command::{Changing, FactAsk};
use engine::outcome::Outcome;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use base::id as attribute;
use record::fact::Stance;
use record::state::VersionRow;
use record::value::HoldingRow;
use std::sync::Arc;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use transaction::refusal::Refusal as TransactionRefusal;

/// A text fact of `attribute`, asserted or taken back.
fn said(attribute: Uuid, value: &str, stance: Stance) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::text(text::parse(value)?)?, stance))
}

async fn versions_of(lane: &Lane, writer: &Writer, unit: Uuid) -> Result<usize, Failure> {
    let held: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, writer, VersionColumn::Table).await?;
    Ok(held.iter().filter(|row| row.unit() == unit).count())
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

#[test]
fn correct_one_attribute_stated_twice_in_one_change_that_ends_where_it_began_changes_nothing() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit named \"a name\"")?;
        let again = world.command("again", Vec::new())?.changing(Changing::new(unit.unit()).stating(world.fact("a name")?));
        denied(writer.apply(again).await, &Cause::Transaction(TransactionRefusal::ChangesNothing), "the name stated again alone")?;
        let before = versions_of(&lane, &writer, unit.unit()).await?;
        let there_and_back = world
            .command("there and back", Vec::new())?
            .changing(Changing::new(unit.unit()).stating(world.fact("another name")?).stating(world.fact("a name")?));
        let got = writer.apply(there_and_back).await;
        let after = versions_of(&lane, &writer, unit.unit()).await?;
        match got {
            Ok(Outcome::Refused(_) | Outcome::Repeated(_)) if after == before => Ok(()),
            other => Err(Failure::unequal("FAULT: one attribute stated twice in one change, ending as it began, and the unit's versions", &("Refused", before), &(&other, after))),
        }
    })
}

#[test]
fn correct_a_restatement_beside_a_change_of_another_unit_writes_no_version_of_its_unit() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (a, b) = (world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, true))?);
        ok(writer.apply(world.command("two units", Vec::new())?.starting(a.clone()).starting(b.clone())).await, "a and b, each named \"a name\"")?;
        let before = versions_of(&lane, &writer, a.unit()).await?;
        let both = world
            .command("restates a, renames b", Vec::new())?
            .changing(Changing::new(a.unit()).stating(world.fact("a name")?))
            .changing(Changing::new(b.unit()).stating(world.fact("b renamed")?));
        let got = writer.apply(both).await;
        let after = versions_of(&lane, &writer, a.unit()).await?;
        match got {
            Ok(Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_)) if after == before => Ok(()),
            other => Err(Failure::unequal("FAULT: the versions of a after a restatement beside b's change (Decided 2026-11-14b, 64)", &before, &(after, &other))),
        }
    })
}

#[test]
fn correct_a_start_that_asserts_its_required_fact_and_takes_it_back_is_refused() -> Result<(), Failure> {
    run(async {
        let required = attribute::issue();
        let mut world = World::mounting().with_nodes().describes(vec![(required, World::any_text().needing(base::fact::Need::Required))]);
        let (lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let keeps = world.valued_starting(open.clone())?.stating(said(required, "kept", Stance::Assert)?);
        ok(writer.apply(world.starts(&keeps)?).await, "a start that states its required fact")?;
        let drops = world.valued_starting(open)?
            .stating(said(required, "given", Stance::Assert)?)
            .stating(said(required, "given", Stance::Retract)?);
        let got = writer.apply(world.starts(&drops)?).await;
        let versions = versions_of(&lane, &writer, drops.unit()).await?;
        match got {
            Ok(Outcome::Refused(_) | Outcome::Repeated(_)) if versions == 0 => Ok(()),
            other => Err(Failure::unequal("FAULT: a start that took back its required fact in the same start, and the unit's versions", &("Refused", 0_i32), &(&other, versions))),
        }
    })
}

#[test]
fn concurrent_a_second_engine_holding_an_old_balance_cannot_spend_it_after_the_first_did() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (payer, receiver) = funded(&world, &writer).await?;
        let (_engine, second) = reopened(&lane, &writer).await?;
        ok(writer.apply(world.command("the first engine spends 80", vec![world.path(80, payer, receiver)?])?).await, "80 of 100 by the first engine")?;
        for attempt in ["the second engine spends 80", "the second engine spends 80 again"] {
            match second.apply(world.command(attempt, vec![world.path(80, payer, receiver)?])?).await {
                Ok(Outcome::Applied(done)) => return Err(Failure::unequal("FAULT: an old balance spent by the second engine, and the payer's balances", &"not Applied", &(&done, balances(&lane, &writer, payer).await?)).within(attempt)),
                Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => {}
            }
        }
        let below: Vec<i64> = balances(&lane, &writer, payer).await?.into_iter().filter(|balance| *balance < 0).collect();
        if below.is_empty() { Ok(()) } else { Err(Failure::standing("FAULT: the balances below zero of a payer that may not owe", &below)) }
    })
}

#[test]
fn correct_a_stored_fact_value_at_each_edge_reads_back_as_itself_and_one_past_it_is_refused() -> Result<(), Failure> {
    let edges = [
        FactValue::time(0)?,
        FactValue::time(i64::MAX)?,
        FactValue::amount(i64::MIN.checked_add(1).ok_or_else(|| Failure::overflow("the lowest amount"))?)?,
        FactValue::amount(i64::MAX)?,
        FactValue::number(i64::MIN),
        FactValue::number(i64::MAX),
        FactValue::yes_no(false),
        FactValue::yes_no(true),
        FactValue::text("")?,
        FactValue::text("a".repeat(text::LIMIT))?,
        FactValue::bytes(Vec::new())?,
        FactValue::bytes(vec![0_u8; blob::LIMIT])?,
    ];
    for value in &edges {
        let back = FactValue::decode(&value.fact_type(),&value.encode())?;
        if back != *value {
            return Err(Failure::unequal("the type and the bytes of a value at its edge, read back", &(value.fact_type(), value.encode().len()), &(back.fact_type(), back.encode().len())));
        }
    }
    let past = [
        ("text one byte past the most", FactType::Text, vec![b'a'; text::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("a length one past the most"))?], UnitRefusal::TextTooLong),
        ("bytes one past the most", FactType::Bytes, vec![0_u8; blob::LIMIT.checked_add(1).ok_or_else(|| Failure::overflow("a length one past the most"))?], UnitRefusal::BlobTooLong),
        ("a number of nine bytes", FactType::Number, vec![0_u8; 9], UnitRefusal::ValueBytesWrongLength),
        ("an empty flag", FactType::YesNo, Vec::new(), UnitRefusal::ValueBytesWrongLength),
        ("an empty time", FactType::Time, Vec::new(), UnitRefusal::ValueBytesWrongLength),
    ];
    for (what, fact_type, bytes, want) in past {
        match FactValue::decode(&fact_type,&bytes) {
            Err(got) if got == want => {}
            other => return Err(Failure::unrefused(&want, &other).within(what)),
        }
    }
    Ok(())
}
