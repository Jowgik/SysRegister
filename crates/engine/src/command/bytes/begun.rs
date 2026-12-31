//! The stored form of a node a command begins.

use crate::command::bytes::slot::Slot;
use crate::command::changing::Changed;
use crate::grant::Clauses;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use action::operation::Operation;
use base::codec::{Part, Put, Take};
use base::fact::FactValue;
use node::fact::Ask;
use node::link::Beginning;

/// A node a stored command begins and the grant it gives: the node by its own codec (`Beginning`), then the grant.
#[derive(Debug, Clone)]
pub enum Begun {
    /// A node that gives no grant.
    Plain(Beginning),
    /// A grant node: the operation it grants and the scope of the grant.
    Granting(Beginning, Operation, Clauses),
}

/// The case number a stored command writes after a begun node: one table, read back by `from_number`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BegunCase {
    /// Case 1: the node gives no grant.
    Plain,
    /// Case 2: the node grants an operation, then its number and its scope.
    Granting,
}

base::numbered!(BegunCase, number, Fault::CaseUnknown | SentCaseUnknown, Plain = 1, Granting = 2);

impl Begun {
    /// The begun node `node`, its facts' values written by `sealer` and with the grant the content keys to it
    /// (`Content::grants`), when it gives one: the wall, transaction, position, members, facts and kind are written as
    /// `Beginning`'s own codec writes them, so a node's fact is sealed under its node's key as a unit's fact is sealed under its
    /// unit's.
    ///
    /// # Errors
    /// The sealer's refusal of a value it cannot seal.
    pub(super) fn put<S>(node: &Beginning, grants: &std::collections::BTreeMap<base::id::Uuid, (Operation, Clauses)>, put: &mut Vec<u8>, sealer: &mut S) -> Result<(), Refusal>
    where
        S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
    {
        put.id(node.wall());
        put.id(node.tx());
        put.count(node.ordinal());
        put.count(node.members().len());
        for member in node.members() {
            member.put(put);
        }
        put.count(node.facts().len());
        for ask in node.facts() {
            put.number(ask.number());
            put.id(ask.attribute());
            match ask {
                Ask::Fact { attribute, value } => sealer(Slot::Stated(Changed::Node(node.id()), *attribute), value, put)?,
                Ask::Approval { attribute: _named_above, decision } => put.number(decision.number()),
            }
        }
        node.under().pinned().put(put);
        match grants.get(&node.id()) {
            None => put.number(BegunCase::Plain.number()),
            Some((operation, scope)) => {
                put.number(BegunCase::Granting.number());
                put.number(operation.number());
                put.bytes(&scope.encode());
            }
        }
        Ok(())
    }

    /// The begun node and its grant the front of `take` holds.
    pub(super) fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let beginning = Beginning::take(take)?;
        Ok(match BegunCase::taken::<T>(take.number()?)? {
            BegunCase::Plain => Self::Plain(beginning),
            BegunCase::Granting => {
                let operation = Operation::taken::<T>(take.number()?)?;
                Self::Granting(beginning, operation, Clauses::decode_by::<T>(take.bytes()?).map_err(crate::kind_rules::refusal::Rule::Unit)?)
            }
        })
    }
}
