//! The project wall that holds a key, read from the platform wall's facts.

use super::attributes::{PRODUCTION_KEY, SANDBOX_KEY};
use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use base::refusal::Refusal as UnitRefusal;
use contract::attributes::{PRODUCT, PROJECT_WALL};
use engine::refusal::Refusal;
use engine::read::Read;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use record::fact::{FactRow, Stance};
use std::collections::{BTreeMap, BTreeSet};

async fn current_facts(live: &Walls, writer: &Writer, unit: Uuid) -> Result<BTreeMap<Uuid, FactValue>, Refusal> {
    let rows = live.current_facts(writer, unit).await?;
    Ok(rows.iter().filter(|row| matches!(row.stance(), Stance::Assert)).map(|row| (row.attribute(), row.value().clone())).collect())
}

fn id_of(facts: &BTreeMap<Uuid, FactValue>, attribute: Uuid) -> Result<Option<Uuid>, Refusal> {
    let Some(value) = facts.get(&attribute) else { return Ok(None) };
    let bytes = value.bytes_or(UnitRefusal::StoredIdNotSixteenBytes)?;
    let exact: [u8; 16] = bytes.try_into().map_err(|_wrong| Refusal::from(UnitRefusal::StoredIdNotSixteenBytes))?;
    Ok(Some(id::from_bytes(exact)?))
}

/// The project wall of the product whose platform facts state `key` as its sandbox or production key.
///
/// # Errors
/// The engine's refusals of reopening the platform wall or reading its facts.
pub async fn project_wall_of_key(live: &Walls, platform: Uuid, key: Uuid) -> Result<Option<Uuid>, Refusal> {
    let reopened = live.reopen_all(&Clock::System).await?;
    let Some(held) = reopened.iter().find(|one| one.wall() == platform) else { return Ok(None) };
    let writer = held.writer().map_err(Clone::clone)?;
    let rows: Vec<FactRow<Marked>> = live.select(writer, &Read::<FactRow<Marked>>::of()?).await?;
    let mut units: BTreeSet<Uuid> = BTreeSet::new();
    for row in rows {
        if row.attribute() == SANDBOX_KEY || row.attribute() == PRODUCTION_KEY {
            let _new = units.insert(row.unit());
        }
    }
    for unit in units {
        let facts = current_facts(live, writer, unit).await?;
        let sandbox = id_of(&facts, SANDBOX_KEY)?;
        let production = id_of(&facts, PRODUCTION_KEY)?;
        if sandbox != Some(key) && production != Some(key) {
            continue;
        }
        let Some(product) = id_of(&facts, PRODUCT)? else { continue };
        let product_facts = current_facts(live, writer, product).await?;
        if let Some(project) = id_of(&product_facts, PROJECT_WALL)? {
            return Ok(Some(project));
        }
    }
    Ok(None)
}
