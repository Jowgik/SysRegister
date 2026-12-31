//! Reads the carried versions back from the stored facts of sealed acts.

use crate::kind_rules::carried::restored::Restored;
use crate::kind_rules::carried::stated::keyed;
use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::Declaration;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use std::collections::BTreeMap;
use super::{restores_of, version_of};

impl Carried {
    /// The declaration row of the version the stored facts of one sealed act read as, under the wall and the act's transaction: the one
    /// read of the stored acts at load. No `Carried` is made, because the declarations of the act that stored it were held to it when the
    /// act applied (`read`), and a sealed act is read back as it was written. `facts` are the act's facts of the attributes the engine owns:
    /// the load picks them by `owns` once, as it keys them by act (`Memory::kinds_of`).
    ///
    /// # Errors
    /// `BodyMalformed` for a missing value, one of the wrong type or one stated twice, or for an act number that names neither act; the
    /// refusal of the id's parser or of the class's body, whole.
    pub fn stored<'f>(wall: Uuid, tx: Uuid, facts: impl Iterator<Item = (Uuid, &'f FactValue)>) -> Result<Restored, Rule> {
        let (stated, repeated) = keyed(facts);
        if repeated {
            return Err(Rule::BodyMalformed);
        }
        let (act, project, held) = version_of(&stated)?;
        Ok(Restored { act: act.clone(), row: Declaration::of(wall, tx, held).projected(project).acting(act), restores: restores_of(&stated)? })
    }

    /// The declaration rows of every kind version the sealed acts of `wall` carry, read from `facts`, the wall's action facts: each
    /// action's facts of the attributes the engine owns (`owns`), keyed by action in the order read, each read back by `stored`. The
    /// engine's one reader of the carried versions from stored rows: the writer's load (`Memory::kinds_of`) and the dated read
    /// (`Walls::as_of_date`).
    ///
    /// # Errors
    /// The refusals of `stored`.
    pub fn versions(wall: Uuid, facts: &[action::fact::Row<'static, Read>]) -> Result<Vec<Declaration<Read>>, Rule> {
        let mut by_action: BTreeMap<Uuid, Vec<(Uuid, &FactValue)>> = BTreeMap::new();
        for fact in facts.iter().filter(|fact| Self::owns(fact.fact().attribute())) {
            match by_action.entry(fact.action()) {
                std::collections::btree_map::Entry::Vacant(first) => {
                    let _inserted = first.insert(vec![(fact.fact().attribute(), fact.fact().value())]);
                }
                std::collections::btree_map::Entry::Occupied(mut held) => held.get_mut().push((fact.fact().attribute(), fact.fact().value())),
            }
        }
        let mut rows: Vec<Declaration<Read>> = Vec::with_capacity(by_action.len());
        for (action, held) in &by_action {
            rows.push(Self::stored(wall, *action, held.iter().copied())?.into_row());
        }
        Ok(rows)
    }

    /// The declaration of the kind version `name` at `version`, when an act of `wall` carried it: the keyed read of the rows
    /// `versions` gives, for the dated read that takes the version a unit's start names. None when no act carried that version.
    ///
    /// # Errors
    /// As `versions`.
    pub fn named(wall: Uuid, facts: &[action::fact::Row<'static, Read>], name: &str, version: i64) -> Result<Option<Declaration<Read>>, Rule> {
        let mut by_name: BTreeMap<(String, i64), Declaration<Read>> = BTreeMap::new();
        for row in Self::versions(wall, facts)? {
            let key = (row.name().to_owned(), row.version());
            let _before = by_name.insert(key, row);
        }
        Ok(by_name.remove(&(name.to_owned(), version)))
    }
}
