//! The scope of a held grant, found among the rows it was decided from.

use crate::grant::held::Held;
use crate::grant::row::Row;
use crate::grant::scope::Clauses;
use base::id::Uuid;
use node::refusal::Refusal as NodeRefusal;
use std::collections::BTreeMap;

impl Held {
    /// The scope of this grant, from the rows the gate decided it from, each keyed by its node: the rows the agent holds, or the
    /// rows the act itself begins when it is the founding act.
    ///
    /// # Errors
    /// `NotGranted` when neither holds the grant's node: the grant is among no rows it was decided from.
    pub fn scope<'a, 'm, H: 'm, O: 'a>(&self, held: &'a BTreeMap<Uuid, &'m Row<H>>, own: &'a BTreeMap<Uuid, Row<O>>) -> Result<&'a Clauses, NodeRefusal>
    where
        'm: 'a,
    {
        match (held.get(&self.node), own.get(&self.node)) {
            (Some(row), Some(_) | None) => Ok(&row.scope),
            (None, Some(row)) => Ok(&row.scope),
            (None, None) => Err(NodeRefusal::NotGranted),
        }
    }
}
