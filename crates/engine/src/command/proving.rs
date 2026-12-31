//! A command's trigger proven.

use crate::cause::Cause;
use crate::command::initiated::Initiated;
use crate::command::origination::Origination;
use crate::command::presented::Presented;
use crate::declaration::fact::CheckedFacts;
use action::operation::Called;
use trigger::Proven;
use trigger::claim::{Claim, Named};
use trigger::key::KeySet;
use trigger::refusal::Refusal as TriggerRefusal;

impl Initiated {
    /// The proven trigger of the command whose hash is `command`, claiming `claimed`: its claim names the wall as its origin, the
    /// agent of the kind and the action of the operation the command claims (`Called::claimed_action`), and holds the cause in place
    /// of a proof. Whether the wall holds that call is judged after, by `Called::holds`, as for a signed trigger.
    pub(super) fn proven(&self, command: [u8; 32], claimed: impl std::borrow::Borrow<Called<Cause>>, at: i64, facts: CheckedFacts) -> Result<Proven, TriggerRefusal> {
        let action = claimed.borrow().claimed_action()?;
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => self.id,
            Named::Agent => self.agent,
            Named::Action => action,
        };
        let claim = Claim::started(named, command, self.custom())?;
        Proven::caused(claim, self.caused.clone(), at, facts.into())
    }
}

impl Presented {
    /// Prove the command's trigger under the origin's public keys of the writer's wall at the writer's time (`Received::verify`),
    /// then hold it to the command: the hash it signed must be the hash of the command the writer runs, and the action it names
    /// the action of the operation the command calls. A command that calls no single operation is refused by the writer
    /// whatever its trigger names, so its action is not compared.
    ///
    /// # Errors
    /// The refusals of `Received::verify`; `CommandHashMismatch` when the signed hash is not the command's; `ActionNotOperation`
    /// when the action is not the operation's; a refusal of the abstract unit when the command's hash cannot be made.
    pub fn verify(self, keys: &KeySet, at: i64, facts: CheckedFacts) -> Result<Proven, TriggerRefusal> {
        let hash = self.hash.clone()?;
        // A trigger the writer starts is proven under what its command claims, as a signed one is, and held to what the writer decides
        // it calls by the same `Called::holds`: one answer for one call, whatever its origin.
        // A signed or delivered trigger signs the command's hash and a written one signs its body's: `hash` is the one its origination
        // names (`Command::presented_hash`), and each case compares the proven payload with it.
        let proven = match &self.origination {
            Origination::Initiated(initiated) => return self.called.holds(initiated.proven(hash, self.claimed, at, facts)?),
            Origination::Signs(_signer) => self.signed()?.verify(keys, at, facts.into())?,
            Origination::Delivered(_received) => self.signed()?.verify(keys, at, facts.into())?,
            Origination::Written(_written) => self.signed()?.verify(keys, at, facts.into())?,
        };
        if proven.payload() != hash {
            return Err(TriggerRefusal::CommandHashMismatch);
        }
        self.called.holds(proven)
    }
}
