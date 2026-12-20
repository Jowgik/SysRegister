//! The scopes of the held grants, found among the rows they were decided from.

use crate::grant::decision::Decision;
use crate::grant::row::Row;
use crate::grant::scope::Clauses;
use action::operation::Operation;
use base::id::Uuid;
use node::refusal::Refusal as NodeRefusal;
use std::collections::BTreeMap;

impl Decision {
    /// The scopes of the grants `grants` names, from the rows the gate decided them from, each keyed by its node: the rows the
    /// agent holds, or the rows the act itself begins when it is the founding act. One scope for each grant node used, in
    /// ascending operation order.
    ///
    /// # Errors
    /// `NotGranted` when neither holds a grant's node: the grant is among no rows it was decided from.
    pub fn scopes<'a, 'm, H: 'm, O: 'a>(
        grants: &BTreeMap<Operation, Uuid>,
        held: &'a BTreeMap<Uuid, &'m Row<H>>,
        own: &'a BTreeMap<Uuid, Row<O>>,
    ) -> Result<Vec<&'a Clauses>, NodeRefusal>
    where
        'm: 'a,
    {
        let mut scopes = Vec::with_capacity(grants.len());
        for node in grants.values() {
            match (held.get(node), own.get(node)) {
                (Some(row), Some(_) | None) => scopes.push(&row.scope),
                (None, Some(row)) => scopes.push(&row.scope),
                (None, None) => return Err(NodeRefusal::NotGranted),
            }
        }
        Ok(scopes)
    }
}
