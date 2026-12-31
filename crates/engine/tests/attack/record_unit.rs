//! Adversarial (2026-11-14), the record atom (record units: start, facts, versions): commands built to slip a rule of a unit.
//! Each attack names the promise it targets (brief.md section 2) and stands beside its good case.

use crate::common::{Lane, World, ok, one, rows, run};
use support::failure::Failure;
use base::fact::FactValue;
use base::id::Uuid;
use base::text;
use engine::command::{Changing, FactAsk};
use engine::outcome::Outcome;
use engine::writer::Writer;
use record::fact::Stance;
use record::state::VersionRow;
use store::record::state::VersionColumn;

/// A text fact of `attribute`, asserted or taken back.
fn said(attribute: Uuid, value: &str, stance: Stance) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::text(text::parse(value)?)?, stance))
}

async fn versions_of(lane: &Lane, writer: &Writer, unit: Uuid) -> Result<usize, Failure> {
    let held: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, writer, VersionColumn::Table).await?;
    Ok(held.iter().filter(|row| row.unit() == unit).count())
}

#[test]
fn correct_a_retraction_of_a_value_the_unit_never_stated_takes_nothing_back() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "a unit named \"a name\"")?;
        let before = versions_of(&lane, &writer, unit.unit()).await?;
        let stray = world.command("takes back a value never stated", Vec::new())?.changing(Changing::new(unit.unit()).stating(said(world.attribute, "never said", Stance::Retract)?));
        let got = writer.apply(stray).await;
        let after = versions_of(&lane, &writer, unit.unit()).await?;
        match got {
            Ok(Outcome::Refused(_) | Outcome::Repeated(_)) if after == before => {}
            other => return Err(Failure::unequal("FAULT: a retraction of \"never said\" took back \"a name\": its answer, and the versions of the unit", &("Refused or Repeated", before), &(other, after))),
        }
        let back = world.command("takes back its name", Vec::new())?.changing(Changing::new(unit.unit()).stating(said(world.attribute, "a name", Stance::Retract)?));
        ok(writer.apply(back).await, "the value the unit states, taken back")
    })
}
