//! The stored form of a node a command begins.

use crate::grant::Clauses;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use action::operation::Operation;
use base::codec::{Part, Put, Take};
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

base::numbered!(BegunCase, number, Fault::CaseUnknown, Plain = 1, Granting = 2);

impl Begun {
    /// The begun node `node`, written with the grant the content keys to it (`Content::grants`), when it gives one.
    pub(super) fn put(node: &Beginning, grants: &std::collections::BTreeMap<base::id::Uuid, (Operation, Clauses)>, put: &mut Vec<u8>) {
        node.put(put);
        match grants.get(&node.id()) {
            None => put.number(BegunCase::Plain.number()),
            Some((operation, scope)) => {
                put.number(BegunCase::Granting.number());
                put.number(operation.number());
                put.bytes(&scope.encode());
            }
        }
    }

    /// The begun node and its grant the front of `take` holds.
    pub(super) fn take(take: &mut &[u8]) -> Result<Self, Refusal> {
        let beginning = Beginning::take(take)?;
        Ok(match BegunCase::from_number(take.number()?)? {
            BegunCase::Plain => Self::Plain(beginning),
            BegunCase::Granting => {
                let operation = Operation::from_number(take.number()?)?;
                Self::Granting(beginning, operation, Clauses::decode(take.bytes()?).map_err(crate::kind_rules::refusal::Rule::Unit)?)
            }
        })
    }
}
