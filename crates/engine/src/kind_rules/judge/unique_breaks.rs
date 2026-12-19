//! Finds the units that hold one value of a fact a version of their kind declares unique.

use crate::kind_rules::act_plan::{Standing, Stated};
use crate::kind_rules::kinds::{Held, HeldFacts, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::{Breaks, Suggestion};
use base::id::Uuid;
use std::collections::BTreeMap;

impl WallKinds {
    /// The units of the entity or agent kind `name` that hold one value of a fact `held` declares unique, each by the comparison and
    /// folding table `held` pins: every unit in a group of two or more that the version moved to would refuse `FactValueRepeated`
    /// (design.md 4.3, 4.7). A value the standing cannot open stops the read whole, as an unreadable state does, and is never
    /// counted as one that blocks.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a `held` that names no fact of another class; `NodeStateUnreadable` for a sealed value the standing
    /// cannot open.
    pub(super) fn unique_breaks(&self, held: &Held, name: &str, standing: &impl Standing) -> Result<Vec<Suggestion>, Rule> {
        let mut found = Vec::new();
        for attribute in held.unique_attributes() {
            let comparison = held.unique_comparison(attribute).ok_or(Rule::Unit(unit::refusal::Refusal::AttributeNotInKind))?;
            let mut groups: BTreeMap<(i64, Vec<u8>), Vec<Uuid>> = BTreeMap::new();
            for unit in standing.units_pinned(name) {
                match standing.fact(unit, attribute) {
                    Stated::Holds(value) => {
                        match groups.entry((value.fact_type().number(), comparison.compared(&value))) {
                            std::collections::btree_map::Entry::Occupied(mut held_group) => held_group.get_mut().push(unit),
                            std::collections::btree_map::Entry::Vacant(first) => {
                                let _unit = first.insert(vec![unit]);
                            }
                        }
                    }
                    Stated::NeverStated | Stated::TakenBack => {}
                    Stated::Sealed(_unopened) => return Err(Rule::NodeStateUnreadable),
                }
            }
            for (_value, units) in groups {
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
