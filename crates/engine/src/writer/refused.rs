//! Makes the transaction a refusal records.

use super::applying::Applying;
use crate::cause::Cause;
use crate::command::Content;
use crate::refusal::Refusal;
use base::fact::Facts;
use transaction::{Transaction, Trigged};
use trigger::Proven;

impl Applying {
    /// A refusal is a transaction: it names its trigger, agent, action and reason, carries its cause and moves nothing
    /// (founder-rulings.md#transaction, "a refusal is a transaction"). It states no fact.
    pub(super) fn refusal(trigger: &Proven, content: &Content, time: i64, cause: Cause) -> Result<Transaction<crate::cause::Cause, base::mark::Lent>, Refusal> {
        Ok(Transaction::<crate::cause::Cause, _>::refused(Trigged::by(trigger), content.transaction(), content.reason(), time, content.transaction_kind()?, cause, Facts::None)?)
    }
}
