//! The facts of its unit a firing reads.

use crate::kind_rules::act_plan::{Standing, Stated};
use crate::timed::firing::Firing;
use crate::timed::reading::Reading;
use crate::timed::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;
use unit::triggers::Call;

impl Firing {
    /// What `standing` holds of `unit` for each source of `call`, by the call's parameter, so the parameter the call states is found
    /// by one get; no default stands in for one. The unit itself is the argument of the operation's unit parameter, and is held by
    /// the firing, never read as a fact.
    ///
    /// # Errors
    /// `CallParameterUnsourced` when the call's stated parameter has no source.
    pub(super) fn read(call: &Call, unit: Uuid, standing: &impl Standing) -> Result<Reading, Refusal> {
        let mut arguments = BTreeMap::new();
        for (parameter, attribute) in call.sources() {
            let stated = match standing.fact(unit, attribute) {
                Stated::Holds(value) => value,
                Stated::NeverStated | Stated::TakenBack => return Ok(Reading::Missing),
                // A value the standing could not open is no value to state, and none is made up.
                Stated::Sealed(_unopened) => return Err(Refusal::FactMissing),
            };
            let _before = arguments.insert(parameter.to_owned(), stated);
        }
        match arguments.get(call.stated()) {
            Some(_stated) => Ok(Reading::Read(arguments)),
            None => Err(Refusal::CallParameterUnsourced),
        }
    }
}
