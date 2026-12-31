//! A command restored from its stored form, part by part.

use crate::command::act_fact::ActFacts;
use crate::command::content::Content;
use crate::command::declare::Declare;
use crate::command::end::End;
use crate::command::erasing::Erasing;
use crate::command::founds::Founds;
use crate::command::initiated::Initiated;
use crate::command::origination::Origination;
use crate::command::reading::Reading;
use crate::command::realized::Realized;
use crate::command::starting::Starting;
use crate::command::unparsed::{Issued, Unparsed};
use crate::command::whole::Command;
use crate::grant::Clauses;
use action::operation::Operation;
use base::id::Uuid;
use node::fact::Ask;
use node::link::Beginning;
use record::path::Move;
use record::value::Sides;
use trigger::claim::Received;
use trigger::source::Caused;

impl Starting {
    /// A start read back from a stored command (recorded, design.md section 9): the id it was issued then and the kind it was
    /// started under and the attribute its kind states the state by, with no fact yet.
    pub(crate) const fn restored(unit: Uuid, sides: Sides, kind: record::start::Under, state: Uuid) -> Self {
        Self { unit, sides, kind, state, facts: Vec::new() }
    }
}

impl Reading {
    /// A reading read back from a stored command (recorded, design.md section 9).
    pub(crate) const fn restored(wall: Uuid, unit: Uuid, version: i64) -> Self {
        Self { wall, unit, version }
    }
}

impl Unparsed {
    /// A written command read back from its row: the claim, the body and the ids its first parse issued.
    pub(crate) const fn restored(received: Received, body: Vec<u8>, ids: Vec<Uuid>) -> Self {
        Self { received, body, issued: Issued::Recorded(ids), stored: None }
    }
}

impl Initiated {
    /// The trigger a stored command held (recorded, design.md section 9): the id it was issued then.
    pub(crate) const fn restored(wall: Uuid, id: Uuid, agent: Uuid, caused: Caused) -> Self {
        Self { wall, id, agent, caused }
    }
}

impl Command {
    /// The command read this version of a unit, as a stored command held it (recorded, design.md section 9).
    #[must_use]
    pub(crate) fn restored_reading(mut self, reading: Reading) -> Self {
        self.content.reads.push(reading);
        self
    }

    /// The command begins this grant node, granting `operation`, as a stored command held it (recorded, design.md section 9).
    #[must_use]
    pub(crate) fn restored_granting(mut self, node: Beginning, operation: Operation, scope: Clauses) -> Self {
        self.content = self.content.granting(node, operation, scope);
        self
    }

    /// A command a stored one was (recorded, design.md section 9): under its trigger, with the transaction id it was issued and the
    /// facts its node stated, its reason and its paths, and nothing else yet.
    ///
    /// # Errors
    /// The one check of a reason (`transaction::stated_reason`), as for a command built new.
    pub(crate) fn restored(origination: Origination, transaction: Uuid, node_facts: Vec<Ask>, reason: impl std::borrow::Borrow<str>, moves: Vec<Move>) -> Result<Self, crate::refusal::Refusal> {
        Ok(Self { origination, trigger_facts: ActFacts::Unstated, trigger_under: Realized::Generic, node_facts, content: Content::of_transaction(transaction, transaction::stated_reason(reason.borrow())?, moves), stored: None })
    }

    /// The command with a join or a leave a stored command held, in its place.
    pub(crate) fn restored_step(mut self, member: node::member::Member, node: Uuid, step: node::change::Step) -> Self {
        self.content.links = self.content.links.restored_step(member, node, step);
        self
    }

    /// The command with the declarations and the ends a stored command held (recorded, design.md section 9): a command made by
    /// `DeclaringCommand` holds nothing else.
    pub(crate) fn restored_declaring(mut self, declarations: Vec<Declare>, endings: Vec<End>) -> Self {
        self.content.declarations = declarations;
        self.content.endings = endings;
        self
    }

    /// The command as what a stored one was to its wall (recorded, design.md section 9): an act of a founded wall, or its founding
    /// act with the automation agent it starts, if any.
    pub(crate) const fn restored_founds(mut self, founds: Founds) -> Self {
        self.content.founds = founds;
        self
    }

    /// The command with the list of erasures a stored or written one holds, as its contract version holds it: no list for one made
    /// before contract 15 (ADR 0012 step 2).
    pub(crate) fn restored_erasing(mut self, erasing: Erasing) -> Self {
        self.content.erasing = erasing;
        self
    }
}
