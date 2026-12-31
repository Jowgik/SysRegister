//! One command made whole.

use crate::command::act_fact::ActFacts;
use crate::command::content::Content;
use crate::command::origination::Origination;
use crate::command::realized::Realized;
use crate::command::started::Started;
use base::id::Uuid;
use node::fact::Ask;
use record::path::Move;
use std::borrow::Borrow;
use trigger::claim::OperationKey;

/// One command: a trigger, the act it begins and the one content it runs. Its trigger is signed over the hash of the whole
/// command (`hash`, one encoding of every field but the trigger's own), and the writer rebuilds that hash from the command it
/// runs (`received`), so a command that does something else than what its origin signed is never run.
#[derive(Debug, Clone)]
pub struct Command {
    pub(super) origination: Origination,
    pub(super) trigger_facts: ActFacts,
    /// The trigger kind the command's trigger is realized under, when it names one; one that names none is realized under the generic
    /// Trigger kind (`acts::trigger_kind`). Covered by the hash the origin signs, as every field is.
    pub(super) trigger_under: Realized<record::start::Under>,
    pub(super) node_facts: Vec<Ask>,
    pub(super) content: Content,
    /// The stored envelope this command was decoded from, none for one made in Rust or parsed from a fresh body.
    pub(super) stored: Option<crate::command::Stored>,
}

impl Command {
    /// A command under a received trigger, as an act whose node states no fact yet: its reason and its paths, with no record row yet. The
    /// transaction's id is issued now, by the engine, never given by a caller (founder-rulings.md#atoms-and-units); `transaction` reads it
    /// back.
    ///
    /// # Errors
    /// The one check of a reason (`transaction::stated_reason`): `ReasonBlank`, `TextHoldsNul`, `TextTooLong`.
    pub fn new(origination: impl Into<Origination>, reason: impl Borrow<str>, moves: Vec<Move>) -> Result<Self, crate::refusal::Refusal> {
        Ok(Self { origination: origination.into(), trigger_facts: ActFacts::Unstated, trigger_under: Realized::Generic, node_facts: Vec::new(), content: Content::new(transaction::stated_reason(reason.borrow())?, moves), stored: None })
    }

    /// The ids a written command's parse issued, in order, or none for any other command.
    #[must_use]
    pub fn issued(&self) -> &[Uuid] {
        match &self.origination {
            Origination::Written(written) => written.ids(),
            Origination::Signs(_) | Origination::Delivered(_) | Origination::Initiated(_) => &[],
        }
    }

    /// The id of the transaction the command asks for.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.content.transaction
    }

    /// The typed engine operation identity the command's trigger carries, or none when it names no key. It is independent of
    /// the trigger id and of any framework call id, and travels signed in the command and stored with its act.
    ///
    /// # Errors
    /// The trigger unit's refusal of the custom key's text.
    pub fn operation_key(&self) -> Result<Option<OperationKey>, crate::refusal::Refusal> {
        Ok(self.origination.operation_key()?)
    }

    /// Whether the act moves value: it has a path.
    #[must_use]
    pub fn moves_value(&self) -> bool {
        self.content.moves_value()
    }

    /// The trigger kind the command names for its trigger, or `Realized::Generic` for one under the generic Trigger kind.
    pub(crate) const fn trigger_kind_named(&self) -> Realized<&record::start::Under> {
        self.trigger_under.as_ref()
    }

    /// The facts the act's trigger states.
    pub(crate) const fn trigger_facts(&self) -> &ActFacts {
        &self.trigger_facts
    }

    /// The facts the act's node states.
    pub(crate) fn stated(&self) -> &[Ask] {
        &self.node_facts
    }

    /// The erasures the command makes, in the order asked: none for a command with no list (ADR 0012 step 2). What the record's
    /// audit reads of an erasure act: the unit and the facts it names.
    #[must_use]
    pub fn erasures(&self) -> &[crate::keys::Erasure] {
        self.content.erasures()
    }

    /// What the act asks.
    pub(crate) const fn content(&self) -> &Content {
        &self.content
    }

    /// Where the command's trigger comes from.
    pub(crate) const fn origination(&self) -> &Origination {
        &self.origination
    }

    /// Who started this command's trigger: the writer, for the kind that caused it, or an origin, which signed it.
    #[must_use]
    pub fn started(&self) -> Started<'_> {
        match &self.origination {
            Origination::Initiated(initiated) => Started::ByKind(initiated),
            Origination::Signs(_) | Origination::Delivered(_) | Origination::Written(_) => Started::ByOrigin,
        }
    }
}
