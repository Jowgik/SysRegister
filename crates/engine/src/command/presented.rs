//! A command as the writer takes its trigger from it.

use crate::cause::Cause;
use crate::command::origination::Origination;
use action::operation::Called;
use base::refusal::Refusal as UnitRefusal;

/// A command as the writer takes its trigger from it: the command's origination and its hash as the writer rebuilds it from the
/// command it runs. The one door from a command to its proven trigger (`verify`): a trigger is proven only together with the hash it
/// signed matching the command (design.md section 6, step 1; founder-rulings.md#trigger-and-action, "B is ok.").
#[derive(Debug, Clone)]
pub struct Presented {
    pub(super) origination: Origination,
    pub(super) hash: Result<[u8; 32], UnitRefusal>,
    /// What the command claims it calls, as its origin sees it, with no wall's kinds: what a signer names the action of.
    pub(super) claimed: Called<Cause>,
    /// What the command calls as the writer decides it: what the proven action is held to.
    pub(super) called: Called<Cause>,
}
