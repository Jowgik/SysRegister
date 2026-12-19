//! Reads the facts of a unit or a node as they stand after the act.

use crate::cause::Cause;
use crate::kind_rules::act_plan::edit::Edit;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::unopened::Unopened;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;

impl ActPlan {
    /// The facts of `id` as they stand after the act: what it holds now, then what the act asks of it (`edits_of`), read by its
    /// key, in the order asked (an assertion replaces the value of its attribute, a retraction takes the attribute away). A
    /// sensitive value it holds is read opened.
    ///
    /// # Errors
    /// `Unopened` as a cause for the first value the standing cannot open.
    pub(super) fn facts_after(edits: &BTreeMap<Uuid, Vec<Edit>>, standing: &impl Standing, id: Uuid) -> Result<BTreeMap<Uuid, FactValue>, Cause> {
        let mut held: BTreeMap<Uuid, FactValue> = standing.opened_facts_of(id).map_err(Unopened::cause)?.into_iter().map(|fact| (fact.attribute(), fact.value().clone())).collect();
        for edit in edits.get(&id).into_iter().flatten() {
            match edit {
                Edit::Assert(attribute, value) => {
                    let _before = held.insert(*attribute, value.clone());
                }
                Edit::Retract(attribute) => {
                    let _was = held.remove(attribute);
                }
            }
        }
        Ok(held)
    }
}
