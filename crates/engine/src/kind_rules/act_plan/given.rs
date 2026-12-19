//! Gives a rule's context what the act tells of its unit.

use crate::kind_rules::act_plan::acting::Acting;
use crate::kind_rules::act_plan::signed::Signed;
use base::id::Uuid;
use operators::rule::Context;

impl Acting {
    /// `context`, the rule context of `unit`, with what the act tells of the unit: the agent, the attributes stated and the earlier
    /// agents when the act is signed and tells of the unit, the holdings when it tells of the unit. What is not told is not given,
    /// so a rule that reads it is refused (`ActNotGiven`, `HoldingsNotGiven`).
    #[must_use]
    pub fn given<'a>(&'a self, unit: Uuid, context: Context<'a>) -> Context<'a> {
        let Some(told) = self.told.get(&unit) else { return context };
        let with_balances = context.with_balances(&told.balances);
        match self.signed {
            Signed::By(agent) => with_balances.with_act(agent, told.stated.clone(), &told.earlier),
            Signed::Nobody => with_balances,
        }
    }
}
