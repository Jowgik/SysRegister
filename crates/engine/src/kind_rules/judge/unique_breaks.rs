//! Finds the units that hold one tuple of a key a version of their kind declares unique.

use crate::kind_rules::act_plan::{Standing, Stated};
use crate::kind_rules::kinds::{Held, HeldFacts, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::{Breaks, Suggestion};
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;
use unit::unique::UniqueValue;

impl WallKinds {
    /// The units of the entity or agent kind `name` that hold one tuple of each unique key `held` declares, each by the comparison
    /// and folding table its key pins: every unit in a group of two or more that the version moved to would refuse
    /// `FactValueRepeated` (design.md 4.3, 4.7). A value the standing cannot open stops the read whole, as an unreadable state
    /// does, and is never counted as one that blocks.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a `held` that names no fact of another class; `NodeStateUnreadable` for a sealed value the standing
    /// cannot open.
    pub(super) fn unique_breaks(held: &Held, name: &str, standing: &impl Standing) -> Result<Vec<Suggestion>, Rule> {
        let mut found = Vec::new();
        for key in held.unique_keys() {
            let mut groups: BTreeMap<Vec<UniqueValue>, Vec<Uuid>> = BTreeMap::new();
            for unit in standing.units_pinned(name) {
                let mut facts: BTreeMap<Uuid, FactValue> = BTreeMap::new();
                let mut whole = true;
                for attribute in key.attributes() {
                    match standing.fact(unit, attribute) {
                        Stated::Holds(value) => {
                            let _first = facts.insert(attribute, value);
                        }
                        Stated::NeverStated | Stated::TakenBack => {
                            whole = false;
                            break;
                        }
                        Stated::Sealed(_unopened) => return Err(Rule::NodeStateUnreadable),
                    }
                }
                if !whole {
                    continue;
                }
                if let Some(tuple) = key.tuple(&facts) {
                    match groups.entry(tuple) {
                        std::collections::btree_map::Entry::Occupied(mut held_group) => held_group.get_mut().push(unit),
                        std::collections::btree_map::Entry::Vacant(first) => {
                            let _unit = first.insert(vec![unit]);
                        }
                    }
                }
            }
            let attribute = key.first_attribute();
            for (_tuple, units) in groups {
                if units.len() > 1 {
                    for unit in units {
                        found.push(Suggestion::of(unit, Breaks::FactValueRepeated { attribute }));
                    }
                }
            }
        }
        Ok(found)
    }
}
