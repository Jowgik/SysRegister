//! The route that reads a unit by names.

use super::read::NamedRead;
use super::unit_bodies::{NamedFactAnswer, NamedUnitAnswer, NamedVersionAnswer, NamedVersionFactAnswer};
use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::names::Names;
use contract::refusal::Refusal;
use contract::wire::base64;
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
        let reader = self.proven(&opened, &read.received).await?;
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
        let stated = Read::<record::fact::FactRow<Marked>>::of()?.equals(store::record::fact::FactColumn::Unit, Cell::Id(read.unit));
        let facts: Vec<record::fact::FactRow<Marked>> = walls.select(&opened.writer, &stated).await?;
        let history = contract::answer::VersionsAnswer::of(start, &versions, &facts)?;
        // The unit is read on the version of its kind the wall holds now; the versions below keep each act's own.
        let held_version = self.carriages(&opened).await?.in_force(wall)?.in_force(&history.kind).ok_or(Refusal::KindUnknown)?.version();
        let current = walls.current_facts(&opened.writer, read.unit).await?;
        let mut asked = Vec::with_capacity(attributes.len());
        let asserted: BTreeMap<Uuid, _> = current.iter().filter(|row| matches!(row.stance(), Stance::Assert)).map(|row| (row.attribute(), row)).collect();
        for (name, attribute) in &attributes {
            asked.push(match asserted.get(attribute) {
                Some(row) => NamedFactAnswer { name: String::from(*name), stated: true, value_type: row.value().fact_type().number(), value: base64(&row.value().encode()), transaction: row.tx().to_string() },
                None => NamedFactAnswer { name: String::from(*name), stated: false, value_type: 0, value: String::new(), transaction: String::new() },
            });
        }
        let by_text: BTreeMap<String, &str> = attributes.iter().map(|(name, attribute)| (attribute.to_string(), *name)).collect();
        let mut shown = Vec::with_capacity(history.versions.len());
        for version in &history.versions {
            let named = version
                .facts
                .iter()
                .filter_map(|fact| by_text.get(&fact.attribute).map(|name| NamedVersionFactAnswer { name: String::from(*name), value_type: fact.value_type, value: fact.value.clone(), stance: fact.stance, line: fact.line }))
                .collect();
            shown.push(NamedVersionAnswer { version: version.version, transaction: version.transaction.clone(), time: version.time, facts: named });
        }
        let moved = Read::<HoldingRow<Marked>>::of()?.equals(store::record::value::HoldingColumn::Unit, Cell::Id(read.unit));
        let rows: Vec<HoldingRow<Marked>> = walls.select(&opened.writer, &moved).await?;
        let holdings = Self::holdings_of(&rows, &versions)?;
        let links = self.linked_units(&opened, &reader, read.unit, &history.kind).await?;
        Ok(Reply::ok(json!(NamedUnitAnswer { links, unit: read.unit.to_string(), kind: history.kind, kind_version: held_version, facts: asked, versions: shown, holdings })))
    }
}
