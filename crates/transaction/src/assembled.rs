//! The check of a stored transaction against its leaf.

use crate::header::Header;
use crate::outcome::{Cause, Outcome};
use crate::refusal::Refusal;
use crate::transaction_unit::Transaction;
use crate::trigged::Trigged;
use base::fact::Fact;
use record::line;
use record::path::Path;

impl<C: Cause, M> Transaction<C, M> {
    /// A stored transaction assembled from its header, the trigger the header names, its path rows and its facts, each in
    /// any order, held to the rules of a new one.
    ///
    /// # Errors
    /// `TriggerDisagrees` when the header names another wall or trigger than `trigger`;
    /// `RefusedMovesValue` for rows under a refused header; `LineOutOfOrder` and the record unit's
    /// `AmountOverflow` as for a new transaction; `FactAttributeRepeated`; `LeafMismatch` when the stored leaf is not the
    /// leaf of the header, the paths and the facts.
    pub fn assemble(header: Header<C, M>, by: &Trigged, rows: Vec<Path>, facts: Vec<Fact>) -> Result<Self, Refusal> {
        header.agrees_with(by.wall, by.trigger)?;
        let paths = match header.body.outcome {
            Outcome::Applied => Self::ordered(rows)?,
            Outcome::Refused(_) => Self::none_of(rows)?,
        };
        let facts = Fact::in_order(facts)?;
        if Self::leaf_of(&header.body, &paths, &facts)? == header.leaf { Ok(Self { header, paths, facts }) } else { Err(Refusal::LeafMismatch) }
    }

    /// The paths of a refused transaction: there are none.
    fn none_of(rows: Vec<Path>) -> Result<Vec<Path>, Refusal> {
        match rows.first() {
            None => Ok(rows),
            Some(_stated) => Err(Refusal::RefusedMovesValue),
        }
    }

    /// Stored paths, in any order, held to the rules of new ones: lines 1 to n once each.
    fn ordered(rows: Vec<Path>) -> Result<Vec<Path>, Refusal> {
        let mut rows = rows;
        rows.sort_by_key(Path::line);
        let mut expected = line::FIRST;
        for row in &rows {
            if row.line() != expected {
                return Err(Refusal::LineOutOfOrder);
            }
            expected = line::next(expected)?;
        }
        Ok(rows)
    }
}
