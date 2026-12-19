//! The stored bytes of the facts a node a command begins states.

use crate::command::bytes::slot::Slot;
use crate::refusal::Refusal;
use base::codec::Put;
use base::fact::FactValue;
use node::fact::Ask;

/// The facts a node the command begins states, each value written by `sealer`: the count, then each ask's case, attribute and
/// value or decision.
///
/// # Errors
/// The sealer's refusal of a value it cannot seal.
pub(super) fn put_asks<S>(asks: &[Ask], put: &mut Vec<u8>, sealer: &mut S) -> Result<(), Refusal>
where
    S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
{
    put.count(asks.len());
    for ask in asks {
        put.number(ask.number());
        put.id(ask.attribute());
        match ask {
            Ask::Fact { attribute: _named_above, value } => sealer(Slot::Act(ask.attribute()), value, put)?,
            Ask::Approval { attribute: _named_above, decision } => put.number(decision.number()),
        }
    }
    Ok(())
}
