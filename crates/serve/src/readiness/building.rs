//! The restoring of a wall's carried kind versions.

use super::carried_build::CarriedBuild;
use crate::{Front, Opened};
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::kinds::WallKinds;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry as MapEntry;

impl Front {
    pub(super) fn carried_build(
        opened: &Opened,
        facts: &[action::fact::Row<'static, Marked>],
        actions: &[action::Row<Marked>],
    ) -> Result<CarriedBuild, Refusal> {
        let transactions: BTreeMap<Uuid, Uuid> = actions.iter().map(|row| (row.id(), row.transaction())).collect();
        let mut by_action: BTreeMap<Uuid, BTreeMap<Uuid, FactValue>> = BTreeMap::new();
        for fact in facts {
            if !Carried::owns(fact.fact().attribute()) {
                continue;
            }
            let attribute = fact.fact().attribute();
            let value = fact.fact().value().clone();
            match by_action.entry(fact.action()) {
                MapEntry::Vacant(vacant) => {
                    let mut held = BTreeMap::new();
                    let _earlier = held.insert(attribute, value);
                    let _inserted = vacant.insert(held);
                }
                MapEntry::Occupied(mut occupied) => {
                    let _earlier = occupied.get_mut().insert(attribute, value);
                }
            }
        }
        let mut rows = Vec::new();
        for (action, held) in &by_action {
            let tx = *transactions.get(action).ok_or(Refusal::TransactionUnknown)?;
            let restored = match Carried::stored(opened.writer.wall(), tx, held.iter().map(|(attribute, value)| (*attribute, value))) {
                Ok(restored) => restored,
                Err(rule) => {
                    let code = rule.code();
                    return Ok(CarriedBuild::Refused(format!("A carried kind version did not build: {code}.")));
                }
            };
            rows.push(restored.into_row());
        }
        match WallKinds::restored(opened.writer.wall(), &rows) {
            Ok(kinds) => Ok(CarriedBuild::Built(rows, kinds)),
            Err(rule) => {
                let code = rule.code();
                Ok(CarriedBuild::Refused(format!("The wall's carried kind versions do not build together: {code}.")))
            }
        }
    }
}
