//! The route that reads a unit by names.

use super::read::NamedRead;
use super::unit_bodies::{NamedFactAnswer, NamedUnitAnswer, NamedVersionAnswer};
use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::names::Names;
use contract::refusal::Refusal;
use engine::kind_rules::kinds::HeldKind;
use engine::read::Read;
use record::fact::Stance;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Cell;

impl Front {
    /// `POST /v1/walls/{wall}/units/{unit}/named`: the unit's kind, the current value of each name asked and each version that stated one.
    pub(crate) async fn named_unit(&self, wall: Uuid, read: NamedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, &read.received, &action::operation::Operation::Read).await?;
        let scope = reader.scope(vec![read.unit]).await?;
        let standing: BTreeSet<Uuid> = self.standing(&opened).await?.into_keys().collect();
        let names = Names::of(read.project);
        let mut attributes: Vec<(&str, Uuid)> = Vec::with_capacity(read.names.len());
        for name in &read.names {
            attributes.push((name.as_str(), names.resolve(name, &standing).map_err(Refusal::Definitions)?));
        }
        // The facts the agent's read grant does not cover are not returned, their names resolved but not shown.
        attributes.retain(|(_name, attribute)| scope.reads(*attribute, read.unit));
        let walls = self.walls(&opened.environment);
        let started = Read::<Start<Marked>>::of()?.equals(store::record::start::StartColumn::Unit, Cell::Id(read.unit));
        let starts: Vec<Start<Marked>> = walls.select(&opened.writer, &started).await?;
        let start = starts.first().ok_or(Refusal::UnitUnknown)?;
        let made = Read::<VersionRow<Marked>>::of()?.equals(store::record::state::VersionColumn::Unit, Cell::Id(read.unit));
        let versions: Vec<VersionRow<Marked>> = walls.select(&opened.writer, &made).await?;
        let of_unit = Read::<record::fact::FactRow<Marked>>::of()?.equals(store::record::fact::FactColumn::Unit, Cell::Id(read.unit));
        let facts: Vec<record::fact::FactRow<Marked>> = walls.select(&opened.writer, &of_unit).await?;
        let history = contract::answer::VersionsAnswer::of(start, &versions, &facts)?;
        // The unit is read on the version of its kind the wall holds now; the versions below keep each act's own.
        let held_version = self.carriages(&opened).await?.in_force(wall)?.in_force(&history.kind).ok_or(Refusal::KindUnknown)?.version();
        let current = walls.current_facts(&opened.writer, read.unit).await?;
        let mut asked = Vec::with_capacity(attributes.len());
        let asserted: BTreeMap<Uuid, _> = current.iter().filter(|row| matches!(row.stance(), Stance::Assert)).map(|row| (row.attribute(), row)).collect();
        for (name, attribute) in &attributes {
            asked.push(NamedFactAnswer::of(name, asserted.get(attribute).copied()));
        }
        let by_text: BTreeMap<String, &str> = attributes.iter().map(|(name, attribute)| (attribute.to_string(), *name)).collect();
        let shown = history.versions.iter().map(|version| NamedVersionAnswer::of(version, &by_text)).collect();
        let moved = Read::<HoldingRow<Marked>>::of()?.equals(store::record::value::HoldingColumn::Unit, Cell::Id(read.unit));
        let rows: Vec<HoldingRow<Marked>> = walls.select(&opened.writer, &moved).await?;
        let holdings = Self::holdings_of(&rows, &versions)?;
        let links = self.linked_units(&opened, &reader, read.unit, &history.kind).await?;
        Ok(Reply::ok(json!(NamedUnitAnswer { links, unit: read.unit.to_string(), kind: history.kind, kind_version: held_version, facts: asked, versions: shown, holdings })))
    }
}
