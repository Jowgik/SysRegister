//! What a later command of the same transaction takes from an earlier one.

use crate::command::act_fact::ActFacts;
use crate::command::content::Content;
use crate::command::declaring_command::DeclaringCommand;
use crate::command::origination::Origination;
use crate::command::realized::Realized;
use crate::command::whole::Command;
use base::id::Uuid;
use node::fact::Ask;
use record::path::Move;
use std::borrow::Borrow;

/// What a later command of the same transaction takes from an earlier one: the id the engine issued to it and its act.
pub trait Beside {
    /// The id of the transaction the command asks for.
    fn issued(&self) -> Uuid;

    /// The facts the act's node states.
    fn node_facts(&self) -> Vec<Ask>;
}

impl Beside for Command {
    fn issued(&self) -> Uuid {
        self.content.transaction
    }

    fn node_facts(&self) -> Vec<Ask> {
        self.node_facts.clone()
    }
}

impl Beside for DeclaringCommand {
    fn issued(&self) -> Uuid {
        self.content.transaction()
    }

    fn node_facts(&self) -> Vec<Ask> {
        self.node_facts.clone()
    }
}

impl Command {
    /// A command of the transaction `like` names, as `like`'s act, under another trigger: it carries the id the engine already
    /// issued to `like`, so a caller can ask for a transaction id used twice but cannot choose an id of its own.
    ///
    /// # Errors
    /// The one check of a reason (`transaction::stated_reason`).
    pub fn beside(like: &impl Beside, origination: impl Into<Origination>, reason: impl Borrow<str>, moves: Vec<Move>) -> Result<Self, crate::refusal::Refusal> {
        Ok(Self { origination: origination.into(), trigger_facts: ActFacts::Unstated, trigger_under: Realized::Generic, node_facts: like.node_facts(), content: Content::of_transaction(like.issued(), transaction::stated_reason(reason.borrow())?, moves), stored: None })
    }
}
