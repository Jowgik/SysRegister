//! A transfer of value on the wire.

use crate::refusal::Refusal as EngineRefusal;
use base::id;
use record::path::Move;
use serde::Deserialize;

/// One transfer of value: an amount of a measure from one unit to another.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferBody {
    measure: String,
    amount: i64,
    from: String,
    to: String,
}

impl TransferBody {
    /// The move the transfer asks, through the record unit's one door of a move.
    pub(super) fn declared(&self) -> Result<Move, EngineRefusal> {
        Ok(Move::declared(id::parse(&self.measure)?, self.amount, id::parse(&self.from)?, id::parse(&self.to)?)?)
    }
}
