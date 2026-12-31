//! A command that only changes a wall's declarations.

use crate::command::act_fact::ActFacts;
use crate::command::content::Content;
use crate::command::origination::Origination;
use crate::command::realized::Realized;
use crate::command::whole::Command;
use base::id::Uuid;
use node::fact::Ask;
use std::borrow::Borrow;

/// One command that declares and ends and does nothing else (JG064, held by the compiler): a trigger, the act it begins and its
/// content, which holds no part but its transaction, its reason, its declarations and its endings. It starts no unit, changes none
/// and moves no value, so no fact of the same act can use a declaration the act is making and none can slip past the end it is
/// making: no door here adds any other part, so the one owner of each field is `Content`, and a command that acts (`Command`) is
/// the other type a command is made as.
#[derive(Debug, Clone)]
pub struct DeclaringCommand {
    origination: Origination,
    pub(super) node_facts: Vec<Ask>,
    pub(super) content: Content,
}

impl DeclaringCommand {
    /// A command under a received trigger, as an act whose node states no fact, that declares nothing yet. The transaction's id is
    /// issued now, by the engine, never given by a caller (founder-rulings.md#atoms-and-units).
    ///
    /// # Errors
    /// The one check of a reason (`transaction::stated_reason`).
    pub fn new(origination: impl Into<Origination>, reason: impl Borrow<str>) -> Result<Self, crate::refusal::Refusal> {
        Ok(Self { origination: origination.into(), node_facts: Vec::new(), content: Content::new(transaction::stated_reason(reason.borrow())?, Vec::new()) })
    }

    /// The id of the transaction the command asks for.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.content.transaction
    }
}

impl From<DeclaringCommand> for Command {
    fn from(command: DeclaringCommand) -> Self {
        Self { origination: command.origination, trigger_facts: ActFacts::Unstated, trigger_under: Realized::Generic, node_facts: command.node_facts, content: command.content, stored: None }
    }
}
