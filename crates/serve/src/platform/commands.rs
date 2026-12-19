//! The making of the operator's commands.

use super::wall::Platform;
use contract::refusal::Refusal;
use engine::command::Command;
use engine::kind_rules::carried::Carried;

impl Platform {
    pub(super) fn command(&self, reason: &str) -> Result<Command, Refusal> {
        Ok(Command::new(self.signer()?, String::from(reason), Vec::new())?)
    }

    /// The operator's act that moves the platform wall to the version `carried` holds, for `reason`.
    pub(super) fn moving(&self, reason: &str, carried: &Carried) -> Result<Command, Refusal> {
        let mut command = self.command(reason)?;
        for fact in carried.facts()? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }
}
