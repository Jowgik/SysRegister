//! The probe of the cause (step 1): which value a rule over a sensitive fact reads when an act changes a unit that holds one. It logs
//! the stored value's type and first byte and the act's refusal, and holds that the stored row is sealed bytes (a leading 0x01)
//! and that the rule reads it, not the plain value the act stated.

use crate::common::{rows, run, said};
use crate::scene::{Scene, text};
use base::fact::FactType;
use record::fact::FactRow;
use support::failure::Failure;

#[test]
fn the_rule_reads_the_stored_sealed_value_not_the_plain_one() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (note, _done) = scene.started("fine").await?;
        let facts: Vec<FactRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let stored = facts.iter().find(|row| row.unit() == note && row.attribute() == scene.secret).ok_or_else(|| Failure::missing("row of the note's secret", &facts))?;
        let held = stored.value();
        let first = held.bytes_or(()).map(|bytes| bytes.first().copied());
        support::note!("probe: the stored secret is of type {:?}, first byte {first:?}", held.fact_type());
        let got = scene.send(scene.states(note, text(scene.state, "closed")?)?).await;
        support::note!("probe: closing a note whose secret is \"fine\": {}", said(&got));
        if held.fact_type() != FactType::Bytes || first != Ok(Some(1)) {
            return Err(Failure::unequal("the type and first byte of the stored secret", &(FactType::Bytes, Some(1)), held));
        }
        if !fixture::outcome::is_applied(&got) {
            return Err(Failure::unequal("the outcome of an act whose rule reads the opened value", "Applied", &got));
        }
        Ok(())
    })
}
