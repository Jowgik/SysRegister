//! Begins the act over what was decided.

use super::decided::Decided;
use crate::command::Content;
use crate::declaration::fact::CheckedFact;
use crate::grant::Decision;
use crate::refusal::Refusal;
use action::act::{Act, Entry};
use action::operation::{Called, Level};
use base::fact::Facts;
use trigger::Proven;

impl Decided {
    /// The act `trigger` begins over this, calling `called` and entering by `level`: an applied act's node states the facts it
    /// was decided with, a refused act's node none.
    pub(super) fn begin(&self, trigger: Proven, trigger_under: &record::start::Under, called: Called<crate::cause::Cause>, level: Level, content: &Content) -> Result<Act<crate::cause::Cause, CheckedFact>, Refusal> {
        // The kind each unit of the act is realized under: its trigger, its action (`acts`); its transaction's was given where the
        // transaction was made.
        let kinds = |decision: &Decision| -> Result<Entry<crate::cause::Cause>, Refusal> { Ok(Entry::new(called, level, decision.used(), trigger_under.clone(), content.operation_kind()?)) };
        Ok(match self {
            Self::Applied(granted, stated, decision, _carried, _timed, _erasing) => {
                let (plan, entry) = (granted.rows(), kinds(decision)?);
                Act::<crate::cause::Cause, CheckedFact>::begin_linking(trigger, stated.clone(), plan.transaction().clone(), plan.versions(), granted.facts().clone().into(), plan.linked().clone(), entry)?
            }
            Self::Refused(transaction, decision) => {
                Act::<crate::cause::Cause, CheckedFact>::begin(trigger, Vec::new(), transaction.clone(), &[], Facts::None, kinds(decision)?)?
            }
        })
    }
}
