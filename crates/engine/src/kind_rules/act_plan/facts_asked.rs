//! Gives the facts a unit states after the act's changes.

use crate::cause::Cause;
use crate::command::FactAsk;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::kinds::Held;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

impl ActPlan {
    /// The facts a unit states after the act's changes `asked`: those an earlier part of the act left it stating, its start among them,
    /// or, of a unit the act has not touched, the facts it holds of the attributes its kind describes (`standing_facts`); then each ask
    /// in the order asked, an assertion stating its attribute and a retraction leaving it out, so
    /// the last ask of an attribute is what the unit states and an attribute the kind does not describe stands for the kind to
    /// refuse. `held` is the kind the unit is held to (`WallKinds::resolved`).
    ///
    /// # Errors
    /// `Unopened` as a cause when a sensitive value the unit holds cannot be opened: the facts the rules read are never the sealed bytes.
    /// An attribute the act asks of the unit is not read as it stands: the ask replaces it, so a value that cannot be opened is no
    /// obstacle to the act that states it again.
    pub(super) fn after(&self, asked: &[FactAsk], standing: &impl Standing, unit: Uuid, held: &Held) -> Result<BTreeMap<Uuid, FactValue>, Cause> {
        let replaced: BTreeSet<Uuid> = asked.iter().map(FactAsk::attribute).collect();
        let mut after = match self.facts.get(&unit) {
            Some(stating) => stating.after.clone(),
            None => Self::standing_facts(standing, unit, held, &replaced)?,
        };
        for ask in asked {
            match ask.stance() {
                record::fact::Stance::Assert => {
                    let _was = after.insert(ask.attribute(), ask.value().clone());
                }
                record::fact::Stance::Retract => {
                    let _was = after.remove(&ask.attribute());
                }
            }
        }
        Ok(after)
    }
}
