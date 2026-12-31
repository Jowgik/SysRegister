//! Refuses an act that leaves two units of one declaration holding one tuple of a unique key.

use crate::kind_rules::act_plan::{ActPlan, Declarer};
use crate::kind_rules::judge::claim::Claim;
use crate::kind_rules::judge::holder::Holder;
use crate::kind_rules::kinds::{HeldFacts, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

impl WallKinds {
    /// The facts the act leaves unique: for every unique key a declaration holds, no two of its units hold one tuple of every fact
    /// of the key together after the act. A key the kind declares binds every unmodded unit of the kind; a key a unit's mod declares
    /// binds the unit's own version of the kind, its sealed mod body among it, and no peer of the kind (founder, 2026-11-30: "a
    /// kind's unique mark binds the kind; a unit's mod that marks a fact unique binds that unit alone."). Each unit's declaration is
    /// read once, from the version the unit is pinned to through its mod, and the check runs at the act, from memory, before any row
    /// is written; two declarations that name the same key never collide, and a fact a unit takes back leaves its tuple, so the
    /// value is free again.
    ///
    /// # Errors
    /// `FactValueRepeated` (JG1213) for the first tuple another unit of the same declaration holds.
    pub(super) fn unique_values(&self, act: &ActPlan) -> Result<(), Rule> {
        let mut claimed: BTreeMap<Claim, Holder> = BTreeMap::new();
        let mut touched: BTreeSet<Uuid> = BTreeSet::new();
        for (unit, facts, _began) in act.stated() {
            let pin = act.pin_of(unit).ok_or(Rule::UnitWithoutKind)?;
            let held = self.resolved(pin)?;
            let declarer = Declarer::of(pin);
            let _new = touched.insert(unit);
            for key in held.unique_keys() {
                let Some(tuple) = key.tuple(facts) else { continue };
                let claim = Claim { declarer: declarer.clone(), key: key.clone(), tuple };
                match claimed.entry(claim) {
                    std::collections::btree_map::Entry::Occupied(seen) => {
                        if seen.get().unit != unit {
                            return Err(Rule::Unit(unit::refusal::Refusal::FactValueRepeated));
                        }
                    }
                    std::collections::btree_map::Entry::Vacant(first) => {
                        let _holder = first.insert(Holder { unit, key: key.clone() });
                    }
                }
            }
        }
        // A unit the act touches is read from the act's facts, never from the peers it holds, so a tuple one unit takes back in
        // this act is free for another unit of the same declaration to hold in it.
        for (claim, holder) in &claimed {
            for (other, facts) in act.peers(&claim.declarer) {
                if *other == holder.unit || touched.contains(other) {
                    continue;
                }
                if let Some(tuple) = holder.key.tuple(facts)
                    && tuple == claim.tuple
                {
                    return Err(Rule::Unit(unit::refusal::Refusal::FactValueRepeated));
                }
            }
        }
        Ok(())
    }
}
