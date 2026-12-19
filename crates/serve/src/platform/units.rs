//! The finding of the platform wall's units by a fact they state.

use crate::Front;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::state;
use engine::read::Read;
use record::fact::FactRow;
use std::collections::BTreeSet;
use store::record::fact::FactColumn;
use store::stored::Cell;

impl Front {
    /// The units of the platform wall whose current fact of `attribute` is the id `value`: the facts naming it are read by the store's
    /// own columns, and each unit's current facts decide, so a fact since changed names no unit. The one reader of a unit by a fact,
    /// for the products of an organization, the product a key belongs to, and the walls the portal reads (`grant`).
    pub(crate) async fn units_stating(&self, attribute: Uuid, value: Uuid) -> Result<BTreeSet<Uuid>, Refusal> {
        let opened = self.opened(self.platform.wall()).await?;
        let named = state::id(value)?;
        // The attribute, the value's variant and its bytes.
        let asked = Read::<FactRow<Marked>>::of()?
            .equals(FactColumn::Attribute, Cell::Id(attribute))
            .equals(FactColumn::Tag, Cell::Int(named.fact_type().number()))
            .equals(FactColumn::Value, Cell::Bytes(named.encode()));
        let rows: Vec<FactRow<Marked>> = self.live.select(&opened.writer, &asked).await?;
        let units: BTreeSet<Uuid> = rows.iter().map(FactRow::unit).collect();
        let mut standing = BTreeSet::new();
        for unit in units {
            if self.platform_facts(unit).await?.get(&attribute) == Some(&named) {
                let _new = standing.insert(unit);
            }
        }
        Ok(standing)
    }
}
