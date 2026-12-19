//! Reads the facts a unit holds, as they stand, of the attributes its kind describes.

use crate::cause::Cause;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::kinds::{Held, HeldFacts, UnitFacts};
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

impl ActPlan {
    /// The facts a unit holds, as they stand, of the attributes its kind describes, but for those in `replaced`, which the act
    /// states again and so are not read: what a unit the act changes only by a path states. A kind whose units state no fact of
    /// their own (`UnitFacts::NoneOwn`) has its units hold none. A sensitive value is read opened.
    ///
    /// # Errors
    /// `Unopened` as a cause for the first value the standing cannot open.
    pub(super) fn standing_facts(standing: &impl Standing, unit: Uuid, held: &Held, replaced: &BTreeSet<Uuid>) -> Result<BTreeMap<Uuid, FactValue>, Cause> {
        let mut facts = BTreeMap::new();
        match held.unit_facts() {
            UnitFacts::Described(described) => {
                for attribute in described.into_iter().filter(|attribute| !replaced.contains(attribute)) {
                    match standing.fact(unit, attribute) {
                        Stated::Holds(value) => {
                            let _first = facts.insert(attribute, value);
                        }
                        Stated::NeverStated | Stated::TakenBack => {}
                        Stated::Sealed(unopened) => return Err(unopened.cause()),
                    }
                }
            }
            UnitFacts::NoneOwn => {}
        }
        Ok(facts)
    }
}
