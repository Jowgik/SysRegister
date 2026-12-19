//! The trigger a command is sent with.

use crate::cause::Cause;
use crate::command::origination::Origination;
use crate::command::presented::Presented;
use crate::command::sent::Sent;
use crate::command::unparsed::Unparsed;
use crate::command::whole::Command;
use action::operation::Called;
use trigger::claim::Received;
use trigger::refusal::Refusal as TriggerRefusal;

impl Unparsed {
    /// The trigger the client sent, as it is: the claim and its proof.
    ///
    /// # Errors
    /// None: the claim was signed by its origin before it was sent.
    pub fn signed(&self) -> Result<Received, TriggerRefusal> {
        Ok(self.received.clone())
    }
}

impl Sent {
    /// The trigger this command was sent with, as its origin sends it.
    ///
    /// # Errors
    /// The refusals of `Command::signed`; none for a written one.
    pub fn signed(&self) -> Result<Received, TriggerRefusal> {
        match self {
            Self::Made(command) => command.signed(),
            Self::Written(unparsed) => unparsed.signed(),
        }
    }
}

impl Origination {
    /// The trigger of the command whose hash is `command`: the signer's signature over it, naming the action of the one operation the
    /// command calls, or the delivered trigger as it came. A command that calls no single operation has no action for a claim to
    /// name, so the signer refuses it, as a writer-started trigger is refused (`Initiated::proven`); no action is made up for it.
    fn received(&self, command: [u8; 32], called: Called<Cause>) -> Result<Received, TriggerRefusal> {
        match self {
            Self::Signs(signer) => signer.sign(command, called.claimed_action()?),
            Self::Delivered(received) => Ok(Received::clone(received)),
            Self::Written(written) => Ok(written.received.clone()),
            Self::Initiated(_caused) => Err(TriggerRefusal::NotSigned),
        }
    }
}

impl Presented {
    /// The trigger as its origin sends it, the second step of `verify` after the hash: signed over the command's hash under what the
    /// command claims it calls, or the trigger delivered with it. The one home of that step, so the trigger a command is checked
    /// with where it arrives (`Command::signed`) is the trigger the writer proves.
    ///
    /// # Errors
    /// The refusal of the abstract unit when the hash cannot be made; the trigger unit's when it cannot be signed;
    /// `ActionNotOperation` for a claim of no single operation; `NotSigned` for a trigger the writer starts.
    pub fn signed(&self) -> Result<Received, TriggerRefusal> {
        self.origination.received(self.hash.clone()?, self.claimed.clone())
    }
}

impl Command {
    /// The trigger of this command as an origin sends it: signed over the command's hash, or the trigger delivered with it.
    ///
    /// # Errors
    /// A refusal of the abstract unit when the command's hash cannot be made, or of the trigger unit when it cannot be signed;
    /// `ActionNotOperation` for a command that calls no single operation, whose claim has no action to name.
    pub fn signed(&self) -> Result<Received, TriggerRefusal> {
        self.received().signed()
    }
}
