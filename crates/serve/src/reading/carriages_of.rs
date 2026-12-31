//! The reading of the kind versions a wall's acts carry.

use super::carriages::Carriages;
use super::engine_rule::engine_rule;
use crate::{Front, Opened};
use action::fact::Row as ActionFactRow;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::kind_rules::carried::{Carried, Restores};
use engine::read::Read;
use engine::walls::Walls;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use store::stored::Cell;

impl Front {
    /// The kind versions the acts of the wall carry, read as the writer reads them at load (`Memory::kinds_of`): the six facts of each
    /// action that states a version, from the action facts of the wall, through the engine's own door of a stored version
    /// (`Carried::stored`); and the transaction of each such action, from the wall's actions.
    pub(crate) async fn carriages(&self, opened: &Opened) -> Result<Carriages, Refusal> {
        carriages_of(self.walls(&opened.environment), opened).await
    }
}

/// The kind versions the acts of the wall `opened` of the engine `walls` carry (`Front::carriages`): the one reading, also for the
/// platform wall as the front reopens it, before the front is made.
///
/// # Errors
/// The engine's refusals of the reads and of a stored version.
pub(crate) async fn carriages_of(walls: &Walls, opened: &Opened) -> Result<Carriages, Refusal> {
        let facts: Vec<ActionFactRow<'static, Marked>> = walls.select(&opened.writer, &Read::<ActionFactRow<'static, Marked>>::of()?).await?;
        let mut by_action: BTreeMap<Uuid, Vec<(Uuid, &FactValue)>> = BTreeMap::new();
        for fact in &facts {
            if !Carried::owns(fact.fact().attribute()) {
                continue;
            }
            match by_action.entry(fact.action()) {
                Entry::Vacant(vacant) => {
                    let _inserted = vacant.insert(vec![(fact.fact().attribute(), fact.fact().value())]);
                }
                Entry::Occupied(mut held) => held.get_mut().push((fact.fact().attribute(), fact.fact().value())),
            }
        }
        if by_action.is_empty() {
            return Ok(Carriages { declarations: Vec::new(), ways: BTreeMap::new(), restored: BTreeMap::new() });
        }
        let named = Read::<action::Row<Marked>>::of()?.among(store::action::Column::Id, by_action.keys().map(|action| Cell::Id(*action)).collect());
        let actions: Vec<action::Row<Marked>> = walls.select(&opened.writer, &named).await?;
        let transactions: BTreeMap<Uuid, Uuid> = actions.iter().map(|action| (action.id(), action.transaction())).collect();
        let mut carriages = Carriages { declarations: Vec::with_capacity(by_action.len()), ways: BTreeMap::new(), restored: BTreeMap::new() };
        for (action, held) in &by_action {
            let restored = Carried::stored(opened.writer.wall(), *action, held.iter().copied()).map_err(engine_rule)?;
            let transaction = *transactions.get(action).ok_or(Refusal::TransactionUnknown)?;
            let (act, earlier, declaration) = (restored.act(), restored.restores().clone(), restored.into_row());
            match earlier {
                Restores::Version(version) => {
                    let _one_a_version = carriages.restored.insert((String::from(declaration.name()), declaration.version()), version);
                }
                Restores::Nothing => {}
            }
            let _earlier = carriages.ways.insert((String::from(declaration.name()), declaration.version()), (transaction, act));
            carriages.declarations.push(declaration);
        }
        Ok(carriages)
}
