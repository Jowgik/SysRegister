//! Makes the reach of a commit from its rows.

use super::defines::Defines;
use super::reach::Reach;
use super::reached::Reached;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use transaction::Header;

impl Reach {
    /// The nodes a transaction begins, as their first versions define them (`Defines`).
    pub(super) fn begun(versions: &[node::VersionRow<Read>]) -> Vec<Uuid> {
        versions.iter().flat_map(Defines::defines).map(|(_node, begun)| begun).collect()
    }

    /// What the commit of `header` reaches, given the actions it made and the node versions it wrote: the keys each row defines
    /// (`Defines`), each held by what it is a key of.
    ///
    /// # Errors
    /// `StatementMismatch` for a key a row defines that a commit's reach does not hold (a repeat's).
    pub(super) fn of(header: &Header<crate::cause::Cause, Read>, actions: &[action::Row<Read>], versions: &[node::VersionRow<Read>]) -> Result<Self, Refusal> {
        let mut reach = Self { transaction: header.id(), trigger: header.trigger(), actions: Vec::new(), nodes: Vec::new() };
        for (reached, key) in header.defines().into_iter().chain(actions.iter().flat_map(Defines::defines)).chain(versions.iter().flat_map(Defines::defines)) {
            match reached {
                Reached::Transaction => reach.transaction = key,
                Reached::Trigger => reach.trigger = key,
                Reached::Action => reach.actions.push(key),
                Reached::Node => reach.nodes.push(key),
                Reached::Repeat => return Err(UnitRefusal::StatementMismatch.into()),
            }
        }
        Ok(reach)
    }
}
